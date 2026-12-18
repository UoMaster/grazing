use crate::util;
use anyhow::{Context, Result};
use fs2::FileExt;
use grazing_schema::{Language, Settings, SettingsPayload};
use serde_json::{Map, Value};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const CURRENT_VERSION: u32 = 1;

static WRITE_LOCK: Mutex<()> = Mutex::new(());

pub fn path() -> Result<PathBuf> {
    Ok(util::home_dir()?.join(".grazing").join("settings.json"))
}

pub fn load() -> SettingsPayload {
    match path() {
        Ok(path) => load_from(&path),
        Err(error) => SettingsPayload {
            settings: Settings::default(),
            effective_language: system_language(),
            warnings: vec![format!("cannot locate settings: {error:#}")],
        },
    }
}

pub fn load_quiet() -> SettingsPayload {
    let mut payload = load();
    payload.warnings.clear();
    payload
}

pub fn load_from(path: &Path) -> SettingsPayload {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return SettingsPayload {
                settings: Settings::default(),
                effective_language: system_language(),
                warnings: Vec::new(),
            };
        }
        Err(error) => {
            return SettingsPayload {
                settings: Settings::default(),
                effective_language: system_language(),
                warnings: vec![format!("cannot read {}: {error}", path.display())],
            };
        }
    };
    parse_payload(&text, path)
}

fn parse_payload(text: &str, path: &Path) -> SettingsPayload {
    let value = match serde_json::from_str::<Value>(text) {
        Ok(value) => value,
        Err(error) => {
            return SettingsPayload {
                settings: Settings::default(),
                effective_language: system_language(),
                warnings: vec![format!(
                    "cannot parse {}: {error}; using default settings",
                    path.display()
                )],
            };
        }
    };
    let version = value
        .get("version")
        .and_then(Value::as_u64)
        .unwrap_or(u64::from(CURRENT_VERSION));
    if version > u64::from(CURRENT_VERSION) {
        return SettingsPayload {
            settings: Settings::default(),
            effective_language: system_language(),
            warnings: vec![format!(
                "settings {} uses version {}, but this grazing supports version {}; using defaults",
                path.display(),
                version,
                CURRENT_VERSION
            )],
        };
    }
    match serde_json::from_value::<Settings>(value) {
        Ok(mut settings) => {
            settings.version = CURRENT_VERSION;
            let effective_language = settings.language.unwrap_or_else(system_language);
            SettingsPayload {
                settings,
                effective_language,
                warnings: Vec::new(),
            }
        }
        Err(error) => SettingsPayload {
            settings: Settings::default(),
            effective_language: system_language(),
            warnings: vec![format!(
                "invalid settings in {}: {error}; using defaults",
                path.display()
            )],
        },
    }
}

pub fn system_language() -> Language {
    for key in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
        let Ok(value) = std::env::var(key) else {
            continue;
        };
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        if let Some(language) = Language::parse(value.split(':').next().unwrap_or(value)) {
            return language;
        }
    }
    if let Some(locale) = platform_locale()
        && let Some(language) = Language::parse(&locale)
    {
        return language;
    }
    Language::English
}

#[cfg(windows)]
fn platform_locale() -> Option<String> {
    let mut buffer = [0u16; 85];
    let length = unsafe {
        windows_sys::Win32::Globalization::GetUserDefaultLocaleName(
            buffer.as_mut_ptr(),
            buffer.len() as i32,
        )
    };
    if length <= 0 {
        return None;
    }
    let length = (length as usize).saturating_sub(1);
    Some(String::from_utf16_lossy(
        &buffer[..length.min(buffer.len())],
    ))
}

#[cfg(target_os = "macos")]
fn platform_locale() -> Option<String> {
    let output = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLocale"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn platform_locale() -> Option<String> {
    None
}

pub fn save_language(language: Option<Language>) -> Result<SettingsPayload> {
    let path = path()?;
    save_language_to(&path, language)
}

