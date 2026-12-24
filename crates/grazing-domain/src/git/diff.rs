use anyhow::{Context, Result, bail};
use grazing_schema::FileStatus;
use std::collections::HashMap;
use std::path::Path;
use std::process::{Command, Output};

mod codec;
mod untracked;
pub use codec::*;
pub use untracked::*;

const MAX_UNTRACKED_FILES: usize = 2_000;
const MAX_UNTRACKED_BYTES: u64 = 1_048_576;
const BINARY_PROBE: usize = 8_000;

#[derive(Clone, Debug)]
pub struct DiffFile {
    pub path: String,
    pub old_path: Option<String>,
    pub status: FileStatus,
    pub additions: usize,
    pub deletions: usize,
    pub binary: bool,
    pub too_large: bool,
}

#[derive(Clone, Debug)]
pub struct DiffText {
    pub text: String,
    pub escaped: bool,
    pub truncated: bool,
}

pub fn diff_numstat(path: &Path, extra: &[&str]) -> Result<Vec<DiffFile>> {
    let mut args = vec!["--numstat", "-z", "--no-color"];
    args.extend_from_slice(extra);
    let output = run_diff(path, &args)?;
    let bytes = diff_checked_bytes(output, path, &args)?;
    let mut files = parse_numstat_z(&bytes);
    let mut status_args = vec!["--name-status", "-z", "--no-color"];
    status_args.extend_from_slice(extra);
    let status_output = run_diff(path, &status_args)?;
    let status_bytes = diff_checked_bytes(status_output, path, &status_args)?;
    apply_statuses(&mut files, &status_bytes);
    files.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(files)
}

pub fn staged_count(path: &Path) -> Result<usize> {
    let args = ["--numstat", "-z", "--no-color", "--cached"];
    let output = run_diff(path, &args)?;
    let bytes = diff_checked_bytes(output, path, &args)?;
    let mut paths = parse_numstat_z(&bytes)
        .into_iter()
        .map(|file| file.path)
        .collect::<Vec<_>>();
    paths.sort();
    paths.dedup();
    Ok(paths.len())
}

pub fn diff_text_detailed(path: &Path, extra: &[&str], color: bool) -> Result<DiffText> {
    let color = if color {
        "--color=always"
    } else {
        "--color=never"
    };
    let mut args = vec![color];
    args.extend_from_slice(extra);
    let output = run_diff_bounded(path, &args, PATCH_LIMIT_BYTES)?;
    let (bytes, truncated) = if output.truncated {
        let cut_at = output
            .stdout
            .iter()
            .take(PATCH_LIMIT_BYTES)
            .rposition(|byte| *byte == b'\n')
            .map(|position| position + 1)
            .unwrap_or_else(|| {
                let cut = PATCH_LIMIT_BYTES.min(output.stdout.len());
                match std::str::from_utf8(&output.stdout[..cut]) {
                    Ok(_) => cut,
                    Err(error) if error.error_len().is_none() => error.valid_up_to(),
                    Err(_) => cut,
                }
            });
        (output.stdout[..cut_at].to_vec(), true)
    } else {
        (output.stdout, false)
    };
    let (text, escaped) = decode_output(&bytes);
    Ok(DiffText {
        text,
        escaped,
        truncated,
    })
}

pub fn diff_text(path: &Path, extra: &[&str], color: bool) -> Result<String> {
    diff_text_detailed(path, extra, color).map(|text| text.text)
}

pub fn diff_stat(path: &Path, extra: &[&str], color: bool) -> Result<DiffText> {
    let color = if color {
        "--color=always"
    } else {
        "--color=never"
    };
    let mut args = vec!["--stat", color];
    args.extend_from_slice(extra);
    let output = run_diff(path, &args)?;
    let bytes = diff_checked_bytes(output, path, &args)?;
    let (text, escaped) = decode_output(&bytes);
    Ok(DiffText {
        text,
        escaped,
        truncated: false,
    })
}

fn run_diff(dir: &Path, args: &[&str]) -> Result<Output> {
    let dir = crate::util::simplify_path(dir);
    Command::new("git")
        .arg("--literal-pathspecs")
        .arg("-C")
        .arg(&dir)
        .args([
            "-c",
            "core.quotePath=false",
            "diff",
            "--no-ext-diff",
            "--find-renames",
        ])
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_PAGER", "cat")
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .output()
        .with_context(|| format!("failed to run git diff in {}", dir.display()))
}

struct BoundedOutput {
    stdout: Vec<u8>,
    truncated: bool,
}

fn run_diff_bounded(dir: &Path, args: &[&str], limit: usize) -> Result<BoundedOutput> {
    use std::io::Read;
    use std::process::Stdio;
    let dir = crate::util::simplify_path(dir);
    let mut child = Command::new("git")
        .arg("--literal-pathspecs")
        .arg("-C")
        .arg(&dir)
        .args([
            "-c",
            "core.quotePath=false",
            "diff",
            "--no-ext-diff",
            "--find-renames",
        ])
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_PAGER", "cat")
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("failed to run git diff in {}", dir.display()))?;
    let mut stdout = child.stdout.take().context("git diff stdout missing")?;
    let stderr = child.stderr.take().context("git diff stderr missing")?;
    let stderr_reader = std::thread::spawn(move || {
        let mut reader = stderr;
        let mut data = Vec::new();
        let _ = reader.read_to_end(&mut data);
        data
    });
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 65_536];
    let mut truncated = false;
    loop {
        let read = stdout
            .read(&mut buffer)
            .with_context(|| format!("cannot read git diff in {}", dir.display()))?;
        if read == 0 {
            break;
        }
        let remaining = limit.saturating_add(1).saturating_sub(bytes.len());
        if remaining == 0 {
            truncated = true;
            break;
        }
        let take = read.min(remaining);
        bytes.extend_from_slice(&buffer[..take]);
        if take < read || bytes.len() > limit {
            truncated = true;
            break;
        }
    }
    drop(stdout);
    let status = child
        .wait()
        .with_context(|| format!("cannot wait for git diff in {}", dir.display()))?;
    let stderr = stderr_reader.join().unwrap_or_default();
    if !status.success() && !truncated {
        let message = String::from_utf8_lossy(&stderr);
        let message = message.trim();
        if message.is_empty() {
            bail!("git diff {} failed in {}", args.join(" "), dir.display());
        }
        bail!(
            "git diff {} failed in {}: {message}",
            args.join(" "),
            dir.display()
        );
    }
    Ok(BoundedOutput {
        stdout: bytes,
        truncated,
    })
}

