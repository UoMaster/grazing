#![cfg(unix)]

mod common;

use common::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn workspace(fixture: &Fixture, name: &str) -> PathBuf {
    fixture
        .home
        .join(format!(".grazing/workspace/parent/{name}"))
}

fn prepared(fixture: &Fixture, name: &str) -> (PathBuf, PathBuf, PathBuf, FakeGh) {
    let repo_a = fixture.repo("A");
    let repo_b = fixture.repo("B");
    let remote_a = bare_remote(fixture, "origin-a");
    let remote_b = bare_remote(fixture, "origin-b");
    add_remote(&repo_a, "origin", &remote_a);
    add_remote(&repo_b, "origin", &remote_b);
    assert_success(&run_create(
        fixture,
        name,
        &["--project", "A", "--project", "B"],
    ));
    let root = workspace(fixture, name);
    commit_file(&root.join("A"), "a.txt", "a\n", "add a");
    commit_file(&root.join("B"), "b.txt", "b\n", "add b");
    let output = grazing(&fixture.home)
        .args(["push", "-w", &format!("parent/{name}"), "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let fake = FakeGh::new(fixture);
    let mut command = grazing(&fixture.home);
    fake.configure(&mut command);
    let output = command
        .args(["pr", "-w", &format!("parent/{name}"), "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    (root, remote_a, remote_b, fake)
}

fn view(number: u64, state: &str) -> Value {
    json!({
        "number": number,
        "url": format!("https://github.com/acme/A/pull/{number}"),
        "state": "OPEN",
        "isDraft": false,
        "mergeable": "MERGEABLE",
        "mergeStateStatus": "CLEAN",
        "reviewDecision": "APPROVED",
        "statusCheckRollup": [
            {"name": "ci", "status": "COMPLETED", "conclusion": state}
        ]
    })
}

fn run(fixture: &Fixture, fake: &FakeGh, command: &str, name: &str, extra: &[&str]) -> Output {
    let mut process = grazing(&fixture.home);
    fake.configure(&mut process);
    process.args([command, "-w", &format!("parent/{name}")]);
    process.args(extra);
    process.output().unwrap()
}

fn remote_branch(remote: &Path, branch: &str) -> bool {
    Command::new("git")
        .args(["-C"])
        .arg(remote)
        .args([
            "show-ref",
            "--verify",
            "--quiet",
            &format!("refs/heads/{branch}"),
        ])
        .output()
        .unwrap()
        .status
        .success()
}

#[test]
fn checks_report_passing_pull_requests() {
    let fixture = Fixture::new();
    let (_, _, _, fake) = prepared(&fixture, "checks");
    fake.view(1, &view(1, "SUCCESS"));
    fake.view(2, &view(2, "SUCCESS"));
    let output = run(&fixture, &fake, "checks", "checks", &["--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["projects"], 2);
    assert_eq!(json["summary"]["passing"], 2);
    assert_eq!(json["summary"]["ready"], 2);
    assert_eq!(json["projects"][0]["ready"], true);
    assert_eq!(json["projects"][0]["check_state"], "passing");
}

#[test]
fn checks_fail_on_failing_checks() {
    let fixture = Fixture::new();
    let (_, _, _, fake) = prepared(&fixture, "checks-fail");
    fake.view(1, &view(1, "FAILURE"));
    fake.view(2, &view(2, "SUCCESS"));
    let output = run(&fixture, &fake, "checks", "checks-fail", &["--json"]);
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["failing"], 1);
    assert_eq!(json["summary"]["passing"], 1);
}

#[test]
fn checks_wait_returns_when_everything_is_ready() {
    let fixture = Fixture::new();
    let (_, _, _, fake) = prepared(&fixture, "checks-wait");
    fake.view(1, &view(1, "SUCCESS"));
    fake.view(2, &view(2, "SUCCESS"));
    let output = run(
        &fixture,
        &fake,
        "checks",
        "checks-wait",
        &["--wait", "--timeout", "5", "--interval", "1", "--json"],
    );
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["waited"], true);
    assert_eq!(json["timed_out"], false);
}

#[test]
fn checks_require_recorded_pull_requests() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "checks-none", &["--project", "A"]));
    let root = workspace(&fixture, "checks-none");
    commit_file(&root.join("A"), "a.txt", "a\n", "add a");
    let fake = FakeGh::new(&fixture);
    let output = run(&fixture, &fake, "checks", "checks-none", &["--json"]);
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["errors"], 1);
    assert!(
        json["projects"][0]["error"]
            .as_str()
            .unwrap()
            .contains("no pull request")
    );
}

