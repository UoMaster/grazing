use crate::i18n::{self, Language};
use anyhow::{Context, Result, bail};
use std::process::Command;

pub fn validate_basic(name: &str, lang: Language) -> Result<()> {
    if name.trim().is_empty() {
        bail!("{}", i18n::t(lang, "Workspace name cannot be empty"));
    }
    if name.trim() != name {
        bail!(
            "{}",
            i18n::t(lang, "Workspace name cannot start or end with whitespace")
        );
    }
    if name == "." || name == ".." {
        bail!(
            "{}",
            i18n::tr(lang, "Workspace name cannot be {name}", &[("name", name)])
        );
    }
    if name.starts_with('-') {
        bail!("{}", i18n::t(lang, "Workspace name cannot start with '-'"));
    }
    if name.contains('/') || name.contains('\\') {
        bail!(
            "{}",
            i18n::t(lang, "Workspace name cannot contain path separators")
        );
    }
    if name.chars().any(char::is_control) {
        bail!(
            "{}",
            i18n::t(lang, "Workspace name cannot contain control characters")
        );
    }
    if name.contains("@{") {
        bail!("{}", i18n::t(lang, "Workspace name cannot contain '@{'"));
    }
    if name.ends_with('.') {
        bail!("{}", i18n::t(lang, "Workspace name cannot end with '.'"));
    }
    if name.ends_with(".lock") {
        bail!(
            "{}",
            i18n::t(lang, "Workspace name cannot end with '.lock'")
        );
    }
    Ok(())
}

pub fn validate(name: &str, lang: Language) -> Result<()> {
    validate_basic(name, lang)?;
    let output = Command::new("git")
        .args(["check-ref-format", "--branch", name])
        .output()
        .context("failed to run git")?;
    if !output.status.success() {
        bail!(
            "{}",
            i18n::tr(
                lang,
                "Invalid workspace name {name}: not a valid Git branch name",
                &[("name", name)]
            )
        );
    }
    Ok(())
}
