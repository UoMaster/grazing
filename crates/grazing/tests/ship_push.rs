mod common;

use common::*;
use serde_json::Value;
use std::path::Path;
use std::process::Command;

fn workspace(fixture: &Fixture, name: &str) -> std::path::PathBuf {
    fixture
        .home
        .join(format!(".grazing/workspace/parent/{name}"))
}

fn prepared(fixture: &Fixture, name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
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
    (workspace(fixture, name), remote_a)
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
fn push_sets_upstream_and_pushes_every_project() {
    let fixture = Fixture::new();
    let (root, remote) = prepared(&fixture, "push");
    commit_file(&root.join("A"), "a.txt", "a\n", "add a");
    commit_file(&root.join("B"), "b.txt", "b\n", "add b");

    let output = grazing(&fixture.home)
        .args(["push", "-w", "parent/push", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["pushed"], 2);
    assert_eq!(json["summary"]["errors"], 0);
    assert_eq!(json["projects"][0]["branch"], "push");
    assert_eq!(json["projects"][0]["remote"], "origin");
    assert!(remote_branch(&remote, "push"));
    assert_eq!(
        git_text(&root.join("A"), &["rev-parse", "--abbrev-ref", "@{u}"]),
        "origin/push"
    );
}

#[test]
fn push_twice_reports_up_to_date() {
    let fixture = Fixture::new();
    let (root, _) = prepared(&fixture, "push-twice");
    commit_file(&root.join("A"), "a.txt", "a\n", "add a");
    commit_file(&root.join("B"), "b.txt", "b\n", "add b");
    let run = |extra: &[&str]| {
        let mut command = grazing(&fixture.home);
        command.args(["push", "-w", "parent/push-twice"]);
        command.args(extra);
        command.output().unwrap()
    };
    assert_success(&run(&["--json"]));
    let output = run(&["--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["pushed"], 0);
    assert_eq!(json["summary"]["up_to_date"], 2);
}

#[test]
fn push_dry_run_does_not_create_the_remote_branch() {
    let fixture = Fixture::new();
    let (root, remote) = prepared(&fixture, "push-dry");
    commit_file(&root.join("A"), "a.txt", "a\n", "add a");
    commit_file(&root.join("B"), "b.txt", "b\n", "add b");
    let output = grazing(&fixture.home)
        .args(["push", "-w", "parent/push-dry", "--dry-run", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["dry_run"], true);
    assert!(!remote_branch(&remote, "push-dry"));
}

#[test]
fn push_reports_missing_remotes() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "push-none", &["--project", "A"]));
    let output = grazing(&fixture.home)
        .args(["push", "-w", "parent/push-none", "--json"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["errors"], 1);
    assert!(
        json["projects"][0]["error"]
            .as_str()
            .unwrap()
            .contains("no remote")
    );
}

#[test]
fn push_force_with_lease_is_explicit() {
    let fixture = Fixture::new();
    let (root, _) = prepared(&fixture, "push-lease");
    commit_file(&root.join("A"), "a.txt", "a\n", "add a");
    commit_file(&root.join("B"), "b.txt", "b\n", "add b");
    let output = grazing(&fixture.home)
        .args([
            "push",
            "-w",
            "parent/push-lease",
            "--force-with-lease",
            "--json",
        ])
        .output()
        .unwrap();
    assert_success(&output);
}
