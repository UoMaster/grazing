use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

pub fn home_dir() -> Result<PathBuf> {
    #[cfg(windows)]
    {
        env_path("USERPROFILE")
            .or_else(home_drive_path)
            .or_else(|| env_path("HOME"))
            .context("cannot determine the home directory")
    }
    #[cfg(not(windows))]
    {
        env_path("HOME").context("cannot determine the home directory")
    }
}

pub fn workspace_root() -> Result<PathBuf> {
    Ok(home_dir()?.join(".grazing").join("workspace"))
}

pub fn registry_path() -> Result<PathBuf> {
    Ok(home_dir()?.join(".grazing").join("workspace.json"))
}

pub fn ensure_absolute_dir(path: &Path) -> Result<PathBuf> {
    let absolute =
        canonical(path).with_context(|| format!("cannot open directory {}", path.display()))?;
    if !absolute.is_dir() {
        bail!("{} is not a directory", absolute.display());
    }
    Ok(absolute)
}

pub fn canonical(path: &Path) -> std::io::Result<PathBuf> {
    std::fs::canonicalize(path).map(|path| simplify_path(&path))
}

pub fn simplify_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    if let Some(standard) = standard_windows_path(path) {
        return standard;
    }
    path.to_path_buf()
}

pub fn replace_file(source: &Path, destination: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::{
            MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
        };

        let source = source
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let destination = destination
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let moved = unsafe {
            MoveFileExW(
                source.as_ptr(),
                destination.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };
        if moved == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        std::fs::rename(source, destination)
    }
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
}

#[cfg(windows)]
fn home_drive_path() -> Option<PathBuf> {
    let drive = std::env::var_os("HOMEDRIVE").filter(|value| !value.is_empty())?;
    let path = std::env::var_os("HOMEPATH").filter(|value| !value.is_empty())?;
    let mut home = PathBuf::from(drive);
    home.push(path);
    Some(home)
}

#[cfg(windows)]
fn standard_windows_path(path: &Path) -> Option<PathBuf> {
    use std::path::{Component, Prefix};

    let mut components = path.components();
    let Component::Prefix(prefix) = components.next()? else {
        return None;
    };
    let mut candidate = match prefix.kind() {
        Prefix::VerbatimDisk(drive) => PathBuf::from(format!("{}:", char::from(drive))),
        Prefix::VerbatimUNC(server, share) => {
            let mut candidate = PathBuf::from(r"\\");
            candidate.push(server);
            candidate.push(share);
            candidate
        }
        _ => return None,
    };
    candidate.push(components.as_path());
    Some(candidate)
}

pub fn display_path(path: &Path) -> String {
    if let Ok(home) = home_dir()
        && let Ok(relative) = path.strip_prefix(&home)
    {
        if relative.as_os_str().is_empty() {
            return "~".to_string();
        }
        return format!("~{}{}", std::path::MAIN_SEPARATOR, relative.display());
    }
    path.display().to_string()
}

#[cfg(all(test, windows))]
mod tests {
    use super::standard_windows_path;
    use std::path::Path;

    #[test]
    fn strips_verbatim_disk_paths() {
        assert_eq!(
            standard_windows_path(Path::new(r"\\?\C:\Users\demo\repo")).unwrap(),
            Path::new(r"C:\Users\demo\repo")
        );
    }

    #[test]
    fn strips_verbatim_unc_paths() {
        assert_eq!(
            standard_windows_path(Path::new(r"\\?\UNC\server\share\repo")).unwrap(),
            Path::new(r"\\server\share\repo")
        );
    }
}
