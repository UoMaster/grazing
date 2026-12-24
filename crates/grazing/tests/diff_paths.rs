mod common;

use common::*;
use serde_json::Value;
use std::fs;

fn paths(json: &Value) -> Vec<String> {
    json["projects"][0]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn diff_and_patch_report_renames_across_modes() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    fs::write(repo.join("old.txt"), "line1\nline2\nline3\nline4\nline5\n").unwrap();
    fs::write(repo.join("pure.txt"), "pure1\npure2\npure3\npure4\n").unwrap();
    fs::write(repo.join("中文 旧.txt"), "中文一\n中文二\n中文三\n").unwrap();
    fs::write(repo.join("work.txt"), "work1\nwork2\nwork3\nwork4\n").unwrap();
    fs::create_dir_all(repo.join("olddir/sub")).unwrap();
    fs::write(repo.join("olddir/a.txt"), "dir a1\ndir a2\ndir a3\n").unwrap();
    fs::write(repo.join("olddir/sub/b.txt"), "dir b1\ndir b2\ndir b3\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base files"]);
    assert_success(&run_create(
        &fixture,
        "rename",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/rename").join("A");
    fs::create_dir_all(worktree.join("dir")).unwrap();
    git(&worktree, &["mv", "old.txt", "dir/new name.txt"]);
    fs::write(
        worktree.join("dir/new name.txt"),
        "line1\nline2\nline3\nline4\nline5\nline6\n",
    )
    .unwrap();
    git(&worktree, &["mv", "pure.txt", "pure renamed.txt"]);
    git(&worktree, &["mv", "中文 旧.txt", "中文 新.txt"]);
    git(&worktree, &["mv", "olddir", "newdir"]);
    git(&worktree, &["add", "-A"]);

    let output = grazing(&fixture.home)
        .args(["diff", "parent/rename", "--staged", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let files = json["projects"][0]["files"].as_array().unwrap();
    let find = |path: &str| {
        files
            .iter()
            .find(|file| file["path"] == path)
            .unwrap_or_else(|| panic!("missing {path} in {files:?}"))
    };
    assert_eq!(find("dir/new name.txt")["old_path"], "old.txt");
    assert_eq!(find("dir/new name.txt")["status"], "renamed");
    assert_eq!(find("pure renamed.txt")["old_path"], "pure.txt");
    assert_eq!(find("pure renamed.txt")["status"], "renamed");
    assert_eq!(find("pure renamed.txt")["additions"], 0);
    assert_eq!(find("中文 新.txt")["old_path"], "中文 旧.txt");
    assert_eq!(find("中文 新.txt")["status"], "renamed");
    assert_eq!(find("newdir/a.txt")["old_path"], "olddir/a.txt");
    assert_eq!(find("newdir/a.txt")["status"], "renamed");
    assert_eq!(find("newdir/sub/b.txt")["old_path"], "olddir/sub/b.txt");
    assert_eq!(find("newdir/sub/b.txt")["status"], "renamed");
    assert!(
        files
            .iter()
            .all(|file| !file["path"].as_str().unwrap().contains(" => "))
    );

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/rename",
            "--mode",
            "staged",
            "--project",
            "A",
            "--path",
            "dir/new name.txt",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let patch = json["text"].as_str().unwrap();
    assert!(patch.contains("rename from old.txt"), "{patch}");
    assert!(patch.contains("rename to dir/new name.txt"), "{patch}");
    assert!(patch.contains("+line6"), "{patch}");
    assert_eq!(json["truncated"], false);
    assert_eq!(json["escaped"], false);

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/rename",
            "--mode",
            "staged",
            "--project",
            "A",
            "--path",
            "dir/new name.txt",
            "--old-path",
            "old.txt",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        json["text"]
            .as_str()
            .unwrap()
            .contains("rename from old.txt")
    );

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/rename",
            "--mode",
            "staged",
            "--project",
            "A",
            "--path",
            "old.txt",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        json["text"]
            .as_str()
            .unwrap()
            .contains("rename from old.txt")
    );

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/rename",
            "--mode",
            "staged",
            "--project",
            "A",
            "--path",
            "dir/new name.txt",
            "--old-path",
            "wrong.txt",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["text"], "");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/rename", "--staged", "--name-only"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("old.txt → dir/new name.txt"), "{stdout}");
    assert!(stdout.contains("pure.txt → pure renamed.txt"), "{stdout}");
    assert!(stdout.contains("中文 旧.txt → 中文 新.txt"), "{stdout}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/rename", "--staged", "--stat"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("files changed") || stdout.contains("file changed"));
    assert!(stdout.contains("new name.txt"), "{stdout}");

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/rename",
            "--mode",
            "staged",
            "--project",
            "A",
            "--path",
            "newdir/sub/b.txt",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let patch = json["text"].as_str().unwrap();
    assert!(patch.contains("rename from olddir/sub/b.txt"), "{patch}");
    assert!(patch.contains("rename to newdir/sub/b.txt"), "{patch}");

    git(&worktree, &["commit", "-q", "-m", "renames"]);
    fs::write(
        worktree.join("dir/new name.txt"),
        "line1\nline2\nline3\nline4\nline5\nline6\nworking edit\n",
    )
    .unwrap();
    let output = grazing(&fixture.home)
        .args(["diff", "parent/rename", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let files = json["projects"][0]["files"].as_array().unwrap();
    let edited = files
        .iter()
        .find(|file| file["path"] == "dir/new name.txt")
        .expect("edited renamed file missing");
    assert_eq!(edited["status"], "modified");
    assert!(edited["old_path"].is_null());

    let output = grazing(&fixture.home)
        .args(["diff", "parent/rename", "--base", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let files = json["projects"][0]["files"].as_array().unwrap();
    assert!(files.iter().any(|file| {
        file["path"] == "dir/new name.txt"
            && file["old_path"] == "old.txt"
            && file["status"] == "renamed"
            && file["additions"] == 2
    }));
    assert!(files.iter().any(|file| {
        file["path"] == "newdir/sub/b.txt"
            && file["old_path"] == "olddir/sub/b.txt"
            && file["status"] == "renamed"
    }));

    let output = grazing(&fixture.home)
        .args(["api", "diff", "parent/rename", "--mode", "staged"])
        .output()
        .unwrap();
    assert_success(&output);
}

#[test]
fn diff_handles_special_paths_and_literal_pathspecs() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    let names: &[&str] = if cfg!(unix) {
        &[
            "space name.txt",
            "中文 文件.txt",
            "quote\"file.txt",
            "back\\slash.txt",
            "tab\tfile.txt",
            "line\nbreak.txt",
            "a[1].txt",
            "a1.txt",
        ]
    } else {
        &["space name.txt", "中文 文件.txt", "a[1].txt", "a1.txt"]
    };
    for (index, name) in names.iter().enumerate() {
        fs::write(repo.join(name), format!("base {index}\n")).unwrap();
    }
    #[cfg(unix)]
    {
        fs::write(repo.join("star*.txt"), "base star\n").unwrap();
        fs::write(repo.join("star1.txt"), "base star1\n").unwrap();
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "special files"]);
    assert_success(&run_create(
        &fixture,
        "special",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/special").join("A");
    for (index, name) in names.iter().enumerate() {
        fs::write(
            worktree.join(name),
            format!("base {index}\nchanged {index}\n"),
        )
        .unwrap();
    }
    #[cfg(unix)]
    {
        fs::write(worktree.join("star*.txt"), "base star\nchanged star\n").unwrap();
        fs::write(worktree.join("star1.txt"), "base star1\nchanged star1\n").unwrap();
    }
    let untracked = if cfg!(unix) {
        "untracked\nname.txt"
    } else {
        "untracked name.txt"
    };
    fs::write(worktree.join(untracked), "untracked token\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/special", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let listed = paths(&json);
    for name in names {
        assert!(listed.iter().any(|path| path == name), "missing {name:?}");
    }
    assert!(listed.iter().any(|path| path == untracked));
    assert!(
        listed
            .iter()
            .all(|path| !path.starts_with('"') || path == "quote\"file.txt")
    );
    let untracked_entry = json["projects"][0]["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["path"] == untracked)
        .unwrap();
    assert_eq!(untracked_entry["status"], "untracked");

    for (index, name) in names.iter().enumerate() {
        let output = grazing(&fixture.home)
            .args([
                "api",
                "patch",
                "parent/special",
                "--mode",
                "working",
                "--project",
                "A",
                "--path",
                name,
            ])
            .output()
            .unwrap();
        assert_success(&output);
        let json: Value = serde_json::from_slice(&output.stdout).unwrap();
        let text = json["text"].as_str().unwrap();
        assert!(
            text.contains(&format!("+changed {index}")),
            "{name}: {text}"
        );
    }

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/special",
            "--mode",
            "working",
            "--project",
            "A",
            "--path",
            "a[1].txt",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let text = json["text"].as_str().unwrap();
    assert!(text.contains("a[1].txt"), "{text}");
    assert!(!text.contains("a1.txt"), "{text}");

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/special",
            "--mode",
            "working",
            "--project",
            "A",
            "--path",
            "*",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["text"], "");

    let output = grazing(&fixture.home)
        .args([
            "api",
            "patch",
            "parent/special",
            "--mode",
            "working",
            "--project",
            "A",
            "--path",
            untracked,
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let text = json["text"].as_str().unwrap();
    #[cfg(unix)]
    {
        assert!(
            text.starts_with("diff --git \"a/untracked\\nname.txt\""),
            "{text}"
        );
        assert!(text.contains("+++ \"b/untracked\\nname.txt\""), "{text}");
    }
    #[cfg(not(unix))]
    assert!(
        text.contains("diff --git a/untracked name.txt b/untracked name.txt"),
        "{text}"
    );
    assert!(text.contains("+untracked token"), "{text}");

    #[cfg(unix)]
    {
        let output = grazing(&fixture.home)
            .args([
                "api",
                "patch",
                "parent/special",
                "--mode",
                "working",
                "--project",
                "A",
                "--path",
                "star*.txt",
            ])
            .output()
            .unwrap();
        assert_success(&output);
        let json: Value = serde_json::from_slice(&output.stdout).unwrap();
        let text = json["text"].as_str().unwrap();
        assert!(text.contains("star*.txt"), "{text}");
        assert!(!text.contains("star1.txt"), "{text}");
    }
}
