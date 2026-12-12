use anyhow::{Context, Result, bail};
use std::path::Path;
use std::process::Command;

pub fn add_all(path: &Path) -> Result<()> {
    run_checked(path, &["add", "-A"]).map(|_| ())
}

pub fn staged_files(path: &Path) -> Result<Vec<String>> {
    let text = run_read_checked(path, &["diff", "--cached", "--name-only"])?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect())
}

pub fn staged_diff(path: &Path) -> Result<String> {
    run_read_checked(path, &["diff", "--cached", "--no-color", "--no-ext-diff"])
}

pub fn commit(path: &Path, message: &str) -> Result<String> {
    run_checked(path, &["commit", "-m", message])?;
    run_read_checked(path, &["rev-parse", "--short", "HEAD"])
}

pub struct Capture {
    pub stdout: String,
    pub stderr: String,
}

pub fn run_capture(path: &Path, args: &[&str]) -> Result<Capture> {
    let path = crate::util::simplify_path(path);
    let output = Command::new("git")
        .arg("-C")
        .arg(&path)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .with_context(|| format!("failed to run git in {}", path.display()))?;
    let stdout = String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string();
    let stderr = String::from_utf8_lossy(&output.stderr)
        .trim_end()
        .to_string();
    if !output.status.success() {
        let message = if stderr.is_empty() {
            format!("git {} failed in {}", args.join(" "), path.display())
        } else {
            format!(
                "git {} failed in {}: {}",
                args.join(" "),
                path.display(),
                stderr
            )
        };
        bail!("{message}");
    }
    Ok(Capture { stdout, stderr })
}

fn run_checked(path: &Path, args: &[&str]) -> Result<String> {
    let path = crate::util::simplify_path(path);
    let output = Command::new("git")
        .arg("-C")
        .arg(&path)
        .args(args)
        .output()
        .with_context(|| format!("failed to run git in {}", path.display()))?;
    checked(output, &path, &args.join(" "))
}

fn run_read_checked(path: &Path, args: &[&str]) -> Result<String> {
    let path = crate::util::simplify_path(path);
    let output = Command::new("git")
        .arg("-C")
        .arg(&path)
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_PAGER", "cat")
        .output()
        .with_context(|| format!("failed to run git in {}", path.display()))?;
    checked(output, &path, &args.join(" "))
}

fn checked(output: std::process::Output, path: &Path, command: &str) -> Result<String> {
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        if message.is_empty() {
            bail!("git {command} failed in {}", path.display());
        }
        bail!("git {command} failed in {}: {message}", path.display());
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string())
}
