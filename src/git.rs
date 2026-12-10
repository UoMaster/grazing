use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub fn is_repo(path: &Path) -> bool {
    path.join(".git").exists()
}

fn run(dir: &Path, args: &[&str]) -> Result<Output> {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .with_context(|| format!("failed to run git in {}", dir.display()))
}

fn run_checked(dir: &Path, args: &[&str]) -> Result<String> {
    let output = run(dir, args)?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        if message.is_empty() {
            bail!("git {} failed in {}", args.join(" "), dir.display());
        }
        bail!(
            "git {} failed in {}: {message}",
            args.join(" "),
            dir.display()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string())
}

pub fn has_commits(path: &Path) -> bool {
    run(path, &["rev-parse", "--verify", "--quiet", "HEAD"])
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub fn current_branch(path: &Path) -> Option<String> {
    let output = run(path, &["symbolic-ref", "--quiet", "--short", "HEAD"]).ok()?;
    if !output.status.success() {
        return None;
    }
    let branch = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if branch.is_empty() {
        None
    } else {
        Some(branch)
    }
}

pub struct WorktreeInfo {
    pub branch: Option<String>,
    pub common_dir: PathBuf,
}

pub fn worktree_info(path: &Path) -> Result<WorktreeInfo> {
    let output = run_checked(
        path,
        &["rev-parse", "--abbrev-ref", "HEAD", "--git-common-dir"],
    )?;
    let mut lines = output.lines();
    let branch = lines.next().unwrap_or("").trim().to_string();
    let common = lines
        .next()
        .context("git did not report a common directory")?
        .trim();
    let common = PathBuf::from(common);
    let common_dir = if common.is_absolute() {
        common
    } else {
        path.join(common)
    };
    Ok(WorktreeInfo {
        branch: if branch.is_empty() || branch == "HEAD" {
            None
        } else {
            Some(branch)
        },
        common_dir: std::fs::canonicalize(&common_dir).unwrap_or(common_dir),
    })
}

pub fn change_count(path: &Path) -> usize {
    status_count(path).unwrap_or(0)
}

pub fn status_count(path: &Path) -> Result<usize> {
    run_checked(path, &["status", "--porcelain"])
        .map(|text| text.lines().filter(|line| !line.trim().is_empty()).count())
}

pub fn branches(path: &Path) -> Result<Vec<String>> {
    let output = run_checked(
        path,
        &[
            "for-each-ref",
            "--format=%(refname)",
            "refs/heads",
            "refs/remotes",
        ],
    )?;
    let mut locals = Vec::new();
    let mut remotes = Vec::new();
    for reference in output.lines() {
        if let Some(name) = reference.strip_prefix("refs/heads/") {
            locals.push(name.to_string());
        } else if let Some(name) = reference.strip_prefix("refs/remotes/")
            && !name.ends_with("/HEAD")
        {
            remotes.push(name.to_string());
        }
    }
    locals.sort();
    remotes.sort();
    locals.extend(remotes);
    Ok(locals)
}

pub fn create_worktree(project: &Path, dest: &Path, branch: &str, base: &str) -> Result<()> {
    let output = Command::new("git")
        .arg("-C")
        .arg(project)
        .args(["worktree", "add", "-b", branch])
        .arg(dest)
        .arg(base)
        .output()
        .with_context(|| format!("failed to run git worktree add for {}", project.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let status = output
            .status
            .code()
            .map(|code| code.to_string())
            .unwrap_or_else(|| "signal".to_string());
        bail!(
            "cannot create worktree {} for {}: git exited with status {}: {}",
            dest.display(),
            project.display(),
            status,
            stderr.trim()
        );
    }
    Ok(())
}

pub fn remove_worktree(project: &Path, dest: &Path) -> Result<()> {
    let output = Command::new("git")
        .arg("-C")
        .arg(project)
        .args(["worktree", "remove", "--force"])
        .arg(dest)
        .output()
        .with_context(|| {
            format!(
                "failed to run git worktree remove for {}",
                project.display()
            )
        })?;
    if !output.status.success() {
        bail!("cannot remove worktree {}", dest.display());
    }
    Ok(())
}

pub fn delete_branch(project: &Path, branch: &str) -> Result<()> {
    run_checked(project, &["branch", "-D", branch]).map(|_| ())
}

pub fn branch_exists(project: &Path, branch: &str) -> bool {
    run(
        project,
        &[
            "show-ref",
            "--verify",
            "--quiet",
            &format!("refs/heads/{branch}"),
        ],
    )
    .map(|output| output.status.success())
    .unwrap_or(false)
}

pub fn branch_worktree_paths(project: &Path, branch: &str) -> Result<Vec<PathBuf>> {
    let output = run_checked(project, &["worktree", "list", "--porcelain"])?;
    let target = format!("refs/heads/{branch}");
    let mut paths = Vec::new();
    let mut current: Option<PathBuf> = None;
    for line in output.lines() {
        if let Some(path) = line.strip_prefix("worktree ") {
            current = Some(PathBuf::from(path));
        } else if let Some(reference) = line.strip_prefix("branch ") {
            if reference == target
                && let Some(path) = current.take()
            {
                paths.push(path);
            }
        } else if line.trim().is_empty() {
            current = None;
        }
    }
    Ok(paths)
}

pub fn prune_worktrees(project: &Path) -> Result<()> {
    run_checked(project, &["worktree", "prune"]).map(|_| ())
}
