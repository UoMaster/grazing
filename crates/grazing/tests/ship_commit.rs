mod common;

use common::*;
use serde_json::Value;
use std::fs;

fn workspace(fixture: &Fixture, name: &str) -> std::path::PathBuf {
    fixture
        .home
        .join(format!(".grazing/workspace/parent/{name}"))
}

fn create(fixture: &Fixture, name: &str) {
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        fixture,
        name,
        &["--project", "A", "--project", "B"],
    ));
}

#[test]
fn commit_stages_and_commits_every_project() {
    let fixture = Fixture::new();
    create(&fixture, "commit");
    let root = workspace(&fixture, "commit");
    fs::write(root.join("A/a.txt"), "a\n").unwrap();
    fs::write(root.join("B/b.txt"), "b\n").unwrap();

    let output = grazing(&fixture.home)
        .args([
            "commit",
            "-w",
            "parent/commit",
            "-a",
            "-m",
            "feat: add passkey login",
            "--json",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["projects"], 2);
    assert_eq!(json["summary"]["committed"], 2);
    assert_eq!(json["summary"]["errors"], 0);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects[0]["state"], "committed");
    assert!(projects[0]["commit"].as_str().unwrap().len() >= 7);
    assert_eq!(
        git_text(&root.join("A"), &["log", "-1", "--format=%s"]),
        "feat: add passkey login"
    );
    assert_eq!(
        git_text(&root.join("B"), &["log", "-1", "--format=%s"]),
        "feat: add passkey login"
    );
    assert_eq!(git_text(&root.join("A"), &["status", "--porcelain"]), "");
    assert_eq!(git_text(&root.join("B"), &["status", "--porcelain"]), "");
}

#[test]
fn commit_without_all_reports_unstaged_changes() {
    let fixture = Fixture::new();
    create(&fixture, "unstaged");
    let root = workspace(&fixture, "unstaged");
    fs::write(root.join("A/a.txt"), "a\n").unwrap();

    let output = grazing(&fixture.home)
        .args([
            "commit",
            "-w",
            "parent/unstaged",
            "-m",
            "feat: add passkey login",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["committed"], 0);
    assert_eq!(json["summary"]["nothing_staged"], 1);
    assert_eq!(json["summary"]["clean"], 1);
    assert_eq!(json["projects"][0]["state"], "nothing-staged");
    assert_eq!(
        git_text(&root.join("A"), &["log", "-1", "--format=%s"]),
        "base A"
    );
}

#[test]
fn commit_dry_run_changes_nothing() {
    let fixture = Fixture::new();
    create(&fixture, "commit-dry");
    let root = workspace(&fixture, "commit-dry");
    fs::write(root.join("A/a.txt"), "a\n").unwrap();

    let output = grazing(&fixture.home)
        .args([
            "commit",
            "-w",
            "parent/commit-dry",
            "-a",
            "-m",
            "feat: add passkey login",
            "--dry-run",
            "--json",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["dry_run"], true);
    assert_eq!(json["summary"]["would_commit"], 1);
    assert_eq!(json["summary"]["clean"], 1);
    assert_eq!(json["projects"][0]["state"], "would-commit");
    assert_eq!(
        git_text(&root.join("A"), &["log", "-1", "--format=%s"]),
        "base A"
    );
    assert_eq!(
        git_text(&root.join("A"), &["status", "--porcelain"]),
        "?? a.txt"
    );
}

#[test]
fn commit_ai_uses_the_configured_model() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "commit-ai", &["--project", "A"]));
    let root = workspace(&fixture, "commit-ai");
    fs::write(root.join("A/a.txt"), "a\n").unwrap();
    let mut server = MockServer::start(
        r#"{"choices":[{"message":{"content":"{\"message\":\"feat(auth): add passkey login\"}"}}]}"#,
    );
    write_model_config(&fixture.home, server.url(), "deepseek-flash");

    let output = grazing(&fixture.home)
        .args(["commit", "-w", "parent/commit-ai", "-a", "--ai", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["state"], "committed");
    assert_eq!(
        json["projects"][0]["message"],
        "feat(auth): add passkey login"
    );
    assert_eq!(
        git_text(&root.join("A"), &["log", "-1", "--format=%s"]),
        "feat(auth): add passkey login"
    );
    server.finish();
    let request = server.requests().join("\n");
    assert!(request.contains("Staged diff"), "{request}");
}

#[test]
fn commit_reports_a_clean_workspace_without_failing() {
    let fixture = Fixture::new();
    create(&fixture, "clean");
    let output = grazing(&fixture.home)
        .args([
            "commit",
            "-w",
            "parent/clean",
            "-a",
            "-m",
            "feat: add passkey login",
            "--json",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["committed"], 0);
    assert_eq!(json["summary"]["clean"], 2);
}
