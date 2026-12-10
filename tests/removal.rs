mod common;

use common::*;
use serde_json::Value;
use std::fs;

#[test]
fn ws_rm_removes_workspace_worktrees_and_branches() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "gone",
        &["--project", "A", "--project", "B", "--base", "main"],
    ));
    let workspace = fixture.home.join(".grazing/workspace/parent/gone");

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/gone", "--yes", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspace"], "parent/gone");
    assert_eq!(json["workspace_deleted"], true);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 2);
    assert!(
        projects
            .iter()
            .all(|project| project["branch_deleted"] == "gone")
    );
    assert!(!workspace.exists());
    assert!(!fixture.home.join(".grazing/workspace/parent").exists());
    assert!(!git_text(&a, &["branch", "--list", "gone"]).contains("gone"));
    assert!(!git_text(&b, &["branch", "--list", "gone"]).contains("gone"));
    assert!(!git_text(&a, &["worktree", "list"]).contains("gone"));
    assert!(!git_text(&b, &["worktree", "list"]).contains("gone"));
    assert_eq!(
        read_registry(&fixture)["workspaces"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn ws_rm_dry_run_and_keep_branches() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    assert_success(&run_create(&fixture, "keep", &["--project", "A"]));
    let workspace = fixture.home.join(".grazing/workspace/parent/keep");

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/keep", "--dry-run"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("dry run: nothing was changed"), "{stdout}");
    assert!(workspace.is_dir());
    assert!(git_text(&a, &["branch", "--list", "keep"]).contains("keep"));

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/keep", "--yes", "--keep-branches"])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(!workspace.exists());
    assert!(git_text(&a, &["branch", "--list", "keep"]).contains("keep"));
    assert!(!git_text(&a, &["worktree", "list"]).contains("keep"));
}

#[test]
fn ws_rm_requires_yes_and_force_for_dirty_worktrees() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    assert_success(&run_create(&fixture, "guarded", &["--project", "A"]));
    let workspace = fixture.home.join(".grazing/workspace/parent/guarded");

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/guarded"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--yes"));
    assert!(workspace.is_dir());

    fs::write(workspace.join("A/untracked.txt"), "x").unwrap();
    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/guarded", "--yes"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("uncommitted change"));
    assert!(workspace.is_dir());
    assert!(git_text(&a, &["branch", "--list", "guarded"]).contains("guarded"));

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/guarded", "--yes", "--force"])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(!workspace.exists());
    assert!(!git_text(&a, &["branch", "--list", "guarded"]).contains("guarded"));
}

#[test]
fn remove_project_updates_workspace_and_refuses_last_project() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "partial",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.home.join(".grazing/workspace/parent/partial");

    let output = grazing(&fixture.home)
        .args([
            "remove",
            "--workspace",
            "parent/partial",
            "--project",
            "B",
            "--yes",
            "--json",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspace"], "parent/partial");
    assert_eq!(json["workspace_deleted"], false);
    assert_eq!(json["projects"][0]["name"], "B");
    assert_eq!(json["projects"][0]["branch_deleted"], "partial");
    assert_eq!(json["projects"][0]["removed"], true);
    assert!(workspace.join("A").is_dir());
    assert!(!workspace.join("B").exists());
    assert!(git_text(&a, &["branch", "--list", "partial"]).contains("partial"));
    assert!(!git_text(&b, &["branch", "--list", "partial"]).contains("partial"));
    let registry = read_registry(&fixture);
    let record = registry_record(&registry, "partial");
    let projects = record["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0]["name"], "A");

    let output = grazing(&fixture.home)
        .args([
            "remove",
            "--workspace",
            "parent/partial",
            "--project",
            "A",
            "--yes",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("cannot remove the last project"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(workspace.join("A").is_dir());
}

#[test]
fn remove_project_infers_targets_from_cwd_and_keeps_branches() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "cwd",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.home.join(".grazing/workspace/parent/cwd");

    let output = grazing(&fixture.home)
        .args(["remove", "--yes", "--keep-branches"])
        .current_dir(workspace.join("B"))
        .output()
        .unwrap();
    assert_success(&output);
    assert!(workspace.join("A").is_dir());
    assert!(!workspace.join("B").exists());
    assert!(git_text(&a, &["branch", "--list", "cwd"]).contains("cwd"));
    assert!(git_text(&b, &["branch", "--list", "cwd"]).contains("cwd"));
    let registry = read_registry(&fixture);
    let record = registry_record(&registry, "cwd");
    assert_eq!(record["projects"].as_array().unwrap().len(), 1);
    assert_eq!(record["projects"][0]["name"], "A");
}

#[test]
fn ws_rm_cleans_a_missing_workspace_and_its_branches() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    assert_success(&run_create(&fixture, "vanished", &["--project", "A"]));
    let workspace = fixture.home.join(".grazing/workspace/parent/vanished");
    fs::remove_dir_all(&workspace).unwrap();

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/vanished", "--yes"])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(!git_text(&a, &["branch", "--list", "vanished"]).contains("vanished"));
    assert_eq!(
        read_registry(&fixture)["workspaces"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
}
