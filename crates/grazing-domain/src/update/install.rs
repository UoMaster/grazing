use super::{Release, user_agent};
#[cfg(not(windows))]
use crate::util;
use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub fn install(release: &Release) -> Result<PathBuf> {
    let target = target()?;
    let archive = archive_name(target);
    let archive_url = release.asset_url(&archive);
    let sums_url = release.asset_url("SHA256SUMS");
    let directory = TempDir::new()?;
    let archive_path = directory.path().join(&archive);
    let bytes = download(&archive_url, 120)?;
    fs::write(&archive_path, &bytes)
        .with_context(|| format!("cannot write {}", archive_path.display()))?;
    let sums = download_text(&sums_url, 30)?;
    let expected = checksum_for(&sums, &archive)
        .with_context(|| format!("SHA256SUMS does not list {archive}"))?;
    let actual = sha256_hex(&bytes);
    if !actual.eq_ignore_ascii_case(&expected) {
        bail!("checksum mismatch for {archive}");
    }
    extract(&archive_path, directory.path())?;
    let binary = directory.path().join(if cfg!(windows) {
        "grazing.exe"
    } else {
        "grazing"
    });
    if !binary.is_file() {
        bail!("release archive does not contain {}", binary.display());
    }
    replace_binary(&binary)
}

pub fn target() -> Result<&'static str> {
    let target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
        ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
        ("windows", "x86_64") => "x86_64-pc-windows-msvc",
        (os, arch) => bail!("unsupported platform {os} {arch}; install from GitHub Releases"),
    };
    Ok(target)
}

fn archive_name(target: &str) -> String {
    if cfg!(windows) {
        format!("grazing-{target}.zip")
    } else {
        format!("grazing-{target}.tar.gz")
    }
}

fn download(url: &str, timeout: u64) -> Result<Vec<u8>> {
    let agent = agent(timeout);
    let mut response = agent
        .get(url)
        .header("User-Agent", &user_agent())
        .call()
        .with_context(|| format!("cannot download {url}"))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        bail!("download failed with HTTP {status}: {url}");
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(256 * 1024 * 1024)
        .read_to_vec()
        .with_context(|| format!("cannot read {url}"))?;
    Ok(bytes)
}

fn download_text(url: &str, timeout: u64) -> Result<String> {
    let agent = agent(timeout);
    let mut response = agent
        .get(url)
        .header("User-Agent", &user_agent())
        .call()
        .with_context(|| format!("cannot download {url}"))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        bail!("download failed with HTTP {status}: {url}");
    }
    response
        .body_mut()
        .with_config()
        .limit(2 * 1024 * 1024)
        .read_to_string()
        .with_context(|| format!("cannot read {url}"))
}

fn agent(timeout: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout)))
        .http_status_as_error(false)
        .build()
        .into()
}

fn checksum_for(text: &str, name: &str) -> Option<String> {
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else { continue };
        let Some(file) = parts.next() else { continue };
        let file = file.trim_start_matches('*');
        if file == name {
            return Some(hash.to_string());
        }
    }
    None
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(output, "{byte:02x}");
    }
    output
}

fn extract(archive: &Path, directory: &Path) -> Result<()> {
    #[cfg(windows)]
    let status = {
        let escape = |path: &Path| path.display().to_string().replace('\'', "''");
        let script = format!(
            "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
            escape(archive),
            escape(directory)
        );
        Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .status()
            .context("cannot run PowerShell to extract the release archive")?
    };
    #[cfg(not(windows))]
    let status = Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(directory)
        .status()
        .context("cannot run tar to extract the release archive")?;
    if !status.success() {
        bail!("cannot extract {}", archive.display());
    }
    Ok(())
}

fn replace_binary(binary: &Path) -> Result<PathBuf> {
    let current = std::env::current_exe().context("cannot locate the grazing executable")?;
    let current = fs::canonicalize(&current).unwrap_or(current);
    let parent = current
        .parent()
        .context("cannot locate the install directory")?;
    let staged = parent.join(format!(".grazing-upgrade-{}.tmp", std::process::id()));
    fs::copy(binary, &staged).with_context(|| format!("cannot write {}", staged.display()))?;
    if let Ok(file) = std::fs::OpenOptions::new().write(true).open(&staged) {
        let _ = file.sync_all();
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&staged, fs::Permissions::from_mode(0o755))
            .with_context(|| format!("cannot make {} executable", staged.display()))?;
    }
    replace_running(&staged, &current).with_context(|| {
        let _ = fs::remove_file(&staged);
        format!("cannot replace {}", current.display())
    })?;
    Ok(current)
}

#[cfg(not(windows))]
fn replace_running(staged: &Path, current: &Path) -> std::io::Result<()> {
    util::replace_file(staged, current)
}

#[cfg(windows)]
fn replace_running(staged: &Path, current: &Path) -> std::io::Result<()> {
    let mut backup = current.as_os_str().to_os_string();
    backup.push(format!(".old.{}", std::process::id()));
    let backup = PathBuf::from(backup);
    if backup.exists() {
        let _ = fs::remove_file(&backup);
    }
    fs::rename(current, &backup)?;
    match fs::rename(staged, current) {
        Ok(()) => {
            let _ = fs::remove_file(&backup);
            Ok(())
        }
        Err(error) => {
            let _ = fs::rename(&backup, current);
            Err(error)
        }
    }
}

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Result<Self> {
        let base = std::env::temp_dir();
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = base.join(format!("grazing-upgrade-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&path).with_context(|| format!("cannot create {}", path.display()))?;
        Ok(Self { path })
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::{archive_name, checksum_for, sha256_hex, target};

    #[test]
    fn finds_a_checksum_in_sha256sums() {
        let sums = "abc  other.tar.gz\ndef  grazing-x.tar.gz\n";
        assert_eq!(
            checksum_for(sums, "grazing-x.tar.gz").as_deref(),
            Some("def")
        );
        assert_eq!(checksum_for(sums, "missing"), None);
    }

    #[test]
    fn hashes_bytes_and_names_archives() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let target = target().unwrap();
        assert!(archive_name(target).starts_with("grazing-"));
    }
}
