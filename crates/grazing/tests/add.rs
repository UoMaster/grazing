mod common;
use common::*;
use serde_json::Value;
use std::fs;
use std::process::Command;

#[test]
fn add_creates_a_worktree_in_an_existing_workspace() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");
    let c = fixture.repo("C");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&b, "feature", "feature.txt");
    fixture.branch(&c, "release", "release.txt");

    let output = run_create(
        &fixture,
        "uo-work-tree",
        &[
            "--project",
            "A",
            "--project",
            "C",
            "--base",
            "A=dev",
            "--base",
            "C=release",
        ],
    );
    assert_success(&output);

    let output = run_add(
        &fixture,
        Some("parent/uo-work-tree"),
        &["--project", "B", "--base", "feature", "--json"],
        None,
    );
    assert_success(&output);

    let workspace = fixture.home.join(".grazing/workspace/parent/uo-work-tree");
    assert!(workspace.join("A/dev.txt").is_file());
    assert!(workspace.join("C/release.txt").is_file());
    assert!(workspace.join("B/base.txt").is_file());
    assert!(workspace.join("B/feature.txt").is_file());
    assert!(!b.join("feature.txt").exists());
    assert_eq!(
        git_text(&workspace.join("B"), &["symbolic-ref", "--short", "HEAD"]),
        "uo-work-tree"
    );
    assert!(git_text(&b, &["branch", "--list", "uo-work-tree"]).contains("uo-work-tree"));

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        json["workspace"].as_str().unwrap(),
        workspace.to_string_lossy()
    );
    assert_eq!(json["branch"], "uo-work-tree");
    assert_eq!(json["projects"][0]["name"], "B");
    assert_eq!(json["projects"][0]["base"], "feature");
    assert_eq!(json["projects"][0]["branch"], "uo-work-tree");
}

#[test]
fn add_supports_several_projects_and_per_project_bases() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let b = fixture.repo("B");
    let c = fixture.repo("C");
    fixture.branch(&b, "feature/b", "feature-b.txt");
    fixture.branch(&c, "feature/c", "feature-c.txt");

    let output = run_create(&fixture, "multi", &["--project", "A", "--base", "main"]);
    assert_success(&output);

    let output = run_add(
        &fixture,
        Some("multi"),
        &[
            "--project",
            "B",
            "--project",
            "C",
            "--base",
            "B=feature/b",
            "--base",
            "C=feature/c",
        ],
        None,
    );
    assert_success(&output);

    let workspace = fixture.home.join(".grazing/workspace/parent/multi");
    assert!(workspace.join("A/base.txt").is_file());
    assert!(workspace.join("B/feature-b.txt").is_file());
    assert!(workspace.join("C/feature-c.txt").is_file());
    assert_eq!(
        git_text(&workspace.join("B"), &["symbolic-ref", "--short", "HEAD"]),
        "multi"
    );
    assert_eq!(
        git_text(&workspace.join("C"), &["symbolic-ref", "--short", "HEAD"]),
        "multi"
    );
    assert!(!b.join("feature-b.txt").exists());
    assert!(!c.join("feature-c.txt").exists());
}

#[test]
fn add_rejects_existing_unknown_and_empty_projects() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    let empty = fixture.parent.join("D");
    fs::create_dir_all(&empty).unwrap();
    let output = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(&empty)
        .env("GIT_CONFIG_GLOBAL", git_config_path())
        .env("GIT_CONFIG_SYSTEM", git_config_path())
        .output()
        .unwrap();
    assert!(output.status.success());

    let output = run_create(&fixture, "existing", &["--project", "A"]);
    assert_success(&output);

    let output = run_add(&fixture, Some("existing"), &["--project", "A"], None);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("already in the workspace"));

    let output = run_add(&fixture, Some("existing"), &["--project", "Z"], None);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("not a Git project"));

    let output = run_add(&fixture, Some("existing"), &["--project", "D"], None);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("has no commits"));

    let output = run_add(&fixture, None, &["--project", "B"], None);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Workspace required"));
}

#[cfg(unix)]
#[test]
fn add_rolls_back_when_worktree_creation_fails() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");

    let output = run_create(&fixture, "rollback-add", &["--project", "A"]);
    assert_success(&output);

    let hook = b.join(".git/hooks/post-checkout");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();

    let output = run_add(
        &fixture,
        Some("rollback-add"),
        &["--project", "B", "--base", "main"],
        None,
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot create worktree"));

    let workspace = fixture.home.join(".grazing/workspace/parent/rollback-add");
    assert!(workspace.join("A/base.txt").is_file());
    assert!(!workspace.join("B").exists());
    assert!(!git_text(&b, &["branch", "--list", "rollback-add"]).contains("rollback-add"));
    assert!(!git_text(&b, &["worktree", "list"]).contains("rollback-add"));
    assert!(a.join("base.txt").is_file());
}

#[test]
fn add_infers_the_workspace_from_the_current_directory() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    fixture.repo("B");

    let output = run_create(&fixture, "inferred", &["--project", "A"]);
    assert_success(&output);

    let workspace = fixture.home.join(".grazing/workspace/parent/inferred");
    let output = run_add(
        &fixture,
        None,
        &["--project", "B", "--base", "main"],
        Some(&workspace.join("A")),
    );
    assert_success(&output);
    assert!(workspace.join("B/base.txt").is_file());
    assert_eq!(
        git_text(&workspace.join("B"), &["symbolic-ref", "--short", "HEAD"]),
        "inferred"
    );
    assert!(a.join("base.txt").is_file());
}

#[test]
fn add_updates_workspace_registry() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&b, "feature", "feature.txt");

    assert_success(&run_create(
        &fixture,
        "meta-add",
        &["--project", "A", "--base", "dev"],
    ));
    let before = read_registry(&fixture).clone();
    let before_record = registry_record(&before, "meta-add").clone();

    let output = run_add(
        &fixture,
        Some("meta-add"),
        &["--project", "B", "--base", "feature", "--json"],
        None,
    );
    assert_success(&output);

    let after = read_registry(&fixture);
    let record = registry_record(&after, "meta-add");
    assert_eq!(record["id"], before_record["id"]);
    let projects = record["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 2);
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[0]["base"], "dev");
    assert_eq!(projects[1]["name"], "B");
    assert_eq!(projects[1]["base"], "feature");

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["id"], record["id"]);
}
