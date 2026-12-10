mod common;
use common::*;
use serde_json::Value;
use std::fs;
use std::process::Command;

#[test]
fn create_builds_workspace_with_per_project_bases() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let c = fixture.repo("C");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&c, "release", "release.txt");
    fs::write(fixture.parent.join("AGENTS.md"), "root instructions\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["create", "uo-work-tree", "--dir"])
        .arg(&fixture.parent)
        .args([
            "--project",
            "A",
            "--project",
            "C",
            "--base",
            "A=dev",
            "--base",
            "C=release",
            "--json",
        ])
        .output()
        .unwrap();
    assert_success(&output);

    let workspace = fixture.home.join(".grazing/workspace/parent/uo-work-tree");
    assert!(workspace.is_dir());
    assert_eq!(
        fs::read_to_string(workspace.join("AGENTS.md")).unwrap(),
        "root instructions\n"
    );
    assert!(workspace.join("A/base.txt").is_file());
    assert!(workspace.join("A/dev.txt").is_file());
    assert!(workspace.join("C/base.txt").is_file());
    assert!(workspace.join("C/release.txt").is_file());
    assert!(!a.join("dev.txt").exists());
    assert!(!c.join("release.txt").exists());

    let worktree_a = workspace.join("A");
    let worktree_c = workspace.join("C");
    assert_eq!(
        git_text(&worktree_a, &["symbolic-ref", "--short", "HEAD"]),
        "uo-work-tree"
    );
    assert_eq!(
        git_text(&worktree_c, &["symbolic-ref", "--short", "HEAD"]),
        "uo-work-tree"
    );
    assert!(git_text(&a, &["branch", "--list", "uo-work-tree"]).contains("uo-work-tree"));
    assert!(git_text(&c, &["branch", "--list", "uo-work-tree"]).contains("uo-work-tree"));

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        json["workspace"].as_str().unwrap(),
        workspace.to_string_lossy()
    );
    assert_eq!(json["projects"][0]["name"], "A");
    assert_eq!(json["projects"][0]["base"], "dev");
    assert_eq!(json["projects"][0]["branch"], "uo-work-tree");
    assert_eq!(json["projects"][1]["name"], "C");
    assert_eq!(json["projects"][1]["base"], "release");
}

