use anyhow::{Result, anyhow, bail};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

pub(super) fn resolve(id: &str, bundle: Option<&str>) -> Result<PathBuf> {
    let key = format!("GRAZING_{}", id.to_uppercase());
    let override_value = std::env::var_os(&key)
        .map(strip_quotes)
        .filter(|value| !value.to_string_lossy().trim().is_empty());
    let path = std::env::var_os("PATH");
    let home = crate::util::home_dir().ok();
    resolve_from(
        id,
        &key,
        override_value.as_deref(),
        path.as_deref(),
        home.as_deref(),
        bundle,
    )
}

fn strip_quotes(value: OsString) -> OsString {
    let text = value.to_string_lossy();
    if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        OsString::from(&text[1..text.len() - 1])
    } else {
        value
    }
}

fn resolve_from(
    id: &str,
    key: &str,
    override_value: Option<&OsStr>,
    path_env: Option<&OsStr>,
    home: Option<&Path>,
    bundle: Option<&str>,
) -> Result<PathBuf> {
    if let Some(value) = override_value {
        let spec = Path::new(value);
        if spec.is_absolute() || spec.components().count() > 1 {
            if let Some(found) = direct(spec) {
                return Ok(found);
            }
            bail!("{key} is not executable: {}", spec.display());
        }
        if let Some(found) = search_path(spec.as_os_str(), path_env) {
            return Ok(found);
        }
        bail!("{key} was not found in PATH: {}", spec.display());
    }
    let name = OsStr::new(id);
    search(name, path_env, home, bundle)
        .ok_or_else(|| anyhow!("{id} was not found; install it or set {key}"))
}

fn direct(spec: &Path) -> Option<PathBuf> {
    let parent = spec.parent().unwrap_or_else(|| Path::new(""));
    let name = spec.file_name().unwrap_or(spec.as_os_str());
    for candidate in candidate_names(name, pathext().as_deref()) {
        let path = if parent.as_os_str().is_empty() {
            PathBuf::from(candidate)
        } else {
            parent.join(candidate)
        };
        if executable(&path) {
            return Some(absolute(path));
        }
    }
    None
}

fn search_path(name: &OsStr, path_env: Option<&OsStr>) -> Option<PathBuf> {
    let names = candidate_names(name, pathext().as_deref());
    for dir in path_env.map(std::env::split_paths).into_iter().flatten() {
        for name in &names {
            let candidate = dir.join(name);
            if executable(&candidate) {
                return Some(absolute(candidate));
            }
        }
    }
    None
}

fn search(
    name: &OsStr,
    path_env: Option<&OsStr>,
    home: Option<&Path>,
    bundle: Option<&str>,
) -> Option<PathBuf> {
    let names = candidate_names(name, pathext().as_deref());
    for dir in search_dirs(path_env, home, bundle) {
        for name in &names {
            let candidate = dir.join(name);
            if executable(&candidate) {
                return Some(absolute(candidate));
            }
        }
    }
    None
}

#[cfg(windows)]
fn pathext() -> Option<OsString> {
    Some(
        std::env::var_os("PATHEXT")
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| OsString::from(".COM;.EXE;.BAT;.CMD")),
    )
}

#[cfg(not(windows))]
fn pathext() -> Option<OsString> {
    None
}

fn candidate_names(name: &OsStr, pathext: Option<&OsStr>) -> Vec<OsString> {
    let Some(pathext) = pathext else {
        return vec![name.to_os_string()];
    };
    if Path::new(name).extension().is_some() {
        return vec![name.to_os_string()];
    }
    let mut names = vec![name.to_os_string()];
    for extension in pathext
        .to_string_lossy()
        .split(';')
        .map(str::trim)
        .filter(|extension| !extension.is_empty())
    {
        let extension = if extension.starts_with('.') {
            extension.to_string()
        } else {
            format!(".{extension}")
        };
        let mut candidate = name.to_os_string();
        candidate.push(&extension);
        if !names.contains(&candidate) {
            names.push(candidate);
        }
    }
    names
}

fn search_dirs(
    path_env: Option<&OsStr>,
    home: Option<&Path>,
    bundle: Option<&str>,
) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(path) = path_env {
        dirs.extend(std::env::split_paths(path));
    }
    if let Some(home) = home {
        dirs.push(home.join(".local/bin"));
        dirs.push(home.join("bin"));
        #[cfg(target_os = "macos")]
        if let Some(bundle) = bundle {
            dirs.push(bundle_dir(&home.join("Applications"), bundle));
        }
    }
    #[cfg(windows)]
    dirs.extend(windows_dirs(home, bundle));
    #[cfg(target_os = "macos")]
    {
        if let Some(bundle) = bundle {
            dirs.push(bundle_dir(Path::new("/Applications"), bundle));
        }
        dirs.push(PathBuf::from("/opt/homebrew/bin"));
        dirs.push(PathBuf::from("/usr/local/bin"));
    }
    #[cfg(all(not(target_os = "macos"), not(windows)))]
    {
        let _ = bundle;
    }
    #[cfg(target_os = "linux")]
    {
        dirs.push(PathBuf::from("/usr/local/bin"));
    }
    dirs
}

