mod common;

use common::*;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn add_remote(fixture: &Fixture, repo: &Path) -> PathBuf {
    let remote = fixture.temp().join("origin.git");
    let output = Command::new("git")
        .args(["init", "--bare", "-q"])
        .arg(&remote)
        .output()
        .unwrap();
    assert!(output.status.success());
    let url = remote.to_string_lossy().to_string();
    git(repo, &["remote", "add", "origin", &url]);
    git(repo, &["push", "-q", "-u", "origin", "main"]);
    let output = Command::new("git")
        .args(["--git-dir"])
        .arg(&remote)
        .args(["symbolic-ref", "HEAD", "refs/heads/main"])
        .output()
        .unwrap();
    assert!(output.status.success());
    remote
}

fn clone_remote(remote: &Path, dest: &Path) {
    let output = Command::new("git")
        .args(["clone", "-q", "-b", "main"])
        .arg(remote)
        .arg(dest)
        .env("GIT_CONFIG_GLOBAL", git_config_path())
        .env("GIT_CONFIG_SYSTEM", git_config_path())
        .env("GIT_AUTHOR_NAME", "Test Author")
        .env("GIT_AUTHOR_EMAIL", "author@example.com")
        .env("GIT_COMMITTER_NAME", "Test Author")
        .env("GIT_COMMITTER_EMAIL", "author@example.com")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn clear_resolution_fields(fixture: &Fixture) {
    let path = fixture.registry();
    let mut registry: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    for workspace in registry["workspaces"].as_array_mut().unwrap() {
        for project in workspace["projects"].as_array_mut().unwrap() {
            project["base_oid"] = Value::Null;
            project["base_upstream"] = Value::Null;
        }
    }
    fs::write(&path, serde_json::to_string_pretty(&registry).unwrap()).unwrap();
}

fn diff_base(fixture: &Fixture, target: &str) -> Value {
    let output = grazing(&fixture.home)
        .args(["diff", target, "--base", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    serde_json::from_slice(&output.stdout).unwrap()
}

fn file_paths(json: &Value) -> Vec<String> {
    json["projects"][0]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn diff_base_follows_upstream_when_local_base_stays_behind() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    let remote = add_remote(&fixture, &repo);
    let local_base = git_text(&repo, &["rev-parse", "main"]);
    assert_success(&run_create(
        &fixture,
        "upstream",
        &["--project", "A", "--base", "main"],
    ));
    let record = &read_registry(&fixture)["workspaces"][0]["projects"][0];
    assert_eq!(record["base_oid"], local_base);
    assert_eq!(record["base_upstream"], "origin/main");

    let worktree = fixture.workspace("parent/upstream").join("A");
    commit_file(&worktree, "feature.txt", "feature\n", "feature work");
    let other = fixture.temp().join("other");
    clone_remote(&remote, &other);
    for index in 1..=3 {
        commit_file(
            &other,
            &format!("up{index}.txt"),
            &format!("upstream {index}\n"),
            &format!("upstream {index}"),
        );
    }
    git(&other, &["push", "-q", "origin", "main"]);
    git(&worktree, &["fetch", "-q", "origin"]);
    git(&worktree, &["rebase", "-q", "origin/main"]);
    let upstream = git_text(&worktree, &["rev-parse", "origin/main"]);
    assert_ne!(upstream, local_base);

    let json = diff_base(&fixture, "parent/upstream");
    assert_eq!(file_paths(&json), vec!["feature.txt"]);
    let resolved = &json["projects"][0]["resolved_base"];
    assert_eq!(resolved["recorded"], "main");
    assert_eq!(resolved["ref_name"], "origin/main");
    assert_eq!(resolved["merge_base"], upstream);
    assert!(resolved["fallback"].is_null());
    assert!(
        resolved["warning"]
            .as_str()
            .unwrap()
            .contains("origin/main")
    );
    let patch = json["projects"][0]["patch"].as_str().unwrap();
    assert!(patch.contains("+feature"), "{patch}");
    assert!(!patch.contains("up1.txt"), "{patch}");

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/upstream", "--mode", "base"])
        .output()
        .unwrap();
    assert_success(&output);
    let payload: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["files"].as_array().unwrap().len(), 1);
    assert_eq!(payload["files"][0]["path"], "feature.txt");
    assert_eq!(payload["bases"][0]["resolved"]["ref_name"], "origin/main");
    assert_eq!(payload["bases"][0]["resolved"]["merge_base"], upstream);

    let output = grazing(&fixture.home)
        .args(["status", "parent/upstream", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &status["projects"][0];
    assert_eq!(project["ahead"], 1);
    assert_eq!(project["behind"], 0);
    assert_eq!(project["resolved_base"]["ref_name"], "origin/main");

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/upstream", "--dry-run", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let removal: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(removal["projects"][0]["unmerged"], 1);
    assert_eq!(removal["projects"][0]["unpushed"], 1);

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/upstream",
            "--changed",
            "--json",
            "--",
            "sh",
            "-c",
            "echo $GRAZING_PROJECT",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let exec: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(exec["projects"].as_array().unwrap().len(), 1);
    assert_eq!(exec["projects"][0]["project"], "A");

    assert_success(&run_create(
        &fixture,
        "synced",
        &["--project", "A", "--base", "main"],
    ));
    let synced = fixture.workspace("parent/synced").join("A");
    git(&synced, &["fetch", "-q", "origin"]);
    git(&synced, &["merge", "-q", "--ff-only", "origin/main"]);
    let output = grazing(&fixture.home)
        .args(["status", "parent/synced", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["projects"][0]["ahead"], 0);
    assert_eq!(status["projects"][0]["behind"], 0);
    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/synced",
            "--changed",
            "--json",
            "--",
            "sh",
            "-c",
            "echo $GRAZING_PROJECT",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let exec: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(exec["projects"].as_array().unwrap().is_empty());

    clear_resolution_fields(&fixture);
    let json = diff_base(&fixture, "parent/upstream");
    assert_eq!(file_paths(&json), vec!["feature.txt"]);
    let resolved = &json["projects"][0]["resolved_base"];
    assert_eq!(resolved["ref_name"], "origin/main");
    assert!(resolved["base_oid"].is_null());
    assert_eq!(resolved["merge_base"], upstream);
    let output = grazing(&fixture.home)
        .args(["status", "parent/upstream", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["projects"][0]["ahead"], 1);
    assert_eq!(status["projects"][0]["behind"], 0);
    assert_eq!(
        status["projects"][0]["resolved_base"]["ref_name"],
        "origin/main"
    );
    assert!(status["projects"][0]["resolved_base"]["base_oid"].is_null());
}

#[test]
fn diff_base_follows_upstream_when_feature_merges_origin_main() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    let remote = add_remote(&fixture, &repo);
    let local_base = git_text(&repo, &["rev-parse", "main"]);
    assert_success(&run_create(
        &fixture,
        "merged-sync",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/merged-sync").join("A");
    commit_file(&worktree, "feature.txt", "feature\n", "feature work");
    let other = fixture.temp().join("other");
    clone_remote(&remote, &other);
    commit_file(&other, "up1.txt", "upstream\n", "upstream one");
    commit_file(&other, "up2.txt", "upstream two\n", "upstream two");
    git(&other, &["push", "-q", "origin", "main"]);
    git(&worktree, &["fetch", "-q", "origin"]);
    git(&worktree, &["merge", "-q", "--no-edit", "origin/main"]);
    let upstream = git_text(&worktree, &["rev-parse", "origin/main"]);
    assert_ne!(upstream, local_base);

    let json = diff_base(&fixture, "parent/merged-sync");
    assert_eq!(file_paths(&json), vec!["feature.txt"]);
    let resolved = &json["projects"][0]["resolved_base"];
    assert_eq!(resolved["ref_name"], "origin/main");
    assert_eq!(resolved["merge_base"], upstream);
    let patch = json["projects"][0]["patch"].as_str().unwrap();
    assert!(!patch.contains("up1.txt"), "{patch}");
    assert!(!patch.contains("up2.txt"), "{patch}");
}

#[test]
fn diff_base_falls_back_to_stored_oid_after_rewrite_and_recreate() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    commit_file(&repo, "old1.txt", "old one\n", "old base one");
    commit_file(&repo, "old2.txt", "old two\n", "old base two");
    commit_file(&repo, "old3.txt", "old three\n", "old base three");
    let old_tip = git_text(&repo, &["rev-parse", "main"]);
    assert_success(&run_create(
        &fixture,
        "rewritten",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/rewritten").join("A");
    commit_file(&worktree, "feature.txt", "feature\n", "feature work");
    let first = git_text(&repo, &["rev-list", "--max-parents=0", "HEAD"]);
    git(&repo, &["reset", "-q", "--hard", &first]);
    commit_file(&repo, "new1.txt", "new one\n", "rewrite one");
    commit_file(&repo, "new2.txt", "new two\n", "rewrite two");

    let json = diff_base(&fixture, "parent/rewritten");
    assert_eq!(file_paths(&json), vec!["feature.txt"]);
    let resolved = &json["projects"][0]["resolved_base"];
    assert_eq!(resolved["fallback"], "base_oid");
    assert_eq!(resolved["merge_base"], old_tip);
    assert!(resolved["warning"].as_str().unwrap().contains("rewritten"));
    let patch = json["projects"][0]["patch"].as_str().unwrap();
    assert!(!patch.contains("old1.txt"), "{patch}");
    assert!(!patch.contains("new1.txt"), "{patch}");

    let output = grazing(&fixture.home)
        .args(["status", "parent/rewritten", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["projects"][0]["ahead"], 1);
    assert_eq!(status["projects"][0]["behind"], 0);
    assert_eq!(
        status["projects"][0]["resolved_base"]["fallback"],
        "base_oid"
    );

    git(&repo, &["checkout", "-q", "--detach"]);
    git(&repo, &["branch", "-D", "main"]);
    git(&repo, &["checkout", "-q", "-b", "main", &first]);
    commit_file(&repo, "recreated.txt", "recreated\n", "recreate main");
    let json = diff_base(&fixture, "parent/rewritten");
    assert_eq!(file_paths(&json), vec!["feature.txt"]);
    let resolved = &json["projects"][0]["resolved_base"];
    assert_eq!(resolved["fallback"], "base_oid");
    assert_eq!(resolved["merge_base"], old_tip);
    let patch = json["projects"][0]["patch"].as_str().unwrap();
    assert!(!patch.contains("recreated.txt"), "{patch}");
}

#[test]
fn diff_base_criss_cross_prefers_base_first_parent_candidate() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "criss",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/criss").join("A");
    commit_file(&worktree, "f1.txt", "feature\n", "feature one");
    commit_file(&repo, "m2.txt", "base moved\n", "base move");
    let m2 = git_text(&repo, &["rev-parse", "main"]);
    git(&repo, &["merge", "-q", "--no-edit", "criss"]);
    git(&worktree, &["merge", "-q", "--no-edit", &m2]);
    let bases = git_text(&worktree, &["merge-base", "--all", "main", "HEAD"]);
    assert_eq!(bases.lines().count(), 2, "{bases}");

    let json = diff_base(&fixture, "parent/criss");
    assert_eq!(file_paths(&json), vec!["f1.txt"]);
    let resolved = &json["projects"][0]["resolved_base"];
    assert_eq!(resolved["merge_base"], m2);
    assert_eq!(resolved["candidates"].as_array().unwrap().len(), 2);
    let patch = json["projects"][0]["patch"].as_str().unwrap();
    assert!(!patch.contains("m2.txt"), "{patch}");

    clear_resolution_fields(&fixture);
    let json = diff_base(&fixture, "parent/criss");
    assert_eq!(file_paths(&json), vec!["f1.txt"]);
    let resolved = &json["projects"][0]["resolved_base"];
    assert_eq!(resolved["merge_base"], m2);
    assert!(resolved["base_oid"].is_null());
}

#[test]
fn diff_base_reports_missing_base_branch_for_old_registry() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "missing-old",
        &["--project", "A", "--base", "main"],
    ));
    let registry_path = fixture.registry();
    let mut registry: Value =
        serde_json::from_str(&fs::read_to_string(&registry_path).unwrap()).unwrap();
    let project = &mut registry["workspaces"][0]["projects"][0];
    project["base_oid"] = Value::Null;
    project["base_upstream"] = Value::Null;
    fs::write(
        &registry_path,
        serde_json::to_string_pretty(&registry).unwrap(),
    )
    .unwrap();
    let worktree = fixture.workspace("parent/missing-old").join("A");
    fs::write(worktree.join("untracked.txt"), "untracked\n").unwrap();
    git(&repo, &["checkout", "--detach"]);
    git(&repo, &["branch", "-D", "main"]);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/missing-old", "--base", "--json"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    let error = project["error"].as_str().unwrap();
    assert!(error.contains("main"), "{error}");
    assert!(error.contains("not found"), "{error}");
    assert!(project["files"].as_array().unwrap().is_empty());
    assert!(project["patch"].is_null());

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/missing-old", "--mode", "base"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(json["files"].as_array().unwrap().is_empty());
    let errors = json["errors"].as_array().unwrap();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0][0], "A");
    let error = errors[0][1].as_str().unwrap();
    assert!(error.contains("main"), "{error}");
    assert!(error.contains("not found"), "{error}");

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/missing-old",
            "--mode",
            "base",
            "--project",
            "A",
            "--path",
            "untracked.txt",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("main"), "{stderr}");
    assert!(stderr.contains("not found"), "{stderr}");
}
