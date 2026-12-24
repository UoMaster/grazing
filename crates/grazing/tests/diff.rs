mod common;

use common::*;
use serde_json::Value;
use std::fs;

#[test]
fn diff_reports_working_tree_changes() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "changes",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.workspace("parent/changes");
    fs::write(workspace.join("A/base.txt"), "A changed\n").unwrap();
    fs::write(workspace.join("B/base.txt"), "B changed\n").unwrap();

    let output = grazing(&fixture.home)
        .current_dir(&workspace)
        .args(["diff", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspace"], "parent/changes");
    assert_eq!(json["mode"], "working");
    assert_eq!(json["totals"]["projects"], 2);
    assert_eq!(json["totals"]["files"], 2);
    assert_eq!(json["totals"]["additions"], 2);
    assert_eq!(json["totals"]["deletions"], 2);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[0]["files"][0]["path"], "base.txt");
    assert_eq!(projects[0]["files"][0]["additions"], 1);
    assert_eq!(projects[0]["files"][0]["deletions"], 1);
    assert!(
        projects[0]["patch"]
            .as_str()
            .unwrap()
            .contains("+A changed")
    );
    assert_eq!(projects[1]["name"], "B");
    assert_eq!(projects[1]["files"][0]["path"], "base.txt");
}

#[test]
fn diff_supports_staged_base_and_name_only() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "modes",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.workspace("parent/modes");
    fs::write(workspace.join("A/base.txt"), "staged\n").unwrap();
    git(&workspace.join("A"), &["add", "base.txt"]);
    fs::write(workspace.join("B/base.txt"), "unstaged\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/modes", "--staged", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["mode"], "staged");
    assert_eq!(json["totals"]["projects"], 1);
    assert_eq!(json["projects"][0]["name"], "A");
    assert_eq!(json["projects"][1]["files"].as_array().unwrap().len(), 0);

    commit_file(
        &workspace.join("A"),
        "feature.txt",
        "feature\n",
        "add feature",
    );
    fs::write(workspace.join("A/base.txt"), "base changed\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/modes", "--base", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["mode"], "base");
    let files = json["projects"][0]["files"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    assert!(files.iter().any(|file| file["path"] == "feature.txt"));

    let output = grazing(&fixture.home)
        .args(["diff", "parent/modes", "--base", "--name-only"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("== A"), "{stdout}");
    assert!(stdout.contains("base.txt"), "{stdout}");
    assert!(stdout.contains("feature.txt"), "{stdout}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/modes", "--stat"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("file changed"), "{stdout}");
}

#[test]
fn diff_filters_and_reports_unknown_projects() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "filter",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.workspace("parent/filter");
    fs::write(workspace.join("A/base.txt"), "changed\n").unwrap();
    fs::write(workspace.join("B/other.txt"), "changed\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/filter", "-p", "A", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"].as_array().unwrap().len(), 1);
    assert_eq!(json["projects"][0]["name"], "A");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/filter", "-p", "missing"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("is not in workspace"), "{stderr}");
}

#[test]
fn diff_includes_untracked_files_in_working_and_base() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "untracked", &["--project", "A"]));
    let workspace = fixture.workspace("parent/untracked");
    let worktree = workspace.join("A");
    fs::write(worktree.join("new.txt"), "line one\nline two\n").unwrap();
    fs::write(worktree.join("bin.dat"), [0u8, 1, 2, 3]).unwrap();
    fs::write(worktree.join("empty.txt"), "").unwrap();
    fs::write(worktree.join("large.txt"), vec![b'a'; 1_048_577]).unwrap();
    fs::write(worktree.join(".gitignore"), "ignored.log\n").unwrap();
    fs::write(worktree.join("ignored.log"), "ignored\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = worktree.join("run.sh");
        fs::write(&script, "#!/bin/sh\necho hi\n").unwrap();
        let mut permissions = fs::metadata(&script).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&script, permissions).unwrap();
    }

    let output = grazing(&fixture.home)
        .args(["diff", "parent/untracked", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    #[cfg(unix)]
    let expected_untracked = 6;
    #[cfg(not(unix))]
    let expected_untracked = 5;
    let project = &json["projects"][0];
    assert_eq!(project["untracked"], expected_untracked);
    assert_eq!(project["staged"], 0);
    assert_eq!(json["totals"]["untracked"], expected_untracked);
    let files = project["files"].as_array().unwrap();
    assert_eq!(files.len(), expected_untracked);
    let find = |path: &str| {
        files
            .iter()
            .find(|file| file["path"] == path)
            .unwrap_or_else(|| panic!("missing {path} in {files:?}"))
    };
    assert_eq!(find("new.txt")["additions"], 2);
    assert_eq!(find("new.txt")["deletions"], 0);
    assert_eq!(find("new.txt")["binary"], false);
    assert_eq!(find("empty.txt")["additions"], 0);
    assert_eq!(find("bin.dat")["binary"], true);
    assert_eq!(find("large.txt")["binary"], false);
    assert_eq!(find("large.txt")["too_large"], true);
    assert_eq!(find("large.txt")["additions"], 1);
    assert_eq!(find(".gitignore")["additions"], 1);
    assert!(files.iter().all(|file| file["path"] != "ignored.log"));
    #[cfg(unix)]
    assert_eq!(find("run.sh")["additions"], 2);
    let patch = project["patch"].as_str().unwrap();
    assert!(patch.contains("diff --git a/new.txt b/new.txt"), "{patch}");
    assert!(patch.contains("new file mode 100644"), "{patch}");
    assert!(patch.contains("+line one"), "{patch}");
    assert!(
        patch.contains("Binary files /dev/null and b/bin.dat differ"),
        "{patch}"
    );
    assert!(!patch.contains("diff --git a/ignored.log"), "{patch}");
    #[cfg(unix)]
    assert!(patch.contains("new file mode 100755"), "{patch}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/untracked"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("+line one"), "{stdout}");
    assert!(!stdout.contains("untracked file"), "{stdout}");
    assert!(!stdout.contains("a/ignored.log"), "{stdout}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/untracked", "--name-only"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    for path in ["new.txt", "bin.dat", "empty.txt", "large.txt", ".gitignore"] {
        assert!(stdout.contains(path), "{stdout}");
    }
    assert!(!stdout.contains("a/ignored.log"), "{stdout}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/untracked", "--stat"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("new.txt"), "{stdout}");
    assert!(stdout.contains("bin.dat"), "{stdout}");
    assert!(stdout.contains("files changed"), "{stdout}");
    assert!(!stdout.contains("a/ignored.log"), "{stdout}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/untracked", "--staged", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["files"].as_array().unwrap().len(), 0);
    assert_eq!(json["projects"][0]["untracked"], 0);
    assert_eq!(json["projects"][0]["staged"], 0);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/untracked", "--base", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["mode"], "base");
    let project = &json["projects"][0];
    assert_eq!(project["untracked"], expected_untracked);
    let files = project["files"].as_array().unwrap();
    assert_eq!(files.len(), expected_untracked);
    assert!(files.iter().any(|file| file["path"] == "new.txt"));
    assert!(files.iter().any(|file| file["path"] == "empty.txt"));
    assert_eq!(project["resolved_base"]["recorded"], "main");
    assert_eq!(project["resolved_base"]["ref_name"], "main");
    assert!(project["resolved_base"]["merge_base"].as_str().is_some());
    assert!(project["resolved_base"]["fallback"].is_null());

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/untracked", "--mode", "working"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["untracked"], expected_untracked);
    assert_eq!(json["staged"], 0);
    let files = json["files"].as_array().unwrap();
    assert_eq!(files.len(), expected_untracked);
    assert!(files.iter().any(|file| file["path"] == "new.txt"));
    assert!(!files.iter().any(|file| file["path"] == "ignored.log"));

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/untracked", "--mode", "base"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["untracked"], expected_untracked);
    assert!(
        json["files"]
            .as_array()
            .unwrap()
            .iter()
            .any(|file| file["path"] == "new.txt")
    );
    assert_eq!(json["bases"][0]["project"], "A");
    assert_eq!(json["bases"][0]["resolved"]["recorded"], "main");
    assert!(
        json["bases"][0]["resolved"]["merge_base"]
            .as_str()
            .is_some()
    );

    for (path, needle) in [
        ("new.txt", "+line two"),
        ("bin.dat", "Binary files /dev/null and b/bin.dat differ"),
    ] {
        let output = grazing(&fixture.home)
            .args([
                "api",
                "patch",
                "parent/untracked",
                "--mode",
                "working",
                "--project",
                "A",
                "--path",
                path,
            ])
            .output()
            .unwrap();
        assert_success(&output);
        let json: Value = serde_json::from_slice(&output.stdout).unwrap();
        let text = json["text"].as_str().unwrap();
        assert!(text.contains(needle), "{path}: {text}");
    }
}

#[test]
fn working_reports_staged_changes_without_mixing_them() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "hint", &["--project", "A"]));
    let worktree = fixture.workspace("parent/hint").join("A");
    fs::write(worktree.join("new_staged.txt"), "staged new\n").unwrap();
    git(&worktree, &["add", "new_staged.txt"]);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/hint", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert!(project["files"].as_array().unwrap().is_empty());
    assert_eq!(project["staged"], 1);
    assert_eq!(project["untracked"], 0);
    assert_eq!(json["totals"]["staged"], 1);
    assert!(project["patch"].is_null());
    let output = grazing(&fixture.home)
        .args(["diff", "parent/hint"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("No unstaged changes."), "{stdout}");
    assert!(
        stdout.contains("note: 1 staged file not included in the working diff"),
        "{stdout}"
    );

    fs::write(worktree.join("new_untracked.txt"), "untracked new\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/hint", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    let paths = project["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(paths, vec!["new_untracked.txt"]);
    assert_eq!(project["staged"], 1);
    assert_eq!(project["untracked"], 1);
    assert_eq!(json["totals"]["staged"], 1);
    let patch = project["patch"].as_str().unwrap();
    assert!(patch.contains("new_untracked.txt"), "{patch}");
    assert!(!patch.contains("new_staged.txt"), "{patch}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/hint"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("note: 1 staged file not included in the working diff"),
        "{stdout}"
    );
    assert!(stdout.contains("new_untracked.txt"), "{stdout}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/hint", "--staged", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    let paths = project["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(paths, vec!["new_staged.txt"]);
    assert_eq!(project["untracked"], 0);
    assert_eq!(project["staged"], 0);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/hint", "--base", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let paths = json["projects"][0]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(paths, vec!["new_staged.txt", "new_untracked.txt"]);
    assert_eq!(json["projects"][0]["untracked"], 1);
}
