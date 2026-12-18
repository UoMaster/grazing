use super::{BINARY_PROBE, MAX_UNTRACKED_BYTES, MAX_UNTRACKED_FILES};
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct UntrackedEntry {
    pub path: String,
    pub additions: usize,
    pub deletions: usize,
    pub binary: bool,
    pub bytes: u64,
    pub mode: u32,
}

pub struct UntrackedScan {
    pub entries: Vec<UntrackedEntry>,
    pub warnings: Vec<String>,
}

pub fn untracked_files(dir: &Path) -> Result<Vec<String>> {
    let output = crate::git::run_read(dir, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        if message.is_empty() {
            bail!("git ls-files failed in {}", dir.display());
        }
        bail!("git ls-files failed in {}: {message}", dir.display());
    }
    let mut files = output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).to_string())
        .collect::<Vec<_>>();
    files.sort();
    Ok(files)
}

pub fn untracked_scan(dir: &Path) -> Result<UntrackedScan> {
    let files = untracked_files(dir)?;
    let mut entries = Vec::new();
    let mut warnings = Vec::new();
    for (index, path) in files.into_iter().enumerate() {
        if index >= MAX_UNTRACKED_FILES {
            warnings.push(format!(
                "more than {MAX_UNTRACKED_FILES} untracked files; only the first {MAX_UNTRACKED_FILES} are shown"
            ));
            break;
        }
        match inspect_untracked(dir, &path) {
            Ok(Some(entry)) => entries.push(entry),
            Ok(None) => {}
            Err(error) => warnings.push(format!("{path}: {error:#}")),
        }
    }
    Ok(UntrackedScan { entries, warnings })
}

pub fn untracked_patch(dir: &Path, path: &str) -> Result<Option<String>> {
    let files = untracked_files(dir)?;
    if !files.iter().any(|candidate| candidate == path) {
        return Ok(None);
    }
    untracked_patch_known(dir, path)
}

pub fn untracked_patch_known(dir: &Path, path: &str) -> Result<Option<String>> {
    let entry = match inspect_untracked(dir, path)? {
        Some(entry) => entry,
        None => return Ok(None),
    };
    let full = dir.join(path);
    let content = read_content(&full, entry.mode)?;
    Ok(Some(render_patch(&entry, content.as_deref())))
}

fn inspect_untracked(dir: &Path, path: &str) -> Result<Option<UntrackedEntry>> {
    let full = dir.join(path);
    let metadata =
        fs::symlink_metadata(&full).with_context(|| format!("cannot read {}", full.display()))?;
    let file_type = metadata.file_type();
    if file_type.is_symlink() {
        let target =
            fs::read_link(&full).with_context(|| format!("cannot read {}", full.display()))?;
        let bytes = target.to_string_lossy().into_owned();
        let len = bytes.len() as u64;
        return Ok(Some(UntrackedEntry {
            path: path.to_string(),
            additions: 1,
            deletions: 0,
            binary: false,
            bytes: len,
            mode: 0o120000,
        }));
    }
    if !file_type.is_file() {
        return Ok(None);
    }
    let bytes = metadata.len();
    let mode = file_mode(&metadata);
    if bytes > MAX_UNTRACKED_BYTES {
        return Ok(Some(UntrackedEntry {
            path: path.to_string(),
            additions: 0,
            deletions: 0,
            binary: true,
            bytes,
            mode,
        }));
    }
    let content = fs::read(&full).with_context(|| format!("cannot read {}", full.display()))?;
    let binary = is_binary(&content);
    let additions = if binary { 0 } else { count_lines(&content) };
    Ok(Some(UntrackedEntry {
        path: path.to_string(),
        additions,
        deletions: 0,
        binary,
        bytes,
        mode,
    }))
}

fn read_content(full: &Path, mode: u32) -> Result<Option<Vec<u8>>> {
    if mode == 0o120000 {
        let target =
            fs::read_link(full).with_context(|| format!("cannot read {}", full.display()))?;
        return Ok(Some(target.to_string_lossy().as_bytes().to_vec()));
    }
    let metadata =
        fs::symlink_metadata(full).with_context(|| format!("cannot read {}", full.display()))?;
    if metadata.len() > MAX_UNTRACKED_BYTES {
        return Ok(None);
    }
    let content = fs::read(full).with_context(|| format!("cannot read {}", full.display()))?;
    if is_binary(&content) {
        return Ok(None);
    }
    Ok(Some(content))
}

fn is_binary(content: &[u8]) -> bool {
    content.iter().take(BINARY_PROBE).any(|byte| *byte == 0)
}

fn count_lines(content: &[u8]) -> usize {
    if content.is_empty() {
        return 0;
    }
    let newlines = content.iter().filter(|byte| **byte == b'\n').count();
    if content.ends_with(b"\n") {
        newlines
    } else {
        newlines + 1
    }
}

fn render_patch(entry: &UntrackedEntry, content: Option<&[u8]>) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "diff --git a/{0} b/{0}\nnew file mode {1:06o}\n",
        entry.path, entry.mode
    ));
    match content {
        Some(bytes) if !entry.binary => {
            out.push_str(&format!("--- /dev/null\n+++ b/{}\n", entry.path));
            if entry.additions > 0 {
                out.push_str(&format!("@@ -0,0 +1,{} @@\n", entry.additions));
                let text = String::from_utf8_lossy(bytes);
                let mut parts = text.split('\n').collect::<Vec<_>>();
                if text.ends_with('\n') {
                    parts.pop();
                }
                let missing_newline = !text.ends_with('\n') && !text.is_empty();
                for part in &parts {
                    out.push('+');
                    out.push_str(part);
                    out.push('\n');
                }
                if missing_newline {
                    out.push_str("\\ No newline at end of file\n");
                }
            }
        }
        _ => {
            out.push_str(&format!(
                "Binary files /dev/null and b/{} differ\n",
                entry.path
            ));
        }
    }
    out
}

#[cfg(unix)]
fn file_mode(metadata: &fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    if metadata.permissions().mode() & 0o111 != 0 {
        0o100755
    } else {
        0o100644
    }
}

#[cfg(not(unix))]
fn file_mode(_metadata: &fs::Metadata) -> u32 {
    0o100644
}

#[cfg(test)]
mod tests {
    use super::{untracked_patch, untracked_scan};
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
        assert!(find("large.txt").binary);
        assert_eq!(find("large.txt").additions, 0);
    }

    #[test]
    fn renders_patches_for_untracked_files() {
        let dir = repo();
        fs::write(dir.path().join("new.txt"), "line one\nline two\n").unwrap();
        fs::write(dir.path().join("bin.dat"), [0u8, 1]).unwrap();
        let patch = untracked_patch(dir.path(), "new.txt").unwrap().unwrap();
        assert!(patch.contains("diff --git a/new.txt b/new.txt"), "{patch}");
        assert!(patch.contains("new file mode 100644"), "{patch}");
        assert!(patch.contains("+line one"), "{patch}");
        let binary = untracked_patch(dir.path(), "bin.dat").unwrap().unwrap();
        assert!(
            binary.contains("Binary files /dev/null and b/bin.dat differ"),
            "{binary}"
        );
        assert!(
            untracked_patch(dir.path(), "missing.txt")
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
        let patch = untracked_patch(dir.path(), "run.sh").unwrap().unwrap();
        assert!(patch.contains("new file mode 100755"), "{patch}");
        let link = untracked_patch(dir.path(), "link").unwrap().unwrap();
        assert!(link.contains("new file mode 120000"), "{link}");
        assert!(link.contains("+run.sh"), "{link}");
    }
}
