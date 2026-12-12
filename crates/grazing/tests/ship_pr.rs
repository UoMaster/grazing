#![cfg(unix)]

mod common;

use common::*;
use serde_json::Value;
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
    commit_file(&root.join("A"), "a.txt", "a\n", "add a");
    commit_file(&root.join("B"), "b.txt", "b\n", "add b");
    let output = grazing(&fixture.home)
        .args(["push", "-w", &format!("parent/{name}"), "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    (root, FakeGh::new(fixture))
}

fn run_pr(fixture: &Fixture, fake: &FakeGh, name: &str, extra: &[&str]) -> std::process::Output {
    let mut command = grazing(&fixture.home);
    fake.configure(&mut command);
    command.args(["pr", "-w", &format!("parent/{name}")]);
    command.args(extra);
    command.output().unwrap()
}

#[test]
fn pr_creates_linked_pull_requests_and_records_them() {
    let fixture = Fixture::new();
    let (_root, fake) = prepared(&fixture, "pr");
    let output = run_pr(
        &fixture,
        &fake,
        "pr",
        &[
            "--title",
            "feat: add passkey login",
            "--body",
            "A shared body",
            "--draft",
            "--label",
            "feature",
            "--reviewer",
            "octocat",
            "--json",
        ],
    );
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["created"], 2);
    assert_eq!(json["summary"]["errors"], 0);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects[0]["state"], "created");
    assert_eq!(projects[0]["number"], 1);
    assert_eq!(projects[0]["url"], "https://github.com/acme/A/pull/1");
    assert_eq!(projects[1]["number"], 2);

    let registry = read_registry(&fixture);
    let record = registry_record(&registry, "pr");
    let projects = record["projects"].as_array().unwrap();
    assert_eq!(projects[0]["pull_request"]["number"], 1);
    assert_eq!(
        projects[0]["pull_request"]["url"],
        "https://github.com/acme/A/pull/1"
    );
    assert_eq!(projects[0]["pull_request"]["branch"], "pr");

    let log = fake.log();
    assert_eq!(log.matches("pr create").count(), 2, "{log}");
    assert_eq!(log.matches("pr edit").count(), 2, "{log}");
    assert!(log.contains("--draft"), "{log}");
    assert!(log.contains("--label feature"), "{log}");
    assert!(log.contains("--reviewer octocat"), "{log}");
}

#[test]
fn pr_is_idempotent_when_a_pull_request_is_recorded() {
    let fixture = Fixture::new();
    let (_root, fake) = prepared(&fixture, "pr-twice");
    let first = run_pr(&fixture, &fake, "pr-twice", &["--json"]);
    assert_success(&first);
    let second = run_pr(&fixture, &fake, "pr-twice", &["--json"]);
    assert_success(&second);
    let json: Value = serde_json::from_slice(&second.stdout).unwrap();
    assert_eq!(json["summary"]["created"], 0);
    assert_eq!(json["summary"]["existing"], 2);
    assert_eq!(fake.log().matches("pr create").count(), 2);
}

#[test]
fn pr_dry_run_does_not_call_gh() {
    let fixture = Fixture::new();
    let (_root, fake) = prepared(&fixture, "pr-dry");
    let output = run_pr(&fixture, &fake, "pr-dry", &["--dry-run", "--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["would_create"], 2);
    assert_eq!(fake.log(), "");
    let registry = read_registry(&fixture);
    assert!(registry_record(&registry, "pr-dry")["projects"][0]["pull_request"].is_null());
}

#[test]
fn pr_requires_a_pushed_branch() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "pr-unpushed",
        &["--project", "A", "--project", "B"],
    ));
    let root = workspace(&fixture, "pr-unpushed");
    commit_file(&root.join("A"), "a.txt", "a\n", "add a");
    commit_file(&root.join("B"), "b.txt", "b\n", "add b");
    let fake = FakeGh::new(&fixture);
    let output = run_pr(&fixture, &fake, "pr-unpushed", &["--json"]);
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["errors"], 2);
    assert!(
        json["projects"][0]["error"]
            .as_str()
            .unwrap()
            .contains("not pushed")
    );
}

#[test]
fn pr_body_defaults_to_the_workspace_intent() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    let remote = bare_remote(&fixture, "origin");
    add_remote(&repo, "origin", &remote);
    assert_success(&run_create(
        &fixture,
        "pr-intent",
        &[
            "--project",
            "A",
            "--intent",
            "add passkey login",
            "--base",
            "main",
        ],
    ));
    let root = workspace(&fixture, "pr-intent");
    commit_file(&root.join("A"), "a.txt", "a\n", "add a");
    let output = grazing(&fixture.home)
        .args(["push", "-w", "parent/pr-intent", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let fake = FakeGh::new(&fixture);
    let output = run_pr(&fixture, &fake, "pr-intent", &["--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["title"], "add passkey login");
    assert!(json["body"].as_str().unwrap().contains("add passkey login"));
}
