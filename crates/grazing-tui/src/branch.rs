use anyhow::{Context, Result, bail};
use std::process::Command;

pub fn validate_basic(name: &str) -> Result<()> {
    if name.trim().is_empty() {
        bail!("workspace name cannot be empty");
    }
    if name.trim() != name {
        bail!("workspace name cannot start or end with whitespace");
    }
    if name == "." || name == ".." {
        bail!("workspace name cannot be {name}");
    }
    if name.starts_with('-') {
        bail!("workspace name cannot start with '-'");
    }
    if name.contains('/') || name.contains('\\') {
        bail!("workspace name cannot contain path separators");
    }
    if name.chars().any(char::is_control) {
        bail!("workspace name cannot contain control characters");
    }
    if name.contains("@{") {
        bail!("workspace name cannot contain '@{{'");
    }
    if name.ends_with('.') {
        bail!("workspace name cannot end with '.'");
    }
    if name.ends_with(".lock") {
        bail!("workspace name cannot end with '.lock'");
    }
    Ok(())
}

pub fn validate(name: &str) -> Result<()> {
    validate_basic(name)?;
    let output = Command::new("git")
        .args(["check-ref-format", "--branch", name])
        .output()
        .context("failed to run git")?;
    if !output.status.success() {
        bail!("invalid workspace name {name:?}: not a valid Git branch name");
    }
    Ok(())
}
