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
    let workspace = fixture.workspace("parent/gone");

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
    assert!(!fixture.workspace("parent").exists());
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
    let workspace = fixture.workspace("parent/keep");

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
    let workspace = fixture.workspace("parent/guarded");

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
    let workspace = fixture.workspace("parent/partial");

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
    let workspace = fixture.workspace("parent/cwd");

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
    let workspace = fixture.workspace("parent/vanished");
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

#[test]
fn ws_rm_cleans_a_missing_workspace_whose_branch_is_checked_out_elsewhere() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    assert_success(&run_create(&fixture, "gone", &["--project", "A"]));
    let workspace = fixture.workspace("parent/gone");
    fs::remove_dir_all(&workspace).unwrap();
    git(&a, &["worktree", "prune"]);
    let other = fixture.temp().join("other-worktree");
    let other_text = other.to_string_lossy().to_string();
    git(&a, &["worktree", "add", "-q", &other_text, "gone"]);

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/gone", "--yes"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--keep-branches"), "{stderr}");
    assert_eq!(
        read_registry(&fixture)["workspaces"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(git_text(&a, &["branch", "--list", "gone"]).contains("gone"));

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/gone", "--yes", "--keep-branches"])
        .output()
        .unwrap();
    assert_success(&output);
    assert_eq!(
        read_registry(&fixture)["workspaces"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert!(git_text(&a, &["branch", "--list", "gone"]).contains("gone"));
    assert!(other.is_dir());
}

fn add_remote(fixture: &Fixture, repo: &std::path::Path) -> std::path::PathBuf {
    let remote = fixture.temp().join("origin.git");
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
fn ws_rm_blocks_unpushed_and_unmerged_commits() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    add_remote(&fixture, &a);
    assert_success(&run_create(
        &fixture,
        "protected",
        &["--project", "A", "--base", "main"],
    ));
    let workspace = fixture.workspace("parent/protected");
    commit_file(
        &workspace.join("A"),
        "feature.txt",
        "feature\n",
        "add feature",
    );

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/protected", "--dry-run", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert_eq!(project["name"], "A");
    assert_eq!(project["unpushed"], 1);
    assert_eq!(project["unmerged"], 1);
    assert_eq!(project["branch_exists"], true);
    assert_eq!(project["branch_deleted"], "protected");
    let blockers = json["blockers"].as_array().unwrap();
    assert!(
        blockers
            .iter()
            .any(|value| value.as_str().unwrap().contains("unpushed commit"))
    );
    assert!(blockers.iter().any(|value| {
        value
            .as_str()
            .unwrap()
            .contains("not merged into base main")
    }));

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/protected", "--dry-run"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("UNPUSHED"), "{stdout}");
    assert!(stdout.contains("UNMERGED"), "{stdout}");
    assert!(stdout.contains("entire workspace directory"), "{stdout}");
    let expected_path = format!("protected{}A", std::path::MAIN_SEPARATOR);
    assert!(stdout.contains(&expected_path), "{stdout}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unpushed commit"), "{stderr}");
    assert!(stderr.contains("not merged into base main"), "{stderr}");

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/protected", "--yes"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unpushed commit"), "{stderr}");
    assert!(stderr.contains("--keep-branches"), "{stderr}");
    assert!(workspace.is_dir());
    assert!(git_text(&a, &["branch", "--list", "protected"]).contains("protected"));

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/protected", "--yes", "--force"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(workspace.is_dir());
    assert!(git_text(&a, &["branch", "--list", "protected"]).contains("protected"));

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/protected", "--yes", "--force-branch"])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(!workspace.exists());
    assert!(!git_text(&a, &["branch", "--list", "protected"]).contains("protected"));
}

#[test]
fn ws_rm_blocks_unmerged_commits_and_keeps_branches_on_request() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    assert_success(&run_create(&fixture, "unmerged", &["--project", "A"]));
    let workspace = fixture.workspace("parent/unmerged");
    commit_file(
        &workspace.join("A"),
        "feature.txt",
        "feature\n",
        "add feature",
    );

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/unmerged", "--yes"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("not merged into base main"), "{stderr}");
    assert!(workspace.is_dir());

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/unmerged", "--yes", "--keep-branches"])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(!workspace.exists());
    assert!(git_text(&a, &["branch", "--list", "unmerged"]).contains("unmerged"));
}

#[test]
fn ws_rm_dirty_force_does_not_bypass_branch_protection() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    assert_success(&run_create(&fixture, "both", &["--project", "A"]));
    let workspace = fixture.workspace("parent/both");
    commit_file(
        &workspace.join("A"),
        "feature.txt",
        "feature\n",
        "add feature",
    );
    fs::write(workspace.join("A/dirty.txt"), "dirty\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["ws", "rm", "parent/both", "--yes", "--force"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("uncommitted change"), "{stderr}");
    assert!(stderr.contains("not merged into base"), "{stderr}");
    assert!(workspace.is_dir());

    let output = grazing(&fixture.home)
        .args([
            "ws",
            "rm",
            "parent/both",
            "--yes",
            "--force",
            "--force-branch",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(!workspace.exists());
    assert!(!git_text(&a, &["branch", "--list", "both"]).contains("both"));
}

#[test]
fn remove_project_blocks_unmerged_commits() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "partial-protect",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.workspace("parent/partial-protect");
    commit_file(
        &workspace.join("B"),
        "feature.txt",
        "feature\n",
        "add feature",
    );

    let output = grazing(&fixture.home)
        .args([
            "remove",
            "--workspace",
            "parent/partial-protect",
            "--project",
            "B",
            "--yes",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("not merged into base main"), "{stderr}");
    assert!(workspace.join("B").is_dir());

    let output = grazing(&fixture.home)
        .args([
            "remove",
            "--workspace",
            "parent/partial-protect",
            "--project",
            "B",
            "--yes",
            "--keep-branches",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(workspace.join("A").is_dir());
    assert!(!workspace.join("B").exists());
    assert!(git_text(&b, &["branch", "--list", "partial-protect"]).contains("partial-protect"));
    assert!(git_text(&a, &["branch", "--list", "partial-protect"]).contains("partial-protect"));
}
