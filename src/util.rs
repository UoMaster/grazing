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

pub fn ensure_absolute_dir(path: &Path) -> Result<PathBuf> {
    let absolute = std::fs::canonicalize(path)
        .with_context(|| format!("cannot open directory {}", path.display()))?;
    if !absolute.is_dir() {
        bail!("{} is not a directory", absolute.display());
    }
    Ok(absolute)
}
