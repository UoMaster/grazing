mod common;

use common::*;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn add_remote(fixture: &Fixture, repo: &Path) -> PathBuf {
    let remote = fixture.temp().join(format!(
        "origin-{}.git",
        repo.file_name().unwrap().to_string_lossy()
    ));
    let output = std::process::Command::new("git")
        .args(["init", "--bare", "-q"])
        .arg(&remote)
        .output()
        .unwrap();
    assert!(output.status.success());
    let remote_url = remote.to_string_lossy().to_string();
    git(repo, &["remote", "add", "origin", &remote_url]);
    git(repo, &["push", "-q", "origin", "HEAD:main"]);
    git(repo, &["fetch", "-q", "origin"]);
    remote
}

#[test]
fn remove_project_allows_a_fresh_branch_over_an_unpushed_base() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");
    add_remote(&fixture, &a);
    add_remote(&fixture, &b);
    commit_file(&b, "local.txt", "local\n", "local work");
    assert_success(&run_create(
        &fixture,
        "fresh",
        &["--project", "A", "--base", "main"],
    ));
    assert_success(&run_add(
        &fixture,
        Some("parent/fresh"),
        &["--project", "B", "--base", "main"],
        None,
    ));
    let workspace = fixture.workspace("parent/fresh");

    let output = grazing(&fixture.home)
        .args([
            "remove",
            "--workspace",
            "parent/fresh",
            "--project",
            "B",
            "--yes",
            "--json",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert_eq!(project["name"], "B");
    assert_eq!(project["unpushed"], 0);
    assert_eq!(project["unmerged"], 0);
    assert_eq!(project["branch_deleted"], "fresh");
    assert!(json["blockers"].as_array().unwrap().is_empty());
    assert!(!workspace.join("B").exists());
    assert!(workspace.join("A").is_dir());
    assert!(!git_text(&b, &["branch", "--list", "fresh"]).contains("fresh"));
    assert!(git_text(&b, &["branch", "--list", "main"]).contains("main"));
    assert!(git_text(&b, &["rev-parse", "main"]).contains(&git_text(&b, &["rev-parse", "HEAD"])));
}

#[test]
fn workspace_removal_allows_fresh_branches_over_an_unpushed_base() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    add_remote(&fixture, &a);
    commit_file(&a, "local.txt", "local\n", "local work");
    assert_success(&run_create(
        &fixture,
        "fresh-ws",
        &["--project", "A", "--base", "main"],
    ));
    let workspace = fixture.workspace("parent/fresh-ws");

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/fresh-ws", "--dry-run", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["unpushed"], 0);
    assert_eq!(json["projects"][0]["unmerged"], 0);
    assert!(json["blockers"].as_array().unwrap().is_empty());

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/fresh-ws", "--yes"])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(!workspace.exists());
    assert!(!git_text(&a, &["branch", "--list", "fresh-ws"]).contains("fresh-ws"));
    assert!(git_text(&a, &["branch", "--list", "main"]).contains("main"));
}
