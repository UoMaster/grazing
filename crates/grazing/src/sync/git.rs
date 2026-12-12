use crate::sync::state::Mode;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output, Stdio};

pub struct CommandResult {
    pub status: ExitStatus,
    pub stdout: String,
    pub stderr: String,
}

impl CommandResult {
    pub fn success(&self) -> bool {
        self.status.success()
    }

    pub fn message(&self) -> String {
        let text = if self.stderr.trim().is_empty() {
            self.stdout.trim()
        } else {
            self.stderr.trim()
        };
        if text.is_empty() {
            return match self.status.code() {
                Some(code) => format!("git exited with {code}"),
                None => "git was terminated".to_string(),
            };
        }
        text.lines().take(40).collect::<Vec<_>>().join("\n")
    }
}

pub fn run_action(
    worktree: &Path,
    mode: Mode,
    base: &str,
    autostash: bool,
    capture: bool,
) -> Result<CommandResult> {
    let mut args = Vec::new();
    match mode {
        Mode::Rebase => args.push("rebase"),
        Mode::Merge => {
            args.push("merge");
            args.push("--no-edit");
        }
    }
    if autostash {
        args.push("--autostash");
    }
    args.push(base);
    run_git(worktree, &args, capture)
}

pub fn resume(worktree: &Path, mode: Mode, capture: bool) -> Result<CommandResult> {
    let args = match mode {
        Mode::Rebase => ["rebase", "--continue"],
        Mode::Merge => ["merge", "--continue"],
    };
    run_git(worktree, &args, capture)
}

pub fn abort(worktree: &Path, mode: Mode, capture: bool) -> Result<CommandResult> {
    let args = match mode {
        Mode::Rebase => ["rebase", "--abort"],
        Mode::Merge => ["merge", "--abort"],
    };
    run_git(worktree, &args, capture)
}

pub fn branch_upstream(worktree: &Path, branch: &str) -> Option<String> {
    let reference = format!("{branch}@{{upstream}}");
    let output = read(
        worktree,
        &[
            "rev-parse",
            "--abbrev-ref",
            "--symbolic-full-name",
            &reference,
        ],
    )
    .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() || text == reference {
        None
    } else {
        Some(text)
    }
}

pub fn ref_exists(worktree: &Path, name: &str) -> bool {
    let reference = format!("{name}^{{commit}}");
    read(worktree, &["rev-parse", "--verify", "--quiet", &reference])
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub fn conflicted_files(worktree: &Path) -> Result<Vec<String>> {
    let text = read_text(worktree, &["diff", "--name-only", "--diff-filter=U"])?;
    Ok(text.lines().map(str::to_string).collect())
}

pub fn tracked_changes(worktree: &Path) -> Result<usize> {
    let text = read_text(worktree, &["status", "--porcelain"])?;
    Ok(text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with("??"))
        .count())
}

pub fn operation_in_progress(worktree: &Path) -> Option<String> {
    for (name, label) in [
        ("rebase-merge", "rebase"),
        ("rebase-apply", "rebase"),
        ("MERGE_HEAD", "merge"),
        ("CHERRY_PICK_HEAD", "cherry-pick"),
        ("REVERT_HEAD", "revert"),
        ("BISECT_START", "bisect"),
    ] {
        let Ok(output) = read(worktree, &["rev-parse", "--git-path", name]) else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if text.is_empty() {
            continue;
        }
        let path = PathBuf::from(text);
        let path = if path.is_absolute() {
            path
        } else {
            worktree.join(path)
        };
        if path.exists() {
            return Some(label.to_string());
        }
    }
    None
}

fn run_git(worktree: &Path, args: &[&str], capture: bool) -> Result<CommandResult> {
    let worktree = crate::util::simplify_path(worktree);
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(&worktree)
        .args(args)
        .env("GIT_EDITOR", "true")
        .env("GIT_SEQUENCE_EDITOR", "true")
        .env("GIT_TERMINAL_PROMPT", "0");
    if capture {
        let output = command
            .output()
            .with_context(|| format!("failed to run git in {}", worktree.display()))?;
        return Ok(CommandResult {
            status: output.status,
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        });
    }
    let status = command
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .with_context(|| format!("failed to run git in {}", worktree.display()))?;
    Ok(CommandResult {
        status,
        stdout: String::new(),
        stderr: String::new(),
    })
}

fn read(worktree: &Path, args: &[&str]) -> Result<Output> {
    let worktree = crate::util::simplify_path(worktree);
    Command::new("git")
        .arg("-C")
        .arg(&worktree)
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_PAGER", "cat")
        .output()
        .with_context(|| format!("failed to run git in {}", worktree.display()))
}

fn read_text(worktree: &Path, args: &[&str]) -> Result<String> {
    let output = read(worktree, args)?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        anyhow::bail!(
            "git {} failed in {}: {message}",
            args.join(" "),
            worktree.display()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string())
}
