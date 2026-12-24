mod common;

use common::*;
use serde_json::Value;
use std::fs;

#[test]
fn diff_stat_json_includes_stat_and_is_locale_independent() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "stat",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/stat").join("A");
    fs::write(worktree.join("base.txt"), "changed\n").unwrap();
    fs::write(worktree.join("new.txt"), "new file\n").unwrap();

    for args in [
        vec!["diff", "parent/stat", "--stat", "--json"],
        vec!["diff", "parent/stat", "--base", "--stat", "--json"],
    ] {
        let output = grazing(&fixture.home).args(&args).output().unwrap();
        assert_success(&output);
        let json: Value = serde_json::from_slice(&output.stdout).unwrap();
        let stat = json["projects"][0]["stat"]
            .as_str()
            .unwrap_or_else(|| panic!("stat missing for {args:?}: {json}"));
        assert!(stat.contains("base.txt"), "{stat}");
        assert!(stat.contains("new.txt"), "{stat}");
        assert!(stat.contains("files changed"), "{stat}");
    }

    let output = grazing(&fixture.home)
        .env("LC_ALL", "zh_CN.UTF-8")
        .env("LANG", "zh_CN.UTF-8")
        .args(["diff", "parent/stat", "--base", "--stat"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("2 files changed"), "{stdout}");
    assert_eq!(stdout.matches("files changed").count(), 1, "{stdout}");
    assert!(stdout.contains("2 insertions"), "{stdout}");
    assert!(stdout.contains("1 deletion"), "{stdout}");
    let _ = repo;
}

#[test]
fn diff_json_reports_top_level_errors_as_json() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let output = grazing(&fixture.home)
        .args(["diff", "parent/missing", "--json"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["error"]["code"], "diff_failed");
    assert!(
        json["error"]["message"]
            .as_str()
            .unwrap()
            .contains("parent/missing")
    );

    let output = grazing(&fixture.home)
        .args(["diff", "--json", "--unknown-flag"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["error"]["code"], "invalid_arguments");

    assert_success(&run_create(&fixture, "nobase", &["--project", "A"]));
    let path = fixture.registry();
    let mut registry: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    registry["workspaces"][0]["projects"][0]["base"] = Value::Null;
    fs::write(&path, serde_json::to_string_pretty(&registry).unwrap()).unwrap();
    let output = grazing(&fixture.home)
        .args(["diff", "parent/nobase", "--base", "--json"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["error"]["code"], "diff_failed");
    assert!(
        json["error"]["message"]
            .as_str()
            .unwrap()
            .contains("no recorded base branch")
    );
}

#[test]
fn untracked_counts_are_consistent_across_status_diff_and_api() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "counts",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/counts").join("A");
    fs::create_dir_all(worktree.join("sub")).unwrap();
    fs::write(worktree.join("u1.txt"), "one\n").unwrap();
    fs::write(worktree.join("u2.txt"), "two\n").unwrap();
    fs::write(worktree.join("sub/u3.txt"), "three\n").unwrap();
    fs::write(worktree.join("staged.txt"), "staged\n").unwrap();
    git(&worktree, &["add", "staged.txt"]);

    let output = grazing(&fixture.home)
        .args(["status", "parent/counts", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["projects"][0]["untracked"], 3);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/counts", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let diff: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &diff["projects"][0];
    assert_eq!(project["untracked"], 3);
    assert_eq!(project["staged"], 1);
    let paths = project["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(paths, vec!["sub/u3.txt", "u1.txt", "u2.txt"]);

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/counts", "--mode", "working"])
        .output()
        .unwrap();
    assert_success(&output);
    let api: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(api["untracked"], 3);
    assert_eq!(api["staged"], 1);
    assert!(api["bases"].is_array());
}
