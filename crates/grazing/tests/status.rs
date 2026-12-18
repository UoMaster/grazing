mod common;

use common::*;
use serde_json::Value;
use std::fs;

#[test]
fn status_reports_branch_base_and_changes() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "status",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.workspace("parent/status");
    commit_file(
        &workspace.join("A"),
        "feature.txt",
        "feature\n",
        "add feature",
    );
    fs::write(workspace.join("B/dirty.txt"), "dirty\n").unwrap();

    let output = grazing(&fixture.home)
        .current_dir(&workspace)
        .args(["status", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspace"], "parent/status");
    assert_eq!(json["branch"], "status");
    assert_eq!(json["summary"]["projects"], 2);
    assert_eq!(json["summary"]["dirty"], 1);
    assert_eq!(json["summary"]["conflicts"], 0);
    assert_eq!(json["summary"]["ahead"], 1);
    assert_eq!(json["summary"]["behind"], 0);
    assert_eq!(json["summary"]["unpushed"], 0);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[0]["branch"], "status");
    assert_eq!(projects[0]["base"], "main");
    assert_eq!(projects[0]["present"], true);
    assert_eq!(projects[0]["dirty"], 0);
    assert_eq!(projects[0]["ahead"], 1);
    assert_eq!(projects[0]["behind"], 0);
    assert_eq!(projects[0]["last_commit"]["subject"], "add feature");
    assert_eq!(projects[1]["name"], "B");
    assert_eq!(projects[1]["dirty"], 1);
    assert_eq!(projects[1]["untracked"], 1);
    assert_eq!(projects[1]["ahead"], 0);
}

#[test]
fn status_reports_missing_worktrees() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "missing",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.workspace("parent/missing");
    fs::remove_dir_all(workspace.join("B")).unwrap();

    let output = grazing(&fixture.home)
        .args(["status", "parent/missing", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["missing"], 1);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[1]["name"], "B");
    assert_eq!(projects[1]["present"], false);
    assert_eq!(projects[1]["branch"], Value::Null);
    assert_eq!(projects[1]["error"], Value::Null);

    let output = grazing(&fixture.home)
        .args(["status", "parent/missing"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("PROJECT"), "{stdout}");
    assert!(stdout.contains("missing"), "{stdout}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("worktree"), "{stderr}");
}

#[test]
fn status_reports_a_clean_workspace() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "clean", &["--project", "A"]));
    let output = grazing(&fixture.home)
        .args(["status", "parent/clean"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("1 project"), "{stdout}");
    assert!(stdout.contains("0 dirty"), "{stdout}");
    assert!(stdout.contains("clean"), "{stdout}");
}

#[test]
fn status_fetches_the_recorded_remote() {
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
    git(&repo, &["push", "-q", "origin", "HEAD:main"]);
    let output = std::process::Command::new("git")
        .args(["--git-dir"])
        .arg(&remote)
        .args(["symbolic-ref", "HEAD", "refs/heads/main"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_success(&run_create(
        &fixture,
        "behind",
        &["--project", "A", "--base", "origin/main"],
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

    let output = grazing(&fixture.home)
        .args(["status", "parent/behind", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["behind"], 0);

    let output = grazing(&fixture.home)
        .args(["status", "parent/behind", "--fetch", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["behind"], 1);
    assert_eq!(json["projects"][0]["base"], "origin/main");
}

#[test]
fn status_breaks_down_staged_unstaged_untracked_and_notes_local_refs() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "breakdown", &["--project", "A"]));
    let workspace = fixture.workspace("parent/breakdown");
    let worktree = workspace.join("A");
    fs::write(worktree.join("staged.txt"), "staged\n").unwrap();
    git(&worktree, &["add", "staged.txt"]);
    fs::write(worktree.join("base.txt"), "changed\n").unwrap();
    fs::write(worktree.join("untracked.txt"), "new\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["status", "parent/breakdown", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert_eq!(project["dirty"], 3);
    assert_eq!(project["staged"], 1);
    assert_eq!(project["unstaged"], 1);
    assert_eq!(project["untracked"], 1);

    let output = grazing(&fixture.home)
        .args(["status", "parent/breakdown"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("STAGED"), "{stdout}");
    assert!(stdout.contains("UNSTAGED"), "{stdout}");
    assert!(stdout.contains("UNTRACKED"), "{stdout}");
    assert!(stdout.contains("local base ref"), "{stdout}");
    assert!(stdout.contains("--fetch"), "{stdout}");
    let row = stdout
        .lines()
        .find(|line| line.starts_with("A "))
        .expect("project row missing");
    assert!(row.contains(" 3 "), "{row}");
}