pub fn save_language_to(path: &Path, language: Option<Language>) -> Result<SettingsPayload> {
    let _local = WRITE_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    let _lock = lock_for(path)?;
    let mut object = match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(object))
                if object
                    .get("version")
                    .and_then(Value::as_u64)
                    .is_none_or(|version| version <= u64::from(CURRENT_VERSION)) =>
            {
                object
            }
            _ => Map::new(),
        },
        Err(_) => Map::new(),
    };
    object.insert("version".to_string(), Value::from(CURRENT_VERSION));
    match language {
        Some(language) => {
            object.insert("language".to_string(), Value::from(language.code()));
        }
        None => {
            object.remove("language");
        }
    }
    let mut text = serde_json::to_string_pretty(&Value::Object(object))?;
    text.push('\n');
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create directory {}", parent.display()))?;
    }
    let temp = path.with_file_name(format!(
        "{}.{}.tmp",
        path.file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "settings.json".to_string()),
        std::process::id()
    ));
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
    file.write_all(text.as_bytes())
        .with_context(|| format!("cannot write {}", temp.display()))?;
    file.sync_all()
        .with_context(|| format!("cannot write {}", temp.display()))?;
    drop(file);
    util::replace_file(&temp, path)
        .with_context(|| format!("cannot move settings to {}", path.display()))?;
    Ok(load_from(path))
}

fn lock_for(path: &Path) -> Result<File> {
    let lock_path = path.with_file_name("settings.lock");
    if let Some(parent) = lock_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create directory {}", parent.display()))?;
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&lock_path)
        .with_context(|| format!("cannot open {}", lock_path.display()))?;
    file.lock_exclusive()
        .with_context(|| format!("cannot lock {}", lock_path.display()))?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::{load_from, parse_payload, save_language_to, system_language};
    use grazing_schema::Language;
    use std::fs;
    use std::path::Path;
    use tempfile::TempDir;

    #[test]
    fn missing_file_uses_system_default() {
        let dir = TempDir::new().unwrap();
        let payload = load_from(&dir.path().join("settings.json"));
        assert!(payload.settings.language.is_none());
        assert!(payload.warnings.is_empty());
        assert_eq!(payload.effective_language, system_language());
    }

    #[test]
    fn corrupt_file_falls_back_with_a_warning() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, "{not json").unwrap();
        let payload = load_from(&path);
        assert!(payload.settings.language.is_none());
        assert!(!payload.warnings.is_empty());
    }

    #[test]
    fn rejects_unknown_language_and_future_versions() {
        let path = Path::new("settings.json");
        let payload = parse_payload(r#"{"version":1,"language":"fr"}"#, path);
        assert!(payload.settings.language.is_none());
        assert!(!payload.warnings.is_empty());
        let payload = parse_payload(r#"{"version":9,"language":"en"}"#, path);
        assert!(payload.settings.language.is_none());
        assert!(!payload.warnings.is_empty());
    }

    #[test]
    fn saves_language_and_preserves_unknown_keys() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, r#"{"version":1,"future":true}"#).unwrap();
        let payload = save_language_to(&path, Some(Language::SimplifiedChinese)).unwrap();
        assert_eq!(payload.settings.language, Some(Language::SimplifiedChinese));
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"future\": true"), "{text}");
        let payload = save_language_to(&path, None).unwrap();
        assert!(payload.settings.language.is_none());
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains("language"), "{text}");
    }

    #[test]
    fn concurrent_writes_leave_valid_settings() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("settings.json");
        let mut handles = Vec::new();
        for index in 0..8 {
            let path = path.clone();
            handles.push(std::thread::spawn(move || {
                let language = if index % 2 == 0 {
                    Some(Language::English)
                } else {
                    Some(Language::SimplifiedChinese)
                };
                save_language_to(&path, language).unwrap();
            }));
        }
        for handle in handles {
            handle.join().unwrap();
        }
        let payload = load_from(&path);
        assert!(payload.warnings.is_empty());
        assert!(payload.settings.language.is_some());
    }
}
