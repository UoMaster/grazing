use anyhow::{Context, Result, bail};
use std::path::Path;
use std::process::{Command, Output};

mod untracked;
pub use untracked::*;

const MAX_UNTRACKED_FILES: usize = 2_000;
const MAX_UNTRACKED_BYTES: u64 = 1_048_576;
const BINARY_PROBE: usize = 8_000;

pub struct DiffFile {
    pub path: String,
    pub additions: usize,
    pub deletions: usize,
    pub binary: bool,
}

pub fn diff_numstat(path: &Path, extra: &[&str]) -> Result<Vec<DiffFile>> {
    let mut args = vec!["--numstat", "--no-color"];
    args.extend_from_slice(extra);
    let output = run_diff(path, &args)?;
    Ok(parse_numstat(&diff_checked(output, path, &args)?))
}

pub fn diff_text(path: &Path, extra: &[&str], color: bool) -> Result<String> {
    let color = if color {
        "--color=always"
    } else {
        "--color=never"
    };
    let mut args = vec![color];
    args.extend_from_slice(extra);
    let output = run_diff(path, &args)?;
    diff_checked(output, path, &args)
}

pub fn diff_stat(path: &Path, extra: &[&str], color: bool) -> Result<String> {
    let color = if color {
        "--color=always"
    } else {
        "--color=never"
    };
    let mut args = vec!["--stat", color];
    args.extend_from_slice(extra);
    let output = run_diff(path, &args)?;
    diff_checked(output, path, &args)
}

fn run_diff(dir: &Path, args: &[&str]) -> Result<Output> {
    let dir = crate::util::simplify_path(dir);
    Command::new("git")
        .arg("-C")
        .arg(&dir)
        .args(["-c", "core.quotePath=false", "diff", "--no-ext-diff"])
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_PAGER", "cat")
        .output()
        .with_context(|| format!("failed to run git diff in {}", dir.display()))
}

fn diff_checked(output: Output, dir: &Path, args: &[&str]) -> Result<String> {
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
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string())
}

fn parse_numstat(text: &str) -> Vec<DiffFile> {
    text.lines().filter_map(parse_numstat_line).collect()
}

fn parse_numstat_line(line: &str) -> Option<DiffFile> {
    let mut fields = line.splitn(3, '\t');
    let additions = fields.next()?;
    let deletions = fields.next()?;
    let path = fields.next()?.to_string();
    if path.is_empty() {
        return None;
    }
    let binary = additions == "-" || deletions == "-";
    Some(DiffFile {
        path,
        additions: additions.parse().unwrap_or(0),
        deletions: deletions.parse().unwrap_or(0),
        binary,
    })
}
