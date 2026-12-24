use super::inspect::{open_count, reset_opens};
use super::{untracked_patch, untracked_patch_from_entry, untracked_scan};
use crate::git::PATCH_LIMIT_BYTES;
use std::fs;
use std::process::Command;
use tempfile::TempDir;

fn repo() -> TempDir {
    let dir = TempDir::new().unwrap();
    let status = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(dir.path())
        .status()
        .unwrap();
    assert!(status.success());
    dir
}

#[test]
fn scans_text_binary_and_large_untracked_files() {
    let dir = repo();
    fs::write(dir.path().join("new.txt"), "line one\nline two\n").unwrap();
    fs::write(dir.path().join("no-newline.txt"), "tail").unwrap();
    fs::write(dir.path().join("bin.dat"), [0u8, 1, 2]).unwrap();
    fs::write(dir.path().join("large.txt"), vec![b'a'; 1_048_577]).unwrap();
    let scan = untracked_scan(dir.path()).unwrap();
    assert!(scan.warnings.is_empty(), "{:?}", scan.warnings);
    assert_eq!(scan.total, 4);
    assert!(!scan.truncated);
    let find = |path: &str| {
        scan.entries
            .iter()
            .find(|entry| entry.path == path)
            .unwrap_or_else(|| panic!("missing {path}"))
    };
    assert_eq!(find("new.txt").additions, 2);
    assert!(!find("new.txt").binary);
    assert_eq!(find("no-newline.txt").additions, 1);
    assert!(find("bin.dat").binary);
    assert_eq!(find("bin.dat").additions, 0);
    assert!(!find("large.txt").binary);
    assert!(find("large.txt").too_large);
    assert_eq!(find("large.txt").additions, 1);
}

#[test]
fn renders_patches_for_untracked_files() {
    let dir = repo();
    fs::write(dir.path().join("new.txt"), "line one\nline two\n").unwrap();
    fs::write(dir.path().join("bin.dat"), [0u8, 1]).unwrap();
    let patch = untracked_patch(dir.path(), "new.txt", PATCH_LIMIT_BYTES)
        .unwrap()
        .unwrap();
    let text = patch.text;
    assert!(text.contains("diff --git a/new.txt b/new.txt"), "{text}");
    assert!(text.contains("new file mode 100644"), "{text}");
    assert!(text.contains("+line one"), "{text}");
    let binary = untracked_patch(dir.path(), "bin.dat", PATCH_LIMIT_BYTES)
        .unwrap()
        .unwrap();
    assert!(
        binary
            .text
            .contains("Binary files /dev/null and b/bin.dat differ"),
        "{}",
        binary.text
    );
    assert!(
        untracked_patch(dir.path(), "missing.txt", PATCH_LIMIT_BYTES)
            .unwrap()
            .is_none()
    );
}

#[cfg(unix)]
#[test]
fn preserves_symlink_and_executable_modes() {
    use std::os::unix::fs::PermissionsExt;
    let dir = repo();
    fs::write(dir.path().join("run.sh"), "#!/bin/sh\necho hi\n").unwrap();
    let script = dir.path().join("run.sh");
    let mut permissions = fs::metadata(&script).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script, permissions).unwrap();
    std::os::unix::fs::symlink("run.sh", dir.path().join("link")).unwrap();
    let scan = untracked_scan(dir.path()).unwrap();
    let find = |path: &str| {
        scan.entries
            .iter()
            .find(|entry| entry.path == path)
            .unwrap()
    };
    assert_eq!(find("run.sh").mode, 0o100755);
    assert_eq!(find("link").mode, 0o120000);
    assert_eq!(find("link").additions, 1);
    let patch = untracked_patch(dir.path(), "run.sh", PATCH_LIMIT_BYTES)
        .unwrap()
        .unwrap();
    assert!(
        patch.text.contains("new file mode 100755"),
        "{}",
        patch.text
    );
    let link = untracked_patch(dir.path(), "link", PATCH_LIMIT_BYTES)
        .unwrap()
        .unwrap();
    assert!(link.text.contains("new file mode 120000"), "{}", link.text);
    assert!(link.text.contains("+run.sh"), "{}", link.text);
}

#[test]
fn reports_nested_repositories_as_unexpanded_entries() {
    let dir = repo();
    let nested = dir.path().join("nested");
    fs::create_dir_all(&nested).unwrap();
    let output = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(&nested)
        .output()
        .unwrap();
    assert!(output.status.success());
    let scan = untracked_scan(dir.path()).unwrap();
    assert_eq!(scan.total, 1);
    let entry = &scan.entries[0];
    assert_eq!(entry.path, "nested/");
    assert!(entry.directory);
    assert_eq!(entry.additions, 0);
    assert!(
        scan.warnings
            .iter()
            .any(|warning| warning.contains("nested/") && warning.contains("cannot be expanded")),
        "{:?}",
        scan.warnings
    );
    assert!(
        untracked_patch_from_entry(dir.path(), entry, PATCH_LIMIT_BYTES)
            .unwrap()
            .is_none()
    );
}

#[test]
fn scan_and_patch_read_each_small_file_once() {
    let dir = repo();
    fs::write(dir.path().join("new.txt"), "one\ntwo\n").unwrap();
    reset_opens();
    let scan = untracked_scan(dir.path()).unwrap();
    assert_eq!(open_count(), 1);
    reset_opens();
    let patch = untracked_patch_from_entry(dir.path(), &scan.entries[0], PATCH_LIMIT_BYTES)
        .unwrap()
        .unwrap();
    assert_eq!(open_count(), 1);
    assert!(patch.text.contains("@@ -0,0 +1,2 @@"), "{}", patch.text);
    assert!(patch.text.contains("+two"), "{}", patch.text);
}

#[test]
fn scan_reads_large_file_once() {
    let dir = repo();
    fs::write(dir.path().join("large.txt"), "line\n".repeat(300_000)).unwrap();
    reset_opens();
    let scan = untracked_scan(dir.path()).unwrap();
    assert_eq!(open_count(), 1);
    assert_eq!(scan.entries[0].additions, 300_000);
    assert!(scan.entries[0].too_large);
}

#[test]
fn patch_reflects_changes_after_scan() {
    let dir = repo();
    let path = dir.path().join("new.txt");
    fs::write(&path, "old\n").unwrap();
    let scan = untracked_scan(dir.path()).unwrap();
    fs::write(&path, "new\nsecond\nthird\n").unwrap();
    let patch = untracked_patch_from_entry(dir.path(), &scan.entries[0], PATCH_LIMIT_BYTES)
        .unwrap()
        .unwrap();
    assert!(patch.text.contains("@@ -0,0 +1,3 @@"), "{}", patch.text);
    assert!(patch.text.contains("+third"), "{}", patch.text);
}
