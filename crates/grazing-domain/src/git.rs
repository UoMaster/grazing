use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod base;
mod diff;
pub use base::*;
pub use diff::*;

pub fn is_repo(path: &Path) -> bool {
    path.join(".git").exists()
}

fn run(dir: &Path, args: &[&str]) -> Result<Output> {
    let dir = crate::util::simplify_path(dir);
    Command::new("git")
        .arg("-C")
        .arg(&dir)
        .args(args)
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .output()
        .with_context(|| format!("failed to run git in {}", dir.display()))
}

fn run_checked(dir: &Path, args: &[&str]) -> Result<String> {
    checked_text(run(dir, args)?, dir, &args.join(" "))
}

fn run_read(dir: &Path, args: &[&str]) -> Result<Output> {
    let dir = crate::util::simplify_path(dir);
    Command::new("git")
        .arg("-C")
        .arg(&dir)
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_PAGER", "cat")
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .output()
        .with_context(|| format!("failed to run git in {}", dir.display()))
}

fn run_read_checked(dir: &Path, args: &[&str]) -> Result<String> {
    checked_text(run_read(dir, args)?, dir, &args.join(" "))
}

fn checked_text(output: Output, dir: &Path, command: &str) -> Result<String> {
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        if message.is_empty() {
            bail!("git {command} failed in {}", dir.display());
        }
        bail!("git {command} failed in {}: {message}", dir.display());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text.strip_suffix('\n').unwrap_or(&text).to_string())
}

pub fn has_commits(path: &Path) -> bool {
    run(path, &["rev-parse", "--verify", "--quiet", "HEAD"])
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub fn merge_base(path: &Path, base: &str) -> Result<String> {
    let dir = crate::util::simplify_path(path);
    let output = run_read(&dir, &["merge-base", base, "HEAD"])?;
    if output.status.success() {
        let hash = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !hash.is_empty() {
            return Ok(hash);
        }
    }
    let verify = run_read(
        &dir,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{base}^{{commit}}"),
        ],
    )?;
    if !verify.status.success() || String::from_utf8_lossy(&verify.stdout).trim().is_empty() {
        bail!("base branch {base} not found in {}", dir.display());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let message = stderr.trim();
    if message.is_empty() {
        bail!(
            "no common ancestor between {base} and HEAD in {}",
            dir.display()
        );
    }
    bail!(
        "cannot find merge base between {base} and HEAD in {}: {message}",
        dir.display()
    );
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
        common_dir: crate::util::canonical(&common_dir)
            .unwrap_or_else(|_| crate::util::simplify_path(&common_dir)),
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
    let project = crate::util::simplify_path(project);
    let dest = crate::util::simplify_path(dest);
    let output = Command::new("git")
        .arg("-C")
        .arg(&project)
        .args(["worktree", "add", "-b", branch])
        .arg(&dest)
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
    let project = crate::util::simplify_path(project);
    let dest = crate::util::simplify_path(dest);
    let output = Command::new("git")
        .arg("-C")
        .arg(&project)
        .args(["worktree", "remove", "--force"])
        .arg(&dest)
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

pub struct CommitInfo {
    pub hash: String,
    pub timestamp: u64,
    pub subject: String,
}

pub struct Divergence {
    pub ahead: usize,
    pub behind: usize,
}

pub fn status_porcelain_v2(path: &Path) -> Result<String> {
    run_read_checked(
        path,
        &[
            "status",
            "--porcelain=v2",
            "--branch",
            "--untracked-files=normal",
        ],
    )
}

pub fn last_commit(path: &Path) -> Result<Option<CommitInfo>> {
    let output = run_read(path, &["log", "-1", "--format=%h%x00%ct%x00%s", "HEAD"])?;
    if !output.status.success() {
        return Ok(None);
    }
    Ok(parse_commit(&String::from_utf8_lossy(&output.stdout)))
}

pub fn divergence(path: &Path, base: &str) -> Result<Divergence> {
    let text = run_read_checked(
        path,
        &[
            "rev-list",
            "--left-right",
            "--count",
            &format!("{base}...HEAD"),
        ],
    )?;
    Ok(parse_divergence(&text))
}

pub fn unpushed_count(path: &Path) -> Result<usize> {
    unpushed_count_ref(path, "HEAD")
}

pub fn unpushed_count_ref(path: &Path, reference: &str) -> Result<usize> {
    unpushed_count_excluding(path, reference, None)
}

pub fn unpushed_count_excluding(path: &Path, reference: &str, base: Option<&str>) -> Result<usize> {
    if remotes(path)?.is_empty() {
        return Ok(0);
    }
    let mut args = vec!["rev-list", "--count", reference, "--not", "--remotes"];
    if let Some(base) = base {
        args.push(base);
    }
    let text = run_read_checked(path, &args)?;
    Ok(text.trim().parse().unwrap_or(0))
}

pub fn unmerged_count(path: &Path, base: &str, reference: &str) -> Result<usize> {
    let text = run_read_checked(
        path,
        &["rev-list", "--count", &format!("{base}..{reference}")],
    )?;
    Ok(text.trim().parse().unwrap_or(0))
}

pub fn remotes(path: &Path) -> Result<Vec<String>> {
    let text = run_read_checked(path, &["remote"])?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect())
}

pub fn upstream(path: &Path) -> Option<String> {
    let output = run_read(
        path,
        &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"],
    )
    .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}

pub fn fetch(path: &Path, remote: &str) -> Result<()> {
    let path = crate::util::simplify_path(path);
    let output = Command::new("git")
        .arg("-C")
        .arg(&path)
        .args(["fetch", "--quiet", remote])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .output()
        .with_context(|| format!("failed to run git fetch in {}", path.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        if message.is_empty() {
            bail!("git fetch {remote} failed in {}", path.display());
        }
        bail!("git fetch {remote} failed in {}: {message}", path.display());
    }
    Ok(())
}

fn parse_commit(text: &str) -> Option<CommitInfo> {
    let mut fields = text.trim_end().split('\0');
    let hash = fields.next().unwrap_or("").to_string();
    if hash.is_empty() {
        return None;
    }
    let timestamp = fields
        .next()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let subject = fields.next().unwrap_or("").to_string();
    Some(CommitInfo {
        hash,
        timestamp,
        subject,
    })
}

fn parse_divergence(text: &str) -> Divergence {
    let mut parts = text.split_whitespace();
    let behind = parts
        .next()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let ahead = parts
        .next()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    Divergence { ahead, behind }
}

#[cfg(test)]
mod tests {
    use super::{parse_commit, parse_divergence};

    #[test]
    fn parses_divergence_counts() {
        let divergence = parse_divergence("2\t5\n");
        assert_eq!(divergence.behind, 2);
        assert_eq!(divergence.ahead, 5);
    }

    #[test]
    fn parses_latest_commit() {
        let commit = parse_commit("abc1234\u{0}1700000000\u{0}add passkey login\n").unwrap();
        assert_eq!(commit.hash, "abc1234");
        assert_eq!(commit.timestamp, 1_700_000_000);
        assert_eq!(commit.subject, "add passkey login");
    }
}