#[cfg(windows)]
fn windows_dirs(home: Option<&Path>, bundle: Option<&str>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let Some(bundle) = bundle else {
        return dirs;
    };
    let local = std::env::var_os("LOCALAPPDATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| home.map(|home| home.join("AppData").join("Local")));
    if let Some(local) = local {
        dirs.push(
            local
                .join("Programs")
                .join(bundle)
                .join("resources")
                .join("bin"),
        );
        dirs.push(local.join(bundle).join("resources").join("bin"));
    }
    if let Some(home) = home {
        dirs.push(home.join("AppData").join("Roaming").join("npm"));
    }
    for key in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(base) = std::env::var_os(key).filter(|value| !value.is_empty()) {
            dirs.push(
                PathBuf::from(base)
                    .join(bundle)
                    .join("resources")
                    .join("bin"),
            );
        }
    }
    dirs
}

#[cfg(target_os = "macos")]
fn bundle_dir(applications: &Path, bundle: &str) -> PathBuf {
    applications
        .join(format!("{bundle}.app"))
        .join("Contents/Resources/bin")
}

fn absolute(path: PathBuf) -> PathBuf {
    std::path::absolute(&path).unwrap_or(path)
}

#[cfg(unix)]
fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn executable(path: &Path) -> bool {
    path.is_file()
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use tempfile::TempDir;

    fn script(dir: &Path, relative: &str) -> PathBuf {
        let path = dir.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "#!/bin/sh\n").unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&path, permissions).unwrap();
        path
    }

    #[test]
    fn resolves_from_path() {
        let dir = TempDir::new().unwrap();
        let binary = script(dir.path(), "bin/orca");
        let path = OsString::from(dir.path().join("bin"));
        let found = resolve_from(
            "orca",
            "GRAZING_ORCA",
            None,
            Some(&path),
            None,
            Some("Orca"),
        )
        .unwrap();
        assert_eq!(found, absolute(binary));
    }

    #[test]
    fn expands_windows_extensions_when_missing() {
        let names = candidate_names(OsStr::new("orca"), Some(OsStr::new(".COM;.EXE;.CMD")));
        let names: Vec<String> = names
            .iter()
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["orca", "orca.COM", "orca.EXE", "orca.CMD"]);
    }

    #[test]
    fn keeps_explicit_windows_extensions() {
        let names = candidate_names(OsStr::new("orca.exe"), Some(OsStr::new(".EXE;.CMD")));
        assert_eq!(names, [OsString::from("orca.exe")]);
    }

    #[test]
    fn strips_quotes_from_override_values() {
        assert_eq!(
            strip_quotes(OsString::from("\"/Applications/Orca.app/bin/orca\"")),
            OsString::from("/Applications/Orca.app/bin/orca")
        );
        assert_eq!(strip_quotes(OsString::from("orca")), OsString::from("orca"));
    }

    #[test]
    fn resolves_from_home_bin_without_path() {
        let dir = TempDir::new().unwrap();
        let binary = script(dir.path(), ".local/bin/orca");
        let found = resolve_from(
            "orca",
            "GRAZING_ORCA",
            None,
            None,
            Some(dir.path()),
            Some("Orca"),
        )
        .unwrap();
        assert_eq!(found, absolute(binary));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn resolves_from_macos_app_bundle() {
        let dir = TempDir::new().unwrap();
        let binary = script(
            dir.path(),
            "Applications/Orca.app/Contents/Resources/bin/orca",
        );
        let found = resolve_from(
            "orca",
            "GRAZING_ORCA",
            None,
            None,
            Some(dir.path()),
            Some("Orca"),
        )
        .unwrap();
        assert_eq!(found, absolute(binary));
    }

    #[test]
    fn prefers_an_absolute_override() {
        let dir = TempDir::new().unwrap();
        let binary = script(dir.path(), "orca");
        let found = resolve_from(
            "orca",
            "GRAZING_ORCA",
            Some(binary.as_os_str()),
            None,
            None,
            Some("Orca"),
        )
        .unwrap();
        assert_eq!(found, absolute(binary));
    }

    #[test]
    fn rejects_an_invalid_absolute_override() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("bin");
        script(&path, "orca");
        let missing = dir.path().join("missing/orca");
        let path_env = OsString::from(path);
        let error = resolve_from(
            "orca",
            "GRAZING_ORCA",
            Some(missing.as_os_str()),
            Some(&path_env),
            None,
            Some("Orca"),
        )
        .unwrap_err();
        assert!(error.to_string().contains("GRAZING_ORCA is not executable"));
    }

    #[test]
    fn resolves_a_bare_override_from_path() {
        let dir = TempDir::new().unwrap();
        let binary = script(dir.path(), "bin/orca-alt");
        let path = OsString::from(dir.path().join("bin"));
        let found = resolve_from(
            "orca",
            "GRAZING_ORCA",
            Some(OsStr::new("orca-alt")),
            Some(&path),
            None,
            Some("Orca"),
        )
        .unwrap();
        assert_eq!(found, absolute(binary));
    }

    #[test]
    fn reports_the_override_when_missing() {
        let error = resolve_from(
            "orca",
            "GRAZING_ORCA",
            Some(OsStr::new("orca-alt")),
            None,
            None,
            Some("Orca"),
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("GRAZING_ORCA was not found in PATH: orca-alt")
        );
    }

    #[test]
    fn reports_a_missing_tool() {
        let error = resolve_from(
            "orca-missing",
            "GRAZING_ORCA",
            None,
            None,
            None,
            Some("Orca"),
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "orca-missing was not found; install it or set GRAZING_ORCA"
        );
    }
}
