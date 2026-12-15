use anyhow::{Context, Result, bail};
use fs2::FileExt;
use grazing_schema::Registration;
use rand::RngCore;
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::Write as _;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Lock {
    file: File,
}

impl Lock {
    pub fn acquire() -> Result<Self> {
        let path = lock_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("cannot create directory {}", parent.display()))?;
        }
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&path)
            .with_context(|| format!("cannot open {}", path.display()))?;
        if file.try_lock_exclusive().is_err() {
            bail!("another grazing core is already running");
        }
        Ok(Self { file })
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

pub fn registration_path() -> Result<PathBuf> {
    Ok(home_dir()?.join(".grazing").join("service.json"))
}

fn lock_path() -> Result<PathBuf> {
    Ok(home_dir()?.join(".grazing").join("service.lock"))
}

fn home_dir() -> Result<PathBuf> {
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

pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let mut token = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(token, "{byte:02x}");
    }
    token
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

pub fn advertise_url(address: SocketAddr) -> String {
    let ip = if address.ip().is_unspecified() {
        "127.0.0.1".to_string()
    } else {
        address.ip().to_string()
    };
    if ip.contains(':') {
        format!("http://[{ip}]:{}", address.port())
    } else {
        format!("http://{ip}:{}", address.port())
    }
}

pub fn write(path: &Path, registration: &Registration) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create directory {}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(registration)?;
    let temp = path.with_file_name(format!("service.json.{}.tmp", std::process::id()));
    let mut options = OpenOptions::new();
    options.create(true).truncate(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&temp)
        .with_context(|| format!("cannot write {}", temp.display()))?;
    file.write_all(text.as_bytes())?;
    file.write_all(b"\n")?;
    file.sync_all()?;
    drop(file);
    replace_file(&temp, path)
        .with_context(|| format!("cannot move {} to {}", temp.display(), path.display()))?;
    Ok(())
}

fn replace_file(source: &Path, destination: &Path) -> std::io::Result<()> {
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
        fs::rename(source, destination)
    }
}

pub fn read(path: &Path) -> Result<Option<Registration>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error).with_context(|| format!("cannot read {}", path.display()));
        }
    };
    let registration =
        serde_json::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))?;
    Ok(Some(registration))
}

pub fn remove_if_ours(path: &Path, registration: &Registration) {
    let Ok(Some(current)) = read(path) else {
        return;
    };
    if current.pid == registration.pid
        && current.url == registration.url
        && current.token == registration.token
    {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_is_long_hex() {
        let token = new_token();
        assert_eq!(token.len(), 64);
        assert!(token.chars().all(|character| character.is_ascii_hexdigit()));
    }

    #[test]
    fn registration_round_trip() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("service.json");
        let registration = Registration {
            version: env!("CARGO_PKG_VERSION").to_string(),
            url: "http://127.0.0.1:47821".to_string(),
            pid: 42,
            token: "abc".to_string(),
            started_at: 7,
            executable: Some("/tmp/grazing".to_string()),
        };
        write(&path, &registration).unwrap();
        assert_eq!(read(&path).unwrap(), Some(registration.clone()));
        remove_if_ours(&path, &registration);
        assert_eq!(read(&path).unwrap(), None);
    }

    #[test]
    fn advertise_uses_loopback_for_wildcard() {
        let address = "0.0.0.0:47821".parse::<SocketAddr>().unwrap();
        assert_eq!(advertise_url(address), "http://127.0.0.1:47821");
    }
}