#[test]
fn land_merges_ready_pull_requests() {
    let fixture = Fixture::new();
    let (root, _, _, fake) = prepared(&fixture, "land");
    fake.view(1, &view(1, "SUCCESS"));
    fake.view(2, &view(2, "SUCCESS"));
    let output = run(&fixture, &fake, "land", "land", &["--yes", "--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["merged"], 2);
    assert_eq!(json["summary"]["errors"], 0);
    assert!(root.is_dir());
    let log = fake.log();
    assert!(log.contains("pr merge 1 --squash"), "{log}");
    assert!(log.contains("pr merge 2 --squash"), "{log}");
}

#[test]
fn land_blocks_when_checks_are_pending() {
    let fixture = Fixture::new();
    let (_, _, _, fake) = prepared(&fixture, "land-blocked");
    fake.view(1, &view(1, "IN_PROGRESS"));
    fake.view(2, &view(2, "SUCCESS"));
    let output = run(
        &fixture,
        &fake,
        "land",
        "land-blocked",
        &["--yes", "--json"],
    );
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["blocked"], 1);
    assert!(!fake.log().contains("pr merge"));
}

#[test]
fn land_force_merges_pending_checks() {
    let fixture = Fixture::new();
    let (_, _, _, fake) = prepared(&fixture, "land-force");
    fake.view(1, &view(1, "IN_PROGRESS"));
    fake.view(2, &view(2, "SUCCESS"));
    let output = run(
        &fixture,
        &fake,
        "land",
        "land-force",
        &["--yes", "--force", "--json"],
    );
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["merged"], 2);
}

#[test]
fn land_dry_run_does_not_merge() {
    let fixture = Fixture::new();
    let (root, _, _, fake) = prepared(&fixture, "land-dry");
    fake.view(1, &view(1, "SUCCESS"));
    fake.view(2, &view(2, "SUCCESS"));
    let output = run(
        &fixture,
        &fake,
        "land",
        "land-dry",
        &["--dry-run", "--json"],
    );
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["would_merge"], 2);
    assert!(root.is_dir());
    assert!(!fake.log().contains("pr merge"));
}

#[test]
fn land_cleanup_requires_the_whole_workspace() {
    let fixture = Fixture::new();
    let (_, _, _, fake) = prepared(&fixture, "land-partial");
    fake.view(1, &view(1, "SUCCESS"));
    fake.view(2, &view(2, "SUCCESS"));
    let output = run(
        &fixture,
        &fake,
        "land",
        "land-partial",
        &["-p", "A", "--cleanup", "--yes", "--json"],
    );
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--cleanup requires the whole workspace"),
        "{stderr}"
    );
    assert!(!fake.log().contains("pr merge"));
}

#[test]
fn land_cleanup_removes_the_workspace_and_remote_branches() {
    let fixture = Fixture::new();
    let (root, remote_a, remote_b, fake) = prepared(&fixture, "land-clean");
    fake.view(1, &view(1, "SUCCESS"));
    fake.view(2, &view(2, "SUCCESS"));
    let output = run(
        &fixture,
        &fake,
        "land",
        "land-clean",
        &["--yes", "--cleanup", "--json"],
    );
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["merged"], 2);
    assert_eq!(json["workspace_deleted"], true);
    assert!(!root.exists());
    let registry = read_registry(&fixture);
    assert_eq!(registry["workspaces"].as_array().unwrap().len(), 0);
    assert!(!remote_branch(&remote_a, "land-clean"));
    assert!(!remote_branch(&remote_b, "land-clean"));
}
