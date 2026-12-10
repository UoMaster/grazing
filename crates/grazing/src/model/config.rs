use crate::util;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const DEFAULT_BASE_URL: &str = "https://api.deepseek.com";
pub const DEFAULT_MODEL: &str = "deepseek-flash";
const CURRENT_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub active: Option<String>,
    #[serde(default)]
    pub providers: Vec<Provider>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Provider {
    pub id: String,
    pub api_key: String,
    pub model: String,
    #[serde(default)]
    pub base_url: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            version: CURRENT_VERSION,
            active: None,
            providers: Vec::new(),
        }
    }
}

impl Config {
    pub fn provider(&self) -> Option<&Provider> {
        self.active
            .as_deref()
            .and_then(|id| self.provider_by_id(id))
            .or_else(|| self.providers.first())
    }

    pub fn provider_by_id(&self, id: &str) -> Option<&Provider> {
        self.providers.iter().find(|provider| provider.id == id)
    }

    pub fn upsert(&mut self, provider: Provider) {
        self.active = Some(provider.id.clone());
        match self
            .providers
            .iter_mut()
            .find(|existing| existing.id == provider.id)
        {
            Some(existing) => *existing = provider,
            None => self.providers.push(provider),
        }
        self.providers.sort_by(|left, right| left.id.cmp(&right.id));
        self.version = CURRENT_VERSION;
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.providers.len();
        self.providers.retain(|provider| provider.id != id);
        let removed = self.providers.len() != before;
        if removed && self.active.as_deref() == Some(id) {
            self.active = self.providers.first().map(|provider| provider.id.clone());
        }
        removed
    }
}

impl Provider {
    pub fn endpoint(&self) -> &str {
        if self.base_url.trim().is_empty() {
            DEFAULT_BASE_URL
        } else {
            self.base_url.trim().trim_end_matches('/')
        }
    }
}

pub fn path() -> Result<PathBuf> {
    Ok(util::home_dir()?.join(".grazing").join("model.config.json"))
}

pub fn load() -> Result<Option<Config>> {
    let path = path()?;
    if !path.is_file() {
        return Ok(None);
    }
    let text =
        fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
    let config: Config =
        serde_json::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))?;
    if config.version > CURRENT_VERSION {
        bail!(
            "model config {} uses version {}, but this grazing supports version {}",
            path.display(),
            config.version,
            CURRENT_VERSION
        );
    }
    Ok(Some(config))
}

pub fn save(config: &Config) -> Result<PathBuf> {
    let path = path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create directory {}", parent.display()))?;
    }
    let temp = path.with_file_name("model.config.json.tmp");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&temp)
        .with_context(|| format!("cannot write {}", temp.display()))?;
    let mut text = serde_json::to_string_pretty(config)?;
    text.push('\n');
    file.write_all(text.as_bytes())
        .with_context(|| format!("cannot write {}", temp.display()))?;
    file.sync_all()
        .with_context(|| format!("cannot write {}", temp.display()))?;
    drop(file);
    if fs::rename(&temp, &path).is_err() {
        if path.exists() {
            fs::remove_file(&path).with_context(|| format!("cannot replace {}", path.display()))?;
        }
        fs::rename(&temp, &path)
            .with_context(|| format!("cannot move config to {}", path.display()))?;
    }
    set_private(&path)?;
    Ok(path)
}

pub fn remove_file() -> Result<()> {
    let path = path()?;
    if path.exists() {
        fs::remove_file(&path).with_context(|| format!("cannot remove {}", path.display()))?;
    }
    Ok(())
}

fn default_version() -> u32 {
    CURRENT_VERSION
}

#[cfg(unix)]
fn set_private(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .with_context(|| format!("cannot secure {}", path.display()))
}

#[cfg(not(unix))]
fn set_private(_path: &Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Config, Provider};

    fn provider(id: &str, model: &str) -> Provider {
        Provider {
            id: id.to_string(),
            api_key: "sk-test".to_string(),
            model: model.to_string(),
            base_url: String::new(),
        }
    }

    #[test]
    fn replaces_and_removes_providers() {
        let mut config = Config::default();
        config.upsert(provider("deepseek", "deepseek-flash"));
        config.upsert(provider("deepseek", "deepseek-v4-pro"));
        assert_eq!(config.providers.len(), 1);
        assert_eq!(config.provider().unwrap().model, "deepseek-v4-pro");
        assert!(config.remove("deepseek"));
        assert!(config.providers.is_empty());
        assert!(config.active.is_none());
    }

    #[test]
    fn falls_back_to_the_first_provider() {
        let mut config = Config::default();
        config
            .providers
            .push(provider("deepseek", "deepseek-flash"));
        assert_eq!(config.provider().unwrap().id, "deepseek");
    }
}
