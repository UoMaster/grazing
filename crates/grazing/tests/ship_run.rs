#![cfg(unix)]

mod common;

use common::*;
use serde_json::{Value, json};
use std::path::PathBuf;

fn workspace(fixture: &Fixture, name: &str) -> PathBuf {
    fixture
        .home
        .join(format!(".grazing/workspace/parent/{name}"))
}

fn prepared(fixture: &Fixture, name: &str) -> (PathBuf, FakeGh) {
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
    std::fs::write(root.join("A/a.txt"), "a\n").unwrap();
    std::fs::write(root.join("B/b.txt"), "b\n").unwrap();
    (root, FakeGh::new(fixture))
}

fn run_ship(fixture: &Fixture, fake: &FakeGh, name: &str, extra: &[&str]) -> std::process::Output {
    let mut command = grazing(&fixture.home);
    fake.configure(&mut command);
    command.args([
        "ship",
        "-w",
        &format!("parent/{name}"),
        "-a",
        "-m",
        "feat: add passkey login",
    ]);
    command.args(extra);
    command.output().unwrap()
}

fn view(number: u64) -> Value {
    json!({
        "number": number,
        "url": format!("https://github.com/acme/A/pull/{number}"),
        "state": "OPEN",
        "isDraft": false,
        "mergeable": "MERGEABLE",
        "mergeStateStatus": "CLEAN",
        "statusCheckRollup": [
            {"name": "ci", "status": "COMPLETED", "conclusion": "SUCCESS"}
        ]
    })
}

#[test]
fn ship_commits_pushes_and_opens_pull_requests() {
    let fixture = Fixture::new();
    let (root, fake) = prepared(&fixture, "ship");
    let output = run_ship(&fixture, &fake, "ship", &["--yes", "--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["commit"]["summary"]["committed"], 2);
    assert_eq!(json["push"]["summary"]["pushed"], 2);
    assert_eq!(json["pr"]["summary"]["created"], 2);
    assert_eq!(json["land"], Value::Null);
    assert_eq!(
        git_text(&root.join("A"), &["log", "-1", "--format=%s"]),
        "feat: add passkey login"
    );
    let registry = read_registry(&fixture);
    let record = registry_record(&registry, "ship");
    assert_eq!(record["projects"][0]["pull_request"]["number"], 1);
    assert_eq!(record["projects"][1]["pull_request"]["number"], 2);
}

#[test]
fn ship_skips_projects_without_changes() {
    let fixture = Fixture::new();
    let repo_a = fixture.repo("A");
    let repo_b = fixture.repo("B");
    let remote_a = bare_remote(&fixture, "origin-a");
    let remote_b = bare_remote(&fixture, "origin-b");
    add_remote(&repo_a, "origin", &remote_a);
    add_remote(&repo_b, "origin", &remote_b);
    assert_success(&run_create(
        &fixture,
        "ship-skip",
        &["--project", "A", "--project", "B"],
    ));
    let root = workspace(&fixture, "ship-skip");
    std::fs::write(root.join("A/a.txt"), "a\n").unwrap();
    let fake = FakeGh::new(&fixture);
    fake.view(1, &view(1));
    let output = run_ship(&fixture, &fake, "ship-skip", &["--land", "--yes", "--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["pr"]["summary"]["created"], 1);
    assert_eq!(json["pr"]["summary"]["no_commits"], 1);
    assert_eq!(json["land"]["summary"]["merged"], 1);
    assert_eq!(json["land"]["summary"]["nothing_to_land"], 1);
    assert!(!fake.log().contains("pr merge 2"));
}

#[test]
fn ship_with_land_waits_and_merges() {
    let fixture = Fixture::new();
    let (root, fake) = prepared(&fixture, "ship-land");
    fake.view(1, &view(1));
    fake.view(2, &view(2));
    let output = run_ship(&fixture, &fake, "ship-land", &["--land", "--yes", "--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["pr"]["summary"]["created"], 2);
    assert_eq!(json["land"]["summary"]["merged"], 2);
    assert_eq!(json["land"]["workspace_deleted"], false);
    assert!(root.is_dir());
    let log = fake.log();
    assert!(log.contains("pr merge 1 --squash"), "{log}");
    assert!(log.contains("pr merge 2 --squash"), "{log}");
}

#[test]
fn ship_with_land_and_cleanup_removes_the_workspace() {
    let fixture = Fixture::new();
    let (root, fake) = prepared(&fixture, "ship-clean");
    fake.view(1, &view(1));
    fake.view(2, &view(2));
    let output = run_ship(
        &fixture,
        &fake,
        "ship-clean",
        &["--land", "--cleanup", "--yes", "--json"],
    );
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["land"]["summary"]["merged"], 2);
    assert_eq!(json["land"]["workspace_deleted"], true);
    assert!(!root.exists());
    assert_eq!(
        read_registry(&fixture)["workspaces"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn ship_requires_yes_without_a_terminal() {
    let fixture = Fixture::new();
    let (_root, fake) = prepared(&fixture, "ship-no-yes");
    let output = run_ship(&fixture, &fake, "ship-no-yes", &["--json"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("refusing to continue without --yes"),
        "{stderr}"
    );
}

#[test]
fn ship_dry_run_changes_nothing() {
    let fixture = Fixture::new();
    let (root, fake) = prepared(&fixture, "ship-dry");
    let output = run_ship(&fixture, &fake, "ship-dry", &["--dry-run", "--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["dry_run"], true);
    assert_eq!(json["commit"]["summary"]["would_commit"], 2);
    assert_eq!(json["push"]["dry_run"], true);
    assert_eq!(json["push"]["summary"]["would_push"], 2);
    assert_eq!(json["pr"]["summary"]["would_create"], 2);
    assert_eq!(
        git_text(&root.join("A"), &["log", "-1", "--format=%s"]),
        "base A"
    );
    assert_eq!(
        read_registry(&fixture)["workspaces"][0]["projects"][0]["pull_request"],
        Value::Null
    );
}

#[test]
fn ship_stops_when_a_pull_request_cannot_be_created() {
    let fixture = Fixture::new();
    let (root, fake) = prepared(&fixture, "ship-fail");
    let mut command = grazing(&fixture.home);
    fake.configure(&mut command);
    command.env("GRAZING_GH", fixture.temp().join("missing-gh"));
    let output = command
        .args([
            "ship",
            "-w",
            "parent/ship-fail",
            "-a",
            "-m",
            "feat: add passkey login",
            "--yes",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(json["pr"].is_null());
    assert!(json["commit"]["summary"]["committed"].as_u64().unwrap() == 2);
    assert!(root.is_dir());
}