fn diff_checked_bytes(output: Output, dir: &Path, args: &[&str]) -> Result<Vec<u8>> {
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        if message.is_empty() {
            bail!("git diff {} failed in {}", args.join(" "), dir.display());
        }
        bail!(
            "git diff {} failed in {}: {message}",
            args.join(" "),
            dir.display()
        );
    }
    Ok(output.stdout)
}

fn decode_path(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

fn parse_numstat_z(bytes: &[u8]) -> Vec<DiffFile> {
    let mut fields = bytes.split(|byte| *byte == 0);
    let mut files = Vec::new();
    while let Some(head) = fields.next() {
        if head.is_empty() {
            continue;
        }
        let mut parts = head.splitn(3, |byte| *byte == b'\t');
        let Some(additions) = parts.next() else {
            continue;
        };
        let Some(deletions) = parts.next() else {
            continue;
        };
        let Some(path_part) = parts.next() else {
            continue;
        };
        let additions_text = String::from_utf8_lossy(additions);
        let deletions_text = String::from_utf8_lossy(deletions);
        let binary = additions_text == "-" || deletions_text == "-";
        let additions = additions_text.parse().unwrap_or(0);
        let deletions = deletions_text.parse().unwrap_or(0);
        let (path, old_path) = if path_part.is_empty() {
            let Some(old) = fields.next() else {
                continue;
            };
            let Some(new) = fields.next() else {
                continue;
            };
            (decode_path(new), Some(decode_path(old)))
        } else {
            (decode_path(path_part), None)
        };
        if path.is_empty() {
            continue;
        }
        let status = if old_path.is_some() {
            FileStatus::Renamed
        } else {
            FileStatus::Modified
        };
        files.push(DiffFile {
            path,
            old_path,
            status,
            additions,
            deletions,
            binary,
            too_large: false,
        });
    }
    files.sort_by(|left, right| left.path.cmp(&right.path));
    let mut merged: Vec<DiffFile> = Vec::with_capacity(files.len());
    for file in files {
        if let Some(last) = merged.last_mut()
            && last.path == file.path
        {
            last.additions = last.additions.saturating_add(file.additions);
            last.deletions = last.deletions.saturating_add(file.deletions);
            last.binary |= file.binary;
            if last.old_path.is_none() {
                last.old_path = file.old_path;
            }
            if last.status != FileStatus::Renamed && file.status == FileStatus::Renamed {
                last.status = FileStatus::Renamed;
            }
            continue;
        }
        merged.push(file);
    }
    merged
}

fn insert_status(
    map: &mut HashMap<String, (FileStatus, Option<String>)>,
    path: String,
    status: FileStatus,
    old_path: Option<String>,
) {
    let replace = match map.get(&path) {
        Some((existing, _)) => *existing != FileStatus::Unmerged,
        None => true,
    };
    if status == FileStatus::Unmerged || replace {
        map.insert(path, (status, old_path));
    }
}

fn apply_statuses(files: &mut [DiffFile], bytes: &[u8]) {
    let mut fields = bytes.split(|byte| *byte == 0);
    let mut map: HashMap<String, (FileStatus, Option<String>)> = HashMap::new();
    while let Some(code) = fields.next() {
        if code.is_empty() {
            continue;
        }
        let code = String::from_utf8_lossy(code);
        let first = code.chars().next().unwrap_or(' ');
        if first == 'R' || first == 'C' {
            let Some(old) = fields.next() else {
                break;
            };
            let Some(new) = fields.next() else {
                break;
            };
            let old = decode_path(old);
            let path = decode_path(new);
            if path.is_empty() {
                continue;
            }
            insert_status(&mut map, path, FileStatus::Renamed, Some(old));
            continue;
        }
        let Some(path) = fields.next() else {
            break;
        };
        let path = decode_path(path);
        if path.is_empty() {
            continue;
        }
        let status = match first {
            'A' => FileStatus::Added,
            'D' => FileStatus::Deleted,
            'T' => FileStatus::TypeChanged,
            'U' => FileStatus::Unmerged,
            _ => FileStatus::Modified,
        };
        insert_status(&mut map, path, status, None);
    }
    for file in files {
        if let Some((status, old_path)) = map.get(&file.path) {
            if *status == FileStatus::Unmerged {
                file.status = FileStatus::Unmerged;
            } else if file.status != FileStatus::Unmerged {
                file.status = *status;
            }
            if old_path.is_some() {
                file.old_path = old_path.clone();
            }
        }
        if file.status == FileStatus::Unmerged && file.old_path.is_some() {
            file.old_path = None;
        }
    }
}
