use anyhow::{Context, Result};
use grazing_schema::{
    RuntimeActiveWorkspace, RuntimePhase, RuntimeServiceStatus, RuntimeVerifyStatus,
    RuntimeWorkspaceRef,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const STORE_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoredActive {
    pub workspace_id: String,
    pub name: String,
    pub reference: String,
    pub path: String,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
    #[serde(default)]
    pub repos: BTreeMap<String, String>,
}

impl StoredActive {
    pub fn to_wire(&self) -> RuntimeActiveWorkspace {
        RuntimeActiveWorkspace {
            workspace_id: self.workspace_id.clone(),
            name: self.name.clone(),
            reference: self.reference.clone(),
            path: self.path.clone(),
            params: self.params.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoredProject {
    #[serde(default = "default_phase")]
    pub phase: RuntimePhase,
    #[serde(default)]
    pub active: Option<StoredActive>,
    #[serde(default)]
    pub pending: Option<RuntimeWorkspaceRef>,
    #[serde(default)]
    pub services: Vec<RuntimeServiceStatus>,
    #[serde(default)]
    pub verify: Option<RuntimeVerifyStatus>,
    #[serde(default)]
    pub switched_at: Option<u64>,
    #[serde(default)]
    pub last_error: Option<String>,
    #[serde(default)]
    pub workspaces: BTreeMap<String, BTreeMap<String, String>>,
    #[serde(default)]
    pub checked_at: Option<u64>,
}

impl Default for StoredProject {
    fn default() -> Self {
        Self {
            phase: RuntimePhase::Stopped,
            active: None,
            pending: None,
            services: Vec::new(),
            verify: None,
            switched_at: None,
            last_error: None,
            workspaces: BTreeMap::new(),
            checked_at: None,
        }
    }
}

fn default_phase() -> RuntimePhase {
    RuntimePhase::Stopped
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoreFile {
    pub version: u32,
    #[serde(default)]
    pub projects: BTreeMap<String, StoredProject>,
}

impl Default for StoreFile {
    fn default() -> Self {
        Self {
            version: STORE_VERSION,
            projects: BTreeMap::new(),
        }
    }
}

pub fn store_path() -> Result<PathBuf> {
    Ok(home_dir()?.join(".grazing").join("runtime.json"))
}

pub fn load(path: &Path) -> StoreFile {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return StoreFile::default(),
        Err(_) => return StoreFile::default(),
    };
    match serde_json::from_str::<StoreFile>(&text) {
        Ok(mut store) => {
            store.version = STORE_VERSION;
            store
        }
        Err(_) => {
            let backup = path.with_file_name(format!("runtime.corrupt-{}.json", super::now_secs()));
            let _ = std::fs::rename(path, backup);
            StoreFile::default()
        }
    }
}

pub fn save(path: &Path, store: &StoreFile) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("cannot create directory {}", parent.display()))?;
    }
    let mut text = serde_json::to_string_pretty(store)?;
    text.push('\n');
    let temp = path.with_file_name(format!("runtime.json.{}.tmp", std::process::id()));
    std::fs::write(&temp, text).with_context(|| format!("cannot write {}", temp.display()))?;
    if std::fs::rename(&temp, path).is_err() {
        let _ = std::fs::remove_file(path);
        std::fs::rename(&temp, path)
            .with_context(|| format!("cannot move runtime state to {}", path.display()))?;
    }
    Ok(())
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
