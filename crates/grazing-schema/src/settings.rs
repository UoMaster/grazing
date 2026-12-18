use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Language {
    #[serde(rename = "en")]
    English,
    #[serde(rename = "zh-CN")]
    SimplifiedChinese,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::SimplifiedChinese => "zh-CN",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::SimplifiedChinese => "简体中文",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim().to_lowercase();
        if value.is_empty() {
            return None;
        }
        if value == "en"
            || value == "english"
            || value.starts_with("en-")
            || value.starts_with("en_")
        {
            return Some(Language::English);
        }
        if value == "zh"
            || value == "zh-cn"
            || value == "zh-hans"
            || value == "zh-sg"
            || value.starts_with("zh-")
            || value.starts_with("zh_")
            || value == "chinese"
            || value == "简体中文"
        {
            return Some(Language::SimplifiedChinese);
        }
        None
    }

    pub fn from_locale(locale: &str) -> Self {
        match Language::parse(locale) {
            Some(Language::SimplifiedChinese) => Language::SimplifiedChinese,
            _ => Language::English,
        }
    }

    pub fn system_default() -> Self {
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
        Language::English
    }

    pub fn next(self) -> Self {
        match self {
            Language::English => Language::SimplifiedChinese,
            Language::SimplifiedChinese => Language::English,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Settings {
    #[serde(default = "default_settings_version")]
    pub version: u32,
    #[serde(default)]
    pub language: Option<Language>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            version: 1,
            language: None,
        }
    }
}

fn default_settings_version() -> u32 {
    1
}

impl Settings {
    pub fn effective_language(&self) -> Language {
        self.language.unwrap_or_else(Language::system_default)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SettingsPayload {
    pub settings: Settings,
    pub effective_language: Language,
    #[serde(default)]
    pub warnings: Vec<String>,
}
