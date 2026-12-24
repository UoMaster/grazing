mod common;

use common::*;
use serde_json::Value;
use std::fs;

fn api_patch(fixture: &Fixture, workspace: &str, path: &str) -> Value {
    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            workspace,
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
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn untracked_nested_repository_is_visible_and_counts_match() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "nested", &["--project", "A"]));
    let worktree = fixture.workspace("parent/nested").join("A");
    let nested = worktree.join("nested");
    fs::create_dir_all(&nested).unwrap();
    let output = std::process::Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(&nested)
        .output()
        .unwrap();
    assert!(output.status.success());
    commit_file(&nested, "inner.txt", "inner\n", "inner");
    fs::write(worktree.join("plain.txt"), "plain\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/nested", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert_eq!(project["untracked"], 2);
    assert_eq!(json["totals"]["untracked"], 2);
    let files = project["files"].as_array().unwrap();
    let nested_entry = files
        .iter()
        .find(|file| file["path"] == "nested/")
        .expect("nested repository entry missing");
    assert_eq!(nested_entry["status"], "untracked");
    assert_eq!(nested_entry["additions"], 0);
    assert!(files.iter().any(|file| file["path"] == "plain.txt"));
    let warnings = project["warnings"].as_array().unwrap();
    assert!(
        warnings.iter().any(|warning| {
            let text = warning.as_str().unwrap();
            text.contains("nested/") && text.contains("cannot be expanded")
        }),
        "{warnings:?}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cannot be expanded"), "{stderr}");

    let output = grazing(&fixture.home)
        .args(["status", "parent/nested", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["projects"][0]["untracked"], 2);
    assert_eq!(status["projects"][0]["dirty"], 2);

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/nested", "--mode", "working"])
        .output()
        .unwrap();
    assert_success(&output);
    let api: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(api["untracked"], 2);
    assert_eq!(api["untracked_truncated"], false);
    assert!(
        api["files"]
            .as_array()
            .unwrap()
            .iter()
            .any(|file| file["path"] == "nested/")
    );
    assert!(api["errors"].as_array().unwrap().iter().any(|error| {
        error[0] == "A"
            && error[1]
                .as_str()
                .unwrap()
                .contains("nested Git repository or directory")
    }));
    let patch = api_patch(&fixture, "parent/nested", "nested/");
    assert_eq!(patch["text"], "");
}

#[test]
fn untracked_limit_exposes_total_and_truncation() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "limit", &["--project", "A"]));
    let worktree = fixture.workspace("parent/limit").join("A");
    let directory = worktree.join("u");
    fs::create_dir_all(&directory).unwrap();
    for index in 0..2001 {
        fs::write(directory.join(format!("{index:04}.txt")), "x\n").unwrap();
    }

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/limit", "--mode", "working"])
        .output()
        .unwrap();
    assert_success(&output);
    let api: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(api["untracked"], 2001);
    assert_eq!(api["untracked_truncated"], true);
    assert_eq!(api["files"].as_array().unwrap().len(), 2000);
    assert!(api["errors"].as_array().unwrap().iter().any(|error| {
        let text = error[1].as_str().unwrap();
        text.contains("more than 2000 untracked files") && text.contains("2001 total")
    }));

    let output = grazing(&fixture.home)
        .args(["diff", "parent/limit", "--stat", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert_eq!(project["untracked"], 2001);
    assert_eq!(project["untracked_truncated"], true);
    assert_eq!(json["totals"]["untracked"], 2001);
    assert_eq!(json["totals"]["untracked_truncated"], true);
    assert_eq!(project["files"].as_array().unwrap().len(), 2000);
    assert!(
        project["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| {
                let text = warning.as_str().unwrap();
                text.contains("more than 2000 untracked files") && text.contains("2001 total")
            })
    );

    let output = grazing(&fixture.home)
        .args(["status", "parent/limit", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["projects"][0]["untracked"], 2001);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/limit", "--name-only"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("note: untracked file lists are truncated"),
        "{stdout}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("2001 total"), "{stderr}");

    let patch = api_patch(&fixture, "parent/limit", "u/2000.txt");
    assert!(
        patch["text"]
            .as_str()
            .unwrap()
            .contains("diff --git a/u/2000.txt b/u/2000.txt"),
        "{patch}"
    );
}

#[test]
fn quoted_untracked_patches_apply_cleanly() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "apply", &["--project", "A"]));
    let worktree = fixture.workspace("parent/apply").join("A");
    let names: &[&str] = if cfg!(unix) {
        &[
            "tab\tname.txt",
            "quote\"file.txt",
            "back\\slash.txt",
            "new\nline.txt",
            "space name.txt",
            "中文 文件.txt",
        ]
    } else {
        &["space name.txt", "中文 文件.txt", "bracket[1].txt"]
    };
    for (index, name) in names.iter().enumerate() {
        fs::write(
            worktree.join(name),
            format!("alpha {index}\nbeta {index}\n"),
        )
        .unwrap();
    }

    let target = fixture.temp().join("apply-target");
    fs::create_dir_all(&target).unwrap();
    git(&target, &["init", "-q", "-b", "main"]);
    commit_file(&target, "base.txt", "base\n", "base");

    for (index, name) in names.iter().enumerate() {
        let patch = api_patch(&fixture, "parent/apply", name);
        let text = patch["text"].as_str().unwrap();
        assert_eq!(patch["truncated"], false);
        assert!(text.contains("new file mode 100644"), "{name}: {text}");
        let path = fixture.temp().join(format!("special-{index}.patch"));
        fs::write(&path, text).unwrap();
        git(&target, &["apply", "--check", path.to_str().unwrap()]);
        git(&target, &["apply", path.to_str().unwrap()]);
        assert_eq!(
            fs::read_to_string(target.join(name)).unwrap(),
            format!("alpha {index}\nbeta {index}\n")
        );
    }
}

#[cfg(unix)]
#[test]
fn unreadable_untracked_file_surfaces_error() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "unreadable", &["--project", "A"]));
    let worktree = fixture.workspace("parent/unreadable").join("A");
    let path = worktree.join("secret.txt");
    fs::write(&path, "secret\n").unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o000);
    fs::set_permissions(&path, permissions).unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/unreadable", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert!(
        project["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| {
                let text = warning.as_str().unwrap();
                text.contains("secret.txt")
            })
    );
    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/unreadable", "--mode", "working"])
        .output()
        .unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o644);
    fs::set_permissions(&path, permissions).unwrap();
    assert_success(&output);
    let api: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        api["errors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|error| { error[0] == "A" && error[1].as_str().unwrap().contains("secret.txt") })
    );
}
