use super::{DiffFile, MAX_UNTRACKED_FILES};
use anyhow::{Context, Result, bail};
use grazing_schema::FileStatus;
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

mod inspect;
mod render;
#[cfg(test)]
mod tests;

use inspect::inspect_untracked;
use render::render_patch;

#[derive(Clone, Debug)]
pub struct UntrackedEntry {
    pub path: String,
    pub additions: usize,
    pub deletions: usize,
    pub binary: bool,
    pub too_large: bool,
    pub bytes: u64,
    pub mode: u32,
    pub directory: bool,
    pub(crate) modified: Option<SystemTime>,
}

pub struct UntrackedScan {
    pub entries: Vec<UntrackedEntry>,
    pub warnings: Vec<String>,
    pub total: usize,
    pub truncated: bool,
}

pub struct UntrackedPatch {
    pub text: String,
    pub escaped: bool,
    pub truncated: bool,
}

pub fn untracked_files(dir: &Path) -> Result<Vec<String>> {
    list_files(dir, &["ls-files", "--others", "--exclude-standard", "-z"])
}

fn untracked_files_scoped(dir: &Path, path: &str) -> Result<Vec<String>> {
    list_files(
        dir,
        &[
            "--literal-pathspecs",
            "ls-files",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
            path,
        ],
    )
}

fn list_files(dir: &Path, args: &[&str]) -> Result<Vec<String>> {
    let output = crate::git::run_read(dir, args)?;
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

pub fn untracked_count(dir: &Path) -> Result<usize> {
    untracked_files(dir).map(|files| files.len())
}

pub fn merge_untracked_files(
    files: &mut Vec<DiffFile>,
    entries: &[UntrackedEntry],
) -> Vec<UntrackedEntry> {
    let mut existing = files
        .iter()
        .map(|file| file.path.clone())
        .collect::<HashSet<_>>();
    let mut added = Vec::new();
    for entry in entries {
        if !existing.insert(entry.path.clone()) {
            continue;
        }
        files.push(DiffFile {
            path: entry.path.clone(),
            old_path: None,
            status: FileStatus::Untracked,
            additions: entry.additions,
            deletions: entry.deletions,
            binary: entry.binary,
            too_large: entry.too_large,
        });
        added.push(entry.clone());
    }
    added
}

pub fn untracked_scan(dir: &Path) -> Result<UntrackedScan> {
    let files = untracked_files(dir)?;
    let total = files.len();
    let truncated = total > MAX_UNTRACKED_FILES;
    let mut entries = Vec::new();
    let mut warnings = Vec::new();
    for path in files.into_iter().take(MAX_UNTRACKED_FILES) {
        match inspect_untracked(dir, &path) {
            Ok(Some(entry)) => {
                if entry.directory {
                    warnings.push(format!(
                        "{path}: nested Git repository or directory cannot be expanded"
                    ));
                }
                entries.push(entry);
            }
            Ok(None) => warnings.push(format!("{path}: unsupported untracked entry")),
            Err(error) => warnings.push(format!("{path}: {error:#}")),
        }
    }
    if truncated {
        warnings.push(format!(
            "more than {MAX_UNTRACKED_FILES} untracked files ({total} total); only the first {MAX_UNTRACKED_FILES} are shown"
        ));
    }
    Ok(UntrackedScan {
        entries,
        warnings,
        total,
        truncated,
    })
}

pub fn untracked_patch(dir: &Path, path: &str, limit: usize) -> Result<Option<UntrackedPatch>> {
    let files = untracked_files_scoped(dir, path)?;
    if !files.iter().any(|candidate| candidate == path) {
        return Ok(None);
    }
    let entry = match inspect_untracked(dir, path)? {
        Some(entry) => entry,
        None => return Ok(None),
    };
    render_patch(dir, &entry, limit)
}

pub fn untracked_patch_from_entry(
    dir: &Path,
    entry: &UntrackedEntry,
    limit: usize,
) -> Result<Option<UntrackedPatch>> {
    let full = dir.join(&entry.path);
    let fresh = match fs::symlink_metadata(&full) {
        Ok(metadata) => {
            let changed =
                metadata.len() != entry.bytes || metadata.modified().ok() != entry.modified;
            if changed {
                match inspect_untracked(dir, &entry.path)? {
                    Some(entry) => Some(entry),
                    None => return Ok(None),
                }
            } else {
                None
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error).with_context(|| format!("cannot read {}", full.display()));
        }
    };
    let active = fresh.as_ref().unwrap_or(entry);
    render_patch(dir, active, limit)
}
