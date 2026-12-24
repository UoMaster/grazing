mod common;

use common::*;
use serde_json::Value;
use std::fs;

#[test]
fn diff_base_uses_merge_base_after_base_advances() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "feature",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/feature").join("A");
    commit_file(
        &worktree,
        "feature.txt",
        "feature one\nfeature two\n",
        "add feature",
    );
    fs::write(worktree.join("base.txt"), "uncommitted base edit\n").unwrap();
    fs::write(worktree.join("untracked.txt"), "untracked line\n").unwrap();
    commit_file(&repo, "base-only.txt", "base only\n", "advance base");
    commit_file(
        &repo,
        "base-later.txt",
        "base later\n",
        "advance base again",
    );

    let output = grazing(&fixture.home)
        .args(["diff", "parent/feature", "--base", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["mode"], "base");
    let project = &json["projects"][0];
    assert!(project["error"].is_null(), "{}", project["error"]);
    let files = project["files"].as_array().unwrap();
    let paths = files
        .iter()
        .map(|file| file["path"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(paths, vec!["base.txt", "feature.txt", "untracked.txt"]);
    assert_eq!(json["totals"]["files"], 3);
    assert_eq!(json["totals"]["additions"], 4);
    assert_eq!(json["totals"]["deletions"], 1);
    let patch = project["patch"].as_str().unwrap();
    assert!(patch.contains("+feature one"), "{patch}");
    assert!(patch.contains("+feature two"), "{patch}");
    assert!(patch.contains("+uncommitted base edit"), "{patch}");
    assert!(patch.contains("+untracked line"), "{patch}");
    assert!(!patch.contains("base-only.txt"), "{patch}");
    assert!(!patch.contains("base-later.txt"), "{patch}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/feature", "--base", "--stat"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("3 files changed"), "{stdout}");
    assert!(stdout.contains("4 insertions(+)"), "{stdout}");
    assert!(stdout.contains("1 deletion(-)"), "{stdout}");
    assert!(!stdout.contains("base-only.txt"), "{stdout}");
    assert!(!stdout.contains("base-later.txt"), "{stdout}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/feature", "--base", "--name-only"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    for path in ["base.txt", "feature.txt", "untracked.txt"] {
        assert!(stdout.contains(path), "{stdout}");
    }
    assert!(!stdout.contains("base-only.txt"), "{stdout}");
    assert!(!stdout.contains("base-later.txt"), "{stdout}");

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/feature", "--mode", "base"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["untracked"], 1);
    assert_eq!(json["errors"].as_array().unwrap().len(), 0);
    assert_eq!(json["bases"][0]["project"], "A");
    assert_eq!(json["bases"][0]["resolved"]["recorded"], "main");
    assert!(
        json["bases"][0]["resolved"]["merge_base"]
            .as_str()
            .is_some()
    );
    let files = json["files"].as_array().unwrap();
    let paths = files
        .iter()
        .map(|file| file["path"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(paths, vec!["base.txt", "feature.txt", "untracked.txt"]);
    assert_eq!(
        files
            .iter()
            .map(|file| file["additions"].as_u64().unwrap())
            .sum::<u64>(),
        4
    );
    assert_eq!(
        files
            .iter()
            .map(|file| file["deletions"].as_u64().unwrap())
            .sum::<u64>(),
        1
    );

    for (path, needle) in [
        ("feature.txt", "+feature one"),
        ("untracked.txt", "+untracked line"),
    ] {
        let output = grazing(&fixture.home)
            .args([
                "api",
                "patch",
                "parent/feature",
                "--mode",
                "base",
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

    for path in ["base-only.txt", "base-later.txt"] {
        let output = grazing(&fixture.home)
            .args([
                "api",
                "patch",
                "parent/feature",
                "--mode",
                "base",
                "--project",
                "A",
                "--path",
                path,
            ])
            .output()
            .unwrap();
        assert_success(&output);
        let json: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(json["text"], "", "{path}");
    }
}

#[test]
fn diff_base_is_empty_when_only_base_advances() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "quiet",
        &["--project", "A", "--base", "main"],
    ));
    commit_file(&repo, "base-only.txt", "base only\n", "advance base");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/quiet", "--base", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["mode"], "base");
    assert!(json["projects"][0]["files"].as_array().unwrap().is_empty());
    assert!(json["projects"][0]["patch"].is_null());
    assert_eq!(json["totals"]["files"], 0);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/quiet", "--base"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("No changes."), "{stdout}");

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/quiet", "--mode", "base"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(json["files"].as_array().unwrap().is_empty());
    assert!(json["errors"].as_array().unwrap().is_empty());
}

#[test]
fn diff_base_falls_back_to_stored_oid_when_base_branch_missing() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "missing",
        &["--project", "A", "--base", "main"],
    ));
    let stored = read_registry(&fixture)["workspaces"][0]["projects"][0]["base_oid"]
        .as_str()
        .expect("base_oid missing")
        .to_string();
    let worktree = fixture.workspace("parent/missing").join("A");
    fs::write(worktree.join("untracked.txt"), "untracked\n").unwrap();
    git(&repo, &["checkout", "--detach"]);
    git(&repo, &["branch", "-D", "main"]);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/missing", "--base", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert!(project["error"].is_null(), "{}", project["error"]);
    let paths = project["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(paths, vec!["untracked.txt"]);
    assert_eq!(project["resolved_base"]["fallback"], "base_oid");
    assert_eq!(project["resolved_base"]["merge_base"], stored);
    let warnings = project["warnings"].as_array().unwrap();
    assert!(
        warnings
            .iter()
            .any(|warning| warning.as_str().unwrap().contains("not found")),
        "{warnings:?}"
    );
    let patch = project["patch"].as_str().unwrap();
    assert!(patch.contains("+untracked"), "{patch}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("stored base commit"), "{stderr}");

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/missing", "--mode", "base"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["files"][0]["path"], "untracked.txt");
    assert_eq!(json["bases"][0]["resolved"]["fallback"], "base_oid");
    assert!(
        json["bases"][0]["resolved"]["warning"]
            .as_str()
            .unwrap()
            .contains("stored base commit")
    );

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/missing",
            "--mode",
            "base",
            "--project",
            "A",
            "--path",
            "untracked.txt",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(json["text"].as_str().unwrap().contains("+untracked"));
}

#[test]
fn diff_base_reports_unrelated_history() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "orphan",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/orphan").join("A");
    git(&worktree, &["checkout", "--orphan", "unrelated"]);
    git(&worktree, &["rm", "-rf", "."]);
    fs::write(worktree.join("orphan.txt"), "orphan\n").unwrap();
    git(&worktree, &["add", "-A"]);
    git(&worktree, &["commit", "-q", "-m", "orphan commit"]);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/orphan", "--base", "--json"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    let error = project["error"].as_str().unwrap();
    assert!(error.contains("main"), "{error}");
    assert!(error.contains("common ancestor"), "{error}");
    assert!(project["files"].as_array().unwrap().is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("common ancestor"), "{stderr}");

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/orphan", "--mode", "base"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(json["files"].as_array().unwrap().is_empty());
    let errors = json["errors"].as_array().unwrap();
    assert_eq!(errors.len(), 1);
    let error = errors[0][1].as_str().unwrap();
    assert!(error.contains("common ancestor"), "{error}");

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/orphan",
            "--mode",
            "base",
            "--project",
            "A",
            "--path",
            "base.txt",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("common ancestor"), "{stderr}");
}

#[test]
fn diff_base_after_base_merges_feature_shows_working_changes() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "merged",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/merged").join("A");
    commit_file(&worktree, "feature.txt", "feature\n", "add feature");
    git(&repo, &["merge", "--no-edit", "merged"]);
    commit_file(&repo, "base-only.txt", "base only\n", "advance base");
    fs::write(worktree.join("base.txt"), "uncommitted base edit\n").unwrap();
    fs::write(worktree.join("untracked.txt"), "untracked\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/merged", "--base", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert!(project["error"].is_null(), "{}", project["error"]);
    let files = project["files"].as_array().unwrap();
    let paths = files
        .iter()
        .map(|file| file["path"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(paths, vec!["base.txt", "untracked.txt"]);
    let patch = project["patch"].as_str().unwrap();
    assert!(patch.contains("+uncommitted base edit"), "{patch}");
    assert!(patch.contains("+untracked"), "{patch}");
    assert!(!patch.contains("feature.txt"), "{patch}");
    assert!(!patch.contains("base-only.txt"), "{patch}");

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/merged",
            "--mode",
            "base",
            "--project",
            "A",
            "--path",
            "base-only.txt",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["text"], "");
}

#[test]
fn diff_non_base_modes_still_work_with_advanced_base() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "modes",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/modes").join("A");
    commit_file(&repo, "base-only.txt", "base only\n", "advance base");
    fs::write(worktree.join("base.txt"), "working change\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/modes", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let files = json["projects"][0]["files"].as_array().unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0]["path"], "base.txt");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/modes", "--staged", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(json["projects"][0]["files"].as_array().unwrap().is_empty());
}
