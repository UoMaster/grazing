mod common;

use common::*;
use serde_json::Value;
use std::fs;

fn api_patch(fixture: &Fixture, workspace: &str, mode: &str, path: &str) -> Value {
    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            workspace,
            "--mode",
            mode,
            "--project",
            "A",
            "--path",
            path,
        ])
        .output()
        .unwrap();
    assert_success(&output);
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn patch_preserves_whitespace_blank_context_and_escapes_non_utf8() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    fs::write(repo.join("ws.txt"), "a\n").unwrap();
    fs::write(repo.join("blank.txt"), "a\n\n").unwrap();
    fs::write(repo.join("gbk.txt"), [0xc4, 0xe3, 0xba, 0xc3, b'\n']).unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "patch base"]);
    assert_success(&run_create(
        &fixture,
        "patch",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/patch").join("A");
    fs::write(worktree.join("ws.txt"), "tail   \n").unwrap();
    fs::write(worktree.join("blank.txt"), "a\nb\n\n").unwrap();
    fs::write(
        worktree.join("gbk.txt"),
        [0xc4, 0xe3, 0xba, 0xc3, 0xa3, b'\n'],
    )
    .unwrap();

    let raw_windows = git(&worktree, &["diff", "--no-ext-diff", "--", "ws.txt"]);
    let raw_windows = String::from_utf8(raw_windows.stdout).unwrap();
    let patch = api_patch(&fixture, "parent/patch", "working", "ws.txt");
    assert_eq!(patch["text"].as_str().unwrap(), raw_windows);
    assert!(patch["text"].as_str().unwrap().contains("+tail   \n"));

    let raw_blank = git(&worktree, &["diff", "--no-ext-diff", "--", "blank.txt"]);
    let raw_blank = String::from_utf8(raw_blank.stdout).unwrap();
    let patch = api_patch(&fixture, "parent/patch", "working", "blank.txt");
    assert_eq!(patch["text"].as_str().unwrap(), raw_blank);
    assert!(patch["text"].as_str().unwrap().ends_with(" \n"));

    let apply_path = fixture.temp().join("ws.patch");
    fs::write(&apply_path, raw_windows).unwrap();
    git(
        &worktree,
        &["apply", "--check", "-R", apply_path.to_str().unwrap()],
    );

    let patch = api_patch(&fixture, "parent/patch", "working", "gbk.txt");
    let text = patch["text"].as_str().unwrap();
    assert_eq!(patch["escaped"], true);
    assert_eq!(patch["truncated"], false);
    assert!(!text.contains('\u{fffd}'), "{text}");
    assert!(text.contains("\\xc4"), "{text}");
    assert!(text.contains("\\xe3"), "{text}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/patch", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert_eq!(project["patch_escaped"], true);
    assert_eq!(project["patch_truncated"], false);
    assert!(
        project["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| warning.as_str().unwrap().contains("non-UTF-8"))
    );
    let cli_patch = project["patch"].as_str().unwrap();
    assert!(!cli_patch.contains('\u{fffd}'), "{cli_patch}");
    assert!(cli_patch.contains("\\xc4"), "{cli_patch}");
}

#[test]
fn combined_diff_conflict_is_deduplicated_and_parsed() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    fs::write(repo.join("conf.txt"), "one\ntwo\nthree\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "conflict base"]);
    assert_success(&run_create(
        &fixture,
        "conflict",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/conflict").join("A");
    commit_file(
        &worktree,
        "conf.txt",
        "one\nFEATURE\nthree\n",
        "feature edit",
    );
    commit_file(&repo, "conf.txt", "one\nMAIN\nthree\n", "main edit");
    let merged = std::process::Command::new("git")
        .arg("-C")
        .arg(&worktree)
        .args(["merge", "main"])
        .env("GIT_CONFIG_GLOBAL", git_config_path())
        .env("GIT_CONFIG_SYSTEM", git_config_path())
        .env("GIT_AUTHOR_NAME", "Test Author")
        .env("GIT_AUTHOR_EMAIL", "author@example.com")
        .env("GIT_COMMITTER_NAME", "Test Author")
        .env("GIT_COMMITTER_EMAIL", "author@example.com")
        .output()
        .unwrap();
    assert!(!merged.status.success());
    assert!(worktree.join("conf.txt").is_file());

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/conflict", "--mode", "working"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let files = json["files"].as_array().unwrap();
    assert_eq!(files.len(), 1, "{files:?}");
    assert_eq!(files[0]["path"], "conf.txt");
    assert_eq!(files[0]["status"], "unmerged");
    assert!(files[0]["additions"].as_u64().unwrap() > 0);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/conflict", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert_eq!(project["files"].as_array().unwrap().len(), 1);
    assert_eq!(project["files"][0]["status"], "unmerged");
    let cli_patch = project["patch"].as_str().unwrap();
    assert!(cli_patch.contains("diff --cc conf.txt"), "{cli_patch}");
    assert!(cli_patch.contains("@@@"), "{cli_patch}");
    assert!(cli_patch.contains("++<<<<<<<"), "{cli_patch}");

    let patch = api_patch(&fixture, "parent/conflict", "working", "conf.txt");
    let text = patch["text"].as_str().unwrap();
    assert!(text.contains("diff --cc conf.txt"), "{text}");
    assert!(text.contains("@@@ -1,3 -1,3"), "{text}");
    assert!(text.contains("++<<<<<<<"), "{text}");
    assert!(text.contains("+ MAIN"), "{text}");
    assert_eq!(patch["truncated"], false);
    assert_eq!(patch["escaped"], false);
}

#[test]
fn large_untracked_text_and_patch_truncation_are_structured() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    let old_data = "old value line with enough padding to make the diff large\n".repeat(25_000);
    let new_data = "new value line with enough padding to make the diff large\n".repeat(25_000);
    fs::write(repo.join("tracked.txt"), &old_data).unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "large base"]);
    assert_success(&run_create(
        &fixture,
        "patch",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/patch").join("A");
    fs::write(worktree.join("tracked.txt"), new_data).unwrap();
    fs::write(worktree.join("big-untracked.txt"), "line\n".repeat(400_000)).unwrap();

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/patch", "--mode", "working"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let files = json["files"].as_array().unwrap();
    let big = files
        .iter()
        .find(|file| file["path"] == "big-untracked.txt")
        .expect("large untracked missing");
    assert_eq!(big["binary"], false);
    assert_eq!(big["too_large"], true);
    assert_eq!(big["additions"], 400_000);
    let tracked = files
        .iter()
        .find(|file| file["path"] == "tracked.txt")
        .unwrap();
    assert_eq!(tracked["status"], "modified");

    let patch = api_patch(&fixture, "parent/patch", "working", "big-untracked.txt");
    let text = patch["text"].as_str().unwrap();
    assert_eq!(patch["truncated"], true);
    assert_eq!(patch["limit"], 2 * 1024 * 1024);
    assert_eq!(patch["bytes"], text.len());
    assert!(text.len() <= 2 * 1024 * 1024);
    assert!(
        text.starts_with("diff --git a/big-untracked.txt b/big-untracked.txt"),
        "{text:.80}"
    );
    assert!(!text.contains("Binary files"), "{text:.80}");
    assert!(!text.contains("… patch truncated"), "{text:.80}");
    assert!(text.ends_with('\n'), "{text:.80}");

    let patch = api_patch(&fixture, "parent/patch", "working", "tracked.txt");
    let text = patch["text"].as_str().unwrap();
    assert_eq!(patch["truncated"], true);
    assert_eq!(patch["bytes"], text.len());
    assert!(text.len() <= 2 * 1024 * 1024);
    assert!(text.ends_with('\n'));
    assert!(!text.contains("… patch truncated"));

    let output = grazing(&fixture.home)
        .args(["diff", "parent/patch", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let project = &json["projects"][0];
    assert_eq!(project["patch_truncated"], true);
    assert_eq!(project["patch_limit"], 2 * 1024 * 1024);
    assert!(project["patch_bytes"].as_u64().unwrap() <= 2 * 1024 * 1024);
    assert!(
        project["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|warning| warning.as_str().unwrap().contains("patch truncated"))
    );
    assert!(
        !project["patch"]
            .as_str()
            .unwrap()
            .contains("… patch truncated")
    );
}

#[test]
fn file_statuses_cover_added_deleted_and_type_changes() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    fs::write(repo.join("del.txt"), "to delete\n").unwrap();
    fs::write(repo.join("type.txt"), "regular file\n").unwrap();
    fs::write(repo.join("base.txt"), "base target\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "status base"]);
    assert_success(&run_create(
        &fixture,
        "statuses",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/statuses").join("A");
    fs::remove_file(worktree.join("del.txt")).unwrap();
    fs::remove_file(worktree.join("type.txt")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("base.txt", worktree.join("type.txt")).unwrap();
    #[cfg(not(unix))]
    fs::write(worktree.join("type.txt"), "changed\n").unwrap();
    fs::write(worktree.join("added.txt"), "added\n").unwrap();
    git(&worktree, &["add", "-A"]);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/statuses", "--staged", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let files = json["projects"][0]["files"].as_array().unwrap();
    let find = |path: &str| {
        files
            .iter()
            .find(|file| file["path"] == path)
            .unwrap_or_else(|| panic!("missing {path}"))
    };
    assert_eq!(find("added.txt")["status"], "added");
    assert_eq!(find("del.txt")["status"], "deleted");
    #[cfg(unix)]
    assert_eq!(find("type.txt")["status"], "type_changed");
    #[cfg(not(unix))]
    assert_eq!(find("type.txt")["status"], "modified");

    let patch = api_patch(&fixture, "parent/statuses", "staged", "del.txt");
    assert!(
        patch["text"]
            .as_str()
            .unwrap()
            .contains("deleted file mode")
    );
    let patch = api_patch(&fixture, "parent/statuses", "staged", "added.txt");
    assert!(patch["text"].as_str().unwrap().contains("new file mode"));
    let patch = api_patch(&fixture, "parent/statuses", "staged", "type.txt");
    let text = patch["text"].as_str().unwrap();
    assert!(text.contains("type.txt"), "{text}");
    #[cfg(unix)]
    assert!(text.contains("120000"), "{text}");
}