#[test]
fn create_defaults_to_each_current_branch() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let c = fixture.repo("C");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&c, "release", "release.txt");

    let output = grazing(&fixture.home)
        .args(["create", "default-base", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A", "--project", "C"])
        .output()
        .unwrap();
    assert_success(&output);

    let workspace = fixture.home.join(".grazing/workspace/parent/default-base");
    assert_eq!(
        git_text(&workspace.join("A"), &["rev-parse", "HEAD"]),
        git_text(&a, &["rev-parse", "main"])
    );
    assert_eq!(
        git_text(&workspace.join("C"), &["rev-parse", "HEAD"]),
        git_text(&c, &["rev-parse", "main"])
    );
    assert!(!workspace.join("A/dev.txt").exists());
    assert!(!workspace.join("C/release.txt").exists());
}

#[test]
fn create_rejects_existing_branch_without_partial_changes() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let c = fixture.repo("C");
    git(&a, &["branch", "taken"]);

    let output = grazing(&fixture.home)
        .args(["create", "taken", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A", "--project", "C"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("branch taken already exists in A"),
        "{stderr}"
    );
    assert!(
        !fixture
            .home
            .join(".grazing/workspace/parent/taken")
            .exists()
    );
    assert!(!git_text(&c, &["branch", "--list", "taken"]).contains("taken"));
}

#[cfg(unix)]
#[test]
fn create_rolls_back_when_a_worktree_fails() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let c = fixture.repo("C");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&c, "release", "release.txt");
    let hook = c.join(".git/hooks/post-checkout");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();

    let output = grazing(&fixture.home)
        .args(["create", "rolled-back", "--dir"])
        .arg(&fixture.parent)
        .args([
            "--project",
            "A",
            "--project",
            "C",
            "--base",
            "A=dev",
            "--base",
            "C=release",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cannot create worktree"), "{stderr}");
    assert!(
        !fixture
            .home
            .join(".grazing/workspace/parent/rolled-back")
            .exists()
    );
    assert!(!git_text(&a, &["branch", "--list", "rolled-back"]).contains("rolled-back"));
    assert!(!git_text(&c, &["branch", "--list", "rolled-back"]).contains("rolled-back"));
    assert!(!git_text(&a, &["worktree", "list"]).contains("rolled-back"));
}

#[test]
fn create_requires_name_and_projects_without_a_terminal() {
    let fixture = Fixture::new();
    fixture.repo("A");

    let output = grazing(&fixture.home)
        .args(["create", "--dir"])
        .arg(&fixture.parent)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no projects selected"));

    let output = grazing(&fixture.home)
        .args(["create", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Workspace name required"));
    let registry = read_registry(&fixture);
    assert_eq!(registry["workspaces"].as_array().unwrap().len(), 0);
}

#[test]
fn create_finds_agents_file_case_insensitively() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fs::write(fixture.parent.join("agents.md"), "lowercase instructions\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["create", "lower", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A", "--skip-agents"])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(
        !fixture
            .home
            .join(".grazing/workspace/parent/lower/AGENTS.md")
            .exists()
    );

    let output = grazing(&fixture.home)
        .args(["create", "lower-copy", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A"])
        .output()
        .unwrap();
    assert_success(&output);
    assert_eq!(
        fs::read_to_string(
            fixture
                .home
                .join(".grazing/workspace/parent/lower-copy/AGENTS.md")
        )
        .unwrap(),
        "lowercase instructions\n"
    );
}

#[test]
fn create_rejects_empty_repositories_and_invalid_names() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let empty = fixture.parent.join("D");
    fs::create_dir_all(&empty).unwrap();
    let output = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(&empty)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(output.status.success());

    let output = grazing(&fixture.home)
        .args(["create", "empty-repo", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "D"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("has no commits"));

    let output = grazing(&fixture.home)
        .args(["create", "../escape", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("path separators"));
    assert!(
        !fixture
            .home
            .join(".grazing/workspace/parent/escape")
            .exists()
    );
}

#[test]
fn create_rejects_an_existing_workspace() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let workspace = fixture.home.join(".grazing/workspace/parent/twice");
    fs::create_dir_all(&workspace).unwrap();

    let output = grazing(&fixture.home)
        .args(["create", "twice", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("already exists"), "{stderr}");
    assert!(!git_text(&fixture.parent.join("A"), &["branch", "--list", "twice"]).contains("twice"));
}

#[test]
fn create_groups_workspaces_by_projects_directory() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    let other = fixture.temp().join("other");
    make_repo(&other, "A");
    make_repo(&other, "B");

    assert_success(&run_create(&fixture, "alpha", &["--project", "A"]));
    assert_success(&run_create_in(
        &fixture,
        &other,
        "alpha",
        &["--project", "A"],
    ));

    assert!(
        fixture
            .home
            .join(".grazing/workspace/parent/alpha/A")
            .is_dir()
    );
    assert!(
        fixture
            .home
            .join(".grazing/workspace/other/alpha/A")
            .is_dir()
    );
    assert!(!fixture.home.join(".grazing/workspace/alpha").exists());

    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let workspaces = json["workspaces"].as_array().unwrap();
    assert_eq!(workspaces.len(), 2);
    assert_eq!(workspaces[0]["parent"], "other");
    assert_eq!(workspaces[0]["name"], "alpha");
    assert_eq!(workspaces[1]["parent"], "parent");
    assert_eq!(workspaces[1]["name"], "alpha");
    assert_ne!(workspaces[0]["id"], workspaces[1]["id"]);
    assert_eq!(workspaces[0]["projects"][0], "A");
    assert_eq!(workspaces[1]["projects"][0], "A");

    let output = run_add(&fixture, Some("alpha"), &["--project", "B"], None);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("ambiguous"));

    let output = run_add(&fixture, Some("other/alpha"), &["--project", "B"], None);
    assert_success(&output);
    assert!(
        fixture
            .home
            .join(".grazing/workspace/other/alpha/B")
            .is_dir()
    );
    assert!(
        !fixture
            .home
            .join(".grazing/workspace/parent/alpha/B")
            .exists()
    );
}

#[test]
fn create_writes_workspace_registry() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let c = fixture.repo("C");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&c, "release", "release.txt");

    let output = run_create(
        &fixture,
        "meta",
        &[
            "--project",
            "A",
            "--project",
            "C",
            "--base",
            "A=dev",
            "--base",
            "C=release",
            "--json",
        ],
    );
    assert_success(&output);

    let workspace = fixture.home.join(".grazing/workspace/parent/meta");
    assert!(!workspace.join(".grazing.json").exists());
    let registry = read_registry(&fixture);
    assert_eq!(registry["version"], 1);
    let record = registry_record(&registry, "meta");
    assert_eq!(record["name"], "meta");
    assert_eq!(record["group"], "parent");
    assert_eq!(record["branch"], "meta");
    assert_eq!(record["id"].as_str().unwrap().len(), 12);
    assert_eq!(
        record["source"].as_str().unwrap(),
        fs::canonicalize(&fixture.parent)
            .unwrap()
            .to_string_lossy()
            .as_ref()
    );
    assert_eq!(
        record["path"].as_str().unwrap(),
        workspace.to_string_lossy().as_ref()
    );

    let projects = record["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 2);
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[0]["base"], "dev");
    assert_eq!(
        projects[0]["path"].as_str().unwrap(),
        fs::canonicalize(&a).unwrap().to_string_lossy().as_ref()
    );
    assert_eq!(
        projects[0]["worktree"].as_str().unwrap(),
        workspace.join("A").to_string_lossy().as_ref()
    );
    assert_eq!(projects[1]["name"], "C");
    assert_eq!(projects[1]["base"], "release");

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["id"], record["id"]);
}

#[test]
fn create_records_an_intent_without_ai() {
    let fixture = Fixture::new();
    fixture.repo("A");

    let output = grazing(&fixture.home)
        .args(["create", "intent-demo", "--dir"])
        .arg(&fixture.parent)
        .args([
            "--project",
            "A",
            "--base",
            "A=main",
            "--intent",
            "add passkey login",
            "--yes",
            "--json",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["intent"], "add passkey login");

    let shown = grazing(&fixture.home)
        .args(["ws", "show", "parent/intent-demo", "--json"])
        .output()
        .unwrap();
    assert_success(&shown);
    let json: Value = serde_json::from_slice(&shown.stdout).unwrap();
    assert_eq!(json["intent"], "add passkey login");
}
