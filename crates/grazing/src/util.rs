use anyhow::{Context, Result, bail};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};

pub fn is_interactive() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

pub fn home_dir() -> Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .filter(|path| !path.as_os_str().is_empty())
        })
        .context("cannot determine the home directory")
}

pub fn workspace_root() -> Result<PathBuf> {
    Ok(home_dir()?.join(".grazing").join("workspace"))
}

pub fn registry_path() -> Result<PathBuf> {
    Ok(home_dir()?.join(".grazing").join("workspace.json"))
}

pub fn ensure_absolute_dir(path: &Path) -> Result<PathBuf> {
    let absolute = std::fs::canonicalize(path)
        .with_context(|| format!("cannot open directory {}", path.display()))?;
    if !absolute.is_dir() {
        bail!("{} is not a directory", absolute.display());
    }
    Ok(absolute)
}

pub fn display_path(path: &Path) -> String {
    if let Ok(home) = home_dir()
        && let Ok(relative) = path.strip_prefix(&home)
    {
        if relative.as_os_str().is_empty() {
            return "~".to_string();
        }
        return format!("~/{}", relative.display());
    }
    path.display().to_string()
}
