mod common;

use common::*;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

fn sync(fixture: &Fixture, workspace: &str, extra: &[&str]) -> std::process::Output {
    let mut command = grazing(&fixture.home);
    command.args(["sync", "-w", workspace]);
    command.args(extra);
    command.output().unwrap()
}

fn create_workspace(fixture: &Fixture, name: &str) -> (PathBuf, PathBuf) {
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        fixture,
        name,
        &["--project", "A", "--project", "B"],
    ));
    (
        fixture
            .home
            .join(format!(".grazing/workspace/parent/{name}")),
        fixture.parent.join("A"),
    )
}

fn conflict_workspace(fixture: &Fixture, name: &str) -> (PathBuf, PathBuf) {
    let (workspace, repo_a) = create_workspace(fixture, name);
    let repo_b = fixture.parent.join("B");
    commit_file(&repo_a, "base.txt", "main change\n", "main change");
    commit_file(&repo_b, "main-b.txt", "main b\n", "main b");
    let worktree_a = workspace.join("A");
    commit_file(
        &worktree_a,
        "base.txt",
        "feature change\n",
        "feature change",
    );
    (workspace, worktree_a)
}

#[test]
fn sync_rebases_onto_local_base() {
    let fixture = Fixture::new();
    let (workspace, repo_a) = create_workspace(&fixture, "rebase");
    let repo_b = fixture.parent.join("B");
    commit_file(&repo_a, "main-a.txt", "main a\n", "main a");
    commit_file(&repo_b, "main-b.txt", "main b\n", "main b");

    let output = sync(&fixture, "parent/rebase", &["--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["action"], "sync");
    assert_eq!(json["mode"], "rebase");
    assert_eq!(json["summary"]["updated"], 2);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects[0]["state"], "rebased");
    assert_eq!(projects[0]["base"], "main");
    assert_eq!(projects[0]["behind"], 1);
    assert_eq!(projects[1]["state"], "rebased");
    assert!(workspace.join("A/main-a.txt").is_file());
    assert!(workspace.join("B/main-b.txt").is_file());

    let output = sync(&fixture, "parent/rebase", &["--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["state"], "up-to-date");
    assert_eq!(json["summary"]["up_to_date"], 2);
}

#[test]
fn sync_uses_the_upstream_of_a_local_base() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    let remote = fixture.temp().join("origin.git");
    let output = std::process::Command::new("git")
        .args(["init", "--bare", "-q"])
        .arg(&remote)
        .output()
        .unwrap();
    assert!(output.status.success());
    let remote_url = remote.to_string_lossy().to_string();
    git(&repo, &["remote", "add", "origin", &remote_url]);
    git(&repo, &["push", "-q", "-u", "origin", "main"]);
    assert_success(&run_create(
        &fixture,
        "upstream",
        &["--project", "A", "--base", "main"],
    ));

    let clone = fixture.temp().join("clone");
    let output = std::process::Command::new("git")
        .args(["clone", "-q", "-b", "main"])
        .arg(&remote)
        .arg(&clone)
        .env("GIT_CONFIG_GLOBAL", git_config_path())
        .env("GIT_CONFIG_SYSTEM", git_config_path())
        .env("GIT_AUTHOR_NAME", "Test Author")
        .env("GIT_AUTHOR_EMAIL", "author@example.com")
        .env("GIT_COMMITTER_NAME", "Test Author")
        .env("GIT_COMMITTER_EMAIL", "author@example.com")
        .output()
        .unwrap();
    assert!(output.status.success());
    commit_file(&clone, "remote.txt", "remote\n", "advance remote");
    git(&clone, &["push", "-q", "origin", "main"]);

    let output = sync(&fixture, "parent/upstream", &["--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert_eq!(project["recorded_base"], "main");
    assert_eq!(project["base"], "origin/main");
    assert_eq!(project["state"], "rebased");
    assert_eq!(project["behind"], 1);
    let workspace = fixture.home.join(".grazing/workspace/parent/upstream");
    assert_eq!(
        fs::read_to_string(workspace.join("A/remote.txt")).unwrap(),
        "remote\n"
    );
}

#[test]
fn sync_reports_conflicts_and_continues() {
    let fixture = Fixture::new();
    let (workspace, worktree_a) = conflict_workspace(&fixture, "conflict");

    let output = sync(&fixture, "parent/conflict", &["--json"]);
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["conflicts"], 1);
    assert_eq!(json["summary"]["updated"], 1);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects[0]["state"], "conflict");
    assert_eq!(projects[0]["files"][0], "base.txt");
    assert_eq!(projects[1]["state"], "rebased");
    assert!(workspace.join("B/main-b.txt").is_file());
    assert!(workspace.join(".grazing/sync.json").is_file());

    let output = sync(&fixture, "parent/conflict", &["--json"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("previous sync is still in progress"),
        "{stderr}"
    );

    fs::write(worktree_a.join("base.txt"), "resolved\n").unwrap();
    git(&worktree_a, &["add", "base.txt"]);
    let output = sync(&fixture, "parent/conflict", &["--continue", "--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["action"], "continue");
    assert_eq!(json["projects"][0]["state"], "continued");
    assert_eq!(json["summary"]["updated"], 1);
    assert!(!workspace.join(".grazing/sync.json").exists());
    assert_eq!(
        fs::read_to_string(worktree_a.join("base.txt")).unwrap(),
        "resolved\n"
    );
}

#[test]
fn sync_aborts_a_conflicted_rebase() {
    let fixture = Fixture::new();
    let (workspace, worktree_a) = conflict_workspace(&fixture, "abort");

    let output = sync(&fixture, "parent/abort", &["--json"]);
    assert!(!output.status.success());
    assert!(workspace.join(".grazing/sync.json").is_file());

    let output = sync(&fixture, "parent/abort", &["--abort", "--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["action"], "abort");
    assert_eq!(json["projects"][0]["state"], "aborted");
    assert!(!workspace.join(".grazing/sync.json").exists());
    assert_eq!(
        fs::read_to_string(worktree_a.join("base.txt")).unwrap(),
        "feature change\n"
    );
}

#[test]
fn sync_dry_run_and_autostash() {
    let fixture = Fixture::new();
    let (workspace, repo_a) = create_workspace(&fixture, "autostash");
    commit_file(&repo_a, "main-a.txt", "main a\n", "main a");

    let output = sync(&fixture, "parent/autostash", &["--dry-run", "--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["dry_run"], true);
    assert_eq!(json["projects"][0]["state"], "would-rebase");
    assert!(!workspace.join("A/main-a.txt").exists());

    let output = sync(&fixture, "parent/autostash", &["--json"]);
    assert_success(&output);
    assert!(workspace.join("A/main-a.txt").is_file());

    commit_file(&repo_a, "main-b.txt", "main b\n", "main b");
    let worktree_a = workspace.join("A");
    fs::write(worktree_a.join("base.txt"), "local change\n").unwrap();
    let output = sync(&fixture, "parent/autostash", &["--json"]);
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["state"], "blocked");
    assert_eq!(
        json["projects"][0]["message"],
        "1 uncommitted change; rerun with --autostash"
    );

    let output = sync(&fixture, "parent/autostash", &["--autostash", "--json"]);
    assert_success(&output);
    assert_eq!(
        fs::read_to_string(worktree_a.join("base.txt")).unwrap(),
        "local change\n"
    );
    assert!(worktree_a.join("main-b.txt").is_file());
}

#[test]
fn sync_stops_after_the_first_conflict_when_asked() {
    let fixture = Fixture::new();
    let (workspace, _) = conflict_workspace(&fixture, "stop");
    let output = sync(&fixture, "parent/stop", &["--stop-on-conflict", "--json"]);
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"].as_array().unwrap().len(), 1);
    assert_eq!(json["projects"][0]["state"], "conflict");
    assert_eq!(json["summary"]["skipped"], 1);
    assert!(!workspace.join("B/main-b.txt").exists());

    let output = sync(&fixture, "parent/stop", &["--abort", "--json"]);
    assert_success(&output);
}

#[test]
fn sync_can_merge_instead_of_rebasing() {
    let fixture = Fixture::new();
    let (workspace, repo_a) = create_workspace(&fixture, "merge");
    let worktree_a = workspace.join("A");
    commit_file(&worktree_a, "feature.txt", "feature\n", "feature");
    commit_file(&repo_a, "main-a.txt", "main a\n", "main a");

    let output = sync(&fixture, "parent/merge", &["--merge", "--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["mode"], "merge");
    assert_eq!(json["projects"][0]["state"], "merged");
    let parents = git_text(&worktree_a, &["rev-list", "--parents", "-n", "1", "HEAD"]);
    assert_eq!(parents.split_whitespace().count(), 3);
    assert_is_file(&worktree_a.join("main-a.txt"));
}

#[test]
fn sync_allows_untracked_files() {
    let fixture = Fixture::new();
    let (workspace, repo_a) = create_workspace(&fixture, "untracked");
    commit_file(&repo_a, "main-a.txt", "main a\n", "main a");
    let worktree_a = workspace.join("A");
    fs::write(worktree_a.join("notes.txt"), "notes\n").unwrap();

    let output = sync(&fixture, "parent/untracked", &["--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["state"], "rebased");
    assert!(worktree_a.join("main-a.txt").is_file());
    assert_eq!(
        fs::read_to_string(worktree_a.join("notes.txt")).unwrap(),
        "notes\n"
    );
}

fn assert_is_file(path: &Path) {
    assert!(path.is_file(), "missing {}", path.display());
}
