use super::Theme;
use super::palette::{THEME_NAMES, canonical_theme_name, from_name};
use ratatui::style::Color;
use serde::Deserialize;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use toml_edit::{DocumentMut, Item, Table};

pub const DEFAULT_THEME: &str = "grazing";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    Dark,
    Light,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ThemeConfig {
    pub name: Option<String>,
    pub auto_switch: bool,
    pub dark_name: Option<String>,
    pub light_name: Option<String>,
    pub custom: Option<CustomThemeColors>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct CustomThemeColors {
    #[serde(flatten)]
    pub base: Colors,
    pub light: Option<Colors>,
    pub dark: Option<Colors>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Colors {
    pub accent: Option<String>,
    pub panel_bg: Option<String>,
    pub sidebar_bg: Option<String>,
    pub active_row_bg: Option<String>,
    pub selection_bg: Option<String>,
    pub surface0: Option<String>,
    pub surface1: Option<String>,
    pub surface_dim: Option<String>,
    pub overlay0: Option<String>,
    pub overlay1: Option<String>,
    pub text: Option<String>,
    pub subtext0: Option<String>,
    pub mauve: Option<String>,
    pub green: Option<String>,
    pub yellow: Option<String>,
    pub red: Option<String>,
    pub blue: Option<String>,
    pub teal: Option<String>,
    pub peach: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct FileConfig {
    theme: ThemeConfig,
}

pub fn load() -> (ThemeConfig, Vec<String>) {
    match config_path() {
        Some(path) => load_from(&path),
        None => (ThemeConfig::default(), Vec::new()),
    }
}

pub fn load_from(path: &Path) -> (ThemeConfig, Vec<String>) {
    match fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            (ThemeConfig::default(), Vec::new())
        }
        Err(error) => (
            ThemeConfig::default(),
            vec![format!("cannot read {}: {error}", path.display())],
        ),
    }
}

pub fn save(name: &str) -> Result<(), String> {
    let path = config_path().ok_or_else(|| "cannot locate the home directory".to_string())?;
    save_to(&path, name)
}

pub fn save_to(path: &Path, name: &str) -> Result<(), String> {
    let mut doc = match fs::read_to_string(path) {
        Ok(text) => text
            .parse::<DocumentMut>()
            .map_err(|error| format!("cannot parse {}: {error}", path.display()))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => DocumentMut::new(),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    let table = doc.as_table_mut();
    if !table.contains_key("theme") {
        table.insert("theme", Item::Table(Table::new()));
    }
    let item = table
        .get_mut("theme")
        .ok_or_else(|| "cannot update [theme]".to_string())?;
    if let Some(theme) = item.as_table_mut() {
        theme.insert("name", name.into());
        theme.insert("auto_switch", false.into());
    } else if let Some(theme) = item.as_inline_table_mut() {
        theme.insert("name", name.into());
        theme.insert("auto_switch", false.into());
    } else {
        return Err("theme must be a table".to_string());
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(path, doc.to_string())
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

pub fn resolve(config: &ThemeConfig, appearance: Appearance) -> (Theme, String) {
    let (name, mode) = effective(config, appearance);
    (compose(config, &name, mode), name)
}

pub fn resolve_manual(config: &ThemeConfig, name: &str) -> (Theme, String) {
    let canonical = canonical_theme_name(name).unwrap_or(DEFAULT_THEME);
    (compose(config, canonical, None), canonical.to_string())
}

pub fn detect_appearance() -> Appearance {
    if let Ok(value) = env::var("GRAZING_APPEARANCE") {
        match value.trim().to_lowercase().as_str() {
            "light" => return Appearance::Light,
            "dark" => return Appearance::Dark,
            _ => {}
        }
    }
    if let Ok(value) = env::var("COLORFGBG")
        && let Some(last) = value.rsplit(';').next()
        && let Ok(index) = last.trim().parse::<u16>()
        && (index == 7 || index >= 9)
    {
        return Appearance::Light;
    }
    Appearance::Dark
}

pub fn parse_color(value: &str) -> Option<Color> {
    let value = value.trim().to_lowercase();
    match value.as_str() {
        "reset" | "default" | "none" | "transparent" => return Some(Color::Reset),
        _ => {}
    }
    if let Some(hex) = value.strip_prefix('#') {
        if hex.len() == 6 {
            if let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&hex[0..2], 16),
                u8::from_str_radix(&hex[2..4], 16),
                u8::from_str_radix(&hex[4..6], 16),
            ) {
                return Some(Color::Rgb(r, g, b));
            }
        } else if hex.len() == 3 {
            let digits = hex
                .chars()
                .map(|digit| digit.to_digit(16))
                .collect::<Option<Vec<_>>>()?;
            if digits.len() == 3 {
                return Some(Color::Rgb(
                    (digits[0] * 17) as u8,
                    (digits[1] * 17) as u8,
                    (digits[2] * 17) as u8,
                ));
            }
        }
        return None;
    }
    if let Some(inner) = value
        .strip_prefix("rgb(")
        .and_then(|value| value.strip_suffix(')'))
    {
        let parts = inner.split(',').map(str::trim).collect::<Vec<_>>();
        if parts.len() == 3
            && let (Ok(r), Ok(g), Ok(b)) = (
                parts[0].parse::<u8>(),
                parts[1].parse::<u8>(),
                parts[2].parse::<u8>(),
            )
        {
            return Some(Color::Rgb(r, g, b));
        }
        return None;
    }
    Some(match value.as_str() {
        "black" => Color::Black,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" | "purple" => Color::Magenta,
        "cyan" => Color::Cyan,
        "white" => Color::White,
        "gray" | "grey" => Color::Gray,
        "darkgray" | "darkgrey" => Color::DarkGray,
        "lightred" => Color::LightRed,
        "lightgreen" => Color::LightGreen,
        "lightyellow" => Color::LightYellow,
        "lightblue" => Color::LightBlue,
        "lightmagenta" => Color::LightMagenta,
        "lightcyan" => Color::LightCyan,
        _ => return None,
    })
}

fn parse(text: &str) -> (ThemeConfig, Vec<String>) {
    match toml_edit::de::from_str::<FileConfig>(text) {
        Ok(file) => {
            let mut diagnostics = Vec::new();
            for (field, value) in [
                ("theme.name", file.theme.name.as_deref()),
                ("theme.dark_name", file.theme.dark_name.as_deref()),
                ("theme.light_name", file.theme.light_name.as_deref()),
            ] {
                let Some(value) = value else {
                    continue;
                };
                if canonical_theme_name(value).is_none() {
                    diagnostics.push(format!(
                        "unknown theme name {field} = {value:?}; using {DEFAULT_THEME:?}; valid themes: {}",
                        THEME_NAMES.join(", ")
                    ));
                }
            }
            if let Some(custom) = &file.theme.custom {
                validate_colors(&custom.base, "theme.custom", &mut diagnostics);
                if let Some(light) = &custom.light {
                    validate_colors(light, "theme.custom.light", &mut diagnostics);
                }
                if let Some(dark) = &custom.dark {
                    validate_colors(dark, "theme.custom.dark", &mut diagnostics);
                }
            }
            (file.theme, diagnostics)
        }
        Err(error) => (
            ThemeConfig::default(),
            vec![format!("cannot parse config: {error}")],
        ),
    }
}

fn effective(config: &ThemeConfig, appearance: Appearance) -> (String, Option<&Colors>) {
    let manual = config
        .name
        .as_deref()
        .and_then(canonical_theme_name)
        .unwrap_or(DEFAULT_THEME);
    if !config.auto_switch {
        return (manual.to_string(), None);
    }
    let (dark, light) = siblings(manual);
    let mode = config.custom.as_ref().and_then(|custom| match appearance {
        Appearance::Dark => custom.dark.as_ref(),
        Appearance::Light => custom.light.as_ref(),
    });
    match appearance {
        Appearance::Dark => (
            config
                .dark_name
                .as_deref()
                .and_then(canonical_theme_name)
                .unwrap_or(dark)
                .to_string(),
            mode,
        ),
        Appearance::Light => (
            config
                .light_name
                .as_deref()
                .and_then(canonical_theme_name)
                .unwrap_or(light)
                .to_string(),
            mode,
        ),
    }
}

fn siblings(name: &str) -> (&'static str, &'static str) {
    match name {
        "catppuccin" | "catppuccin-latte" => ("catppuccin", "catppuccin-latte"),
        "tokyo-night" | "tokyo-night-day" => ("tokyo-night", "tokyo-night-day"),
        "gruvbox" | "gruvbox-light" => ("gruvbox", "gruvbox-light"),
        "one-dark" | "one-light" => ("one-dark", "one-light"),
        "solarized" | "solarized-light" => ("solarized", "solarized-light"),
        "kanagawa" | "kanagawa-lotus" => ("kanagawa", "kanagawa-lotus"),
        "rose-pine" | "rose-pine-dawn" => ("rose-pine", "rose-pine-dawn"),
        _ => (DEFAULT_THEME, DEFAULT_THEME),
    }
}

fn compose(config: &ThemeConfig, name: &str, mode: Option<&Colors>) -> Theme {
    let mut theme = from_name(name).unwrap_or_else(Theme::grazing);
    if let Some(custom) = &config.custom {
        apply_colors(&mut theme, &custom.base);
    }
    if let Some(mode) = mode {
        apply_colors(&mut theme, mode);
    }
    theme
}

fn validate_colors(colors: &Colors, prefix: &str, diagnostics: &mut Vec<String>) {
    macro_rules! check {
        ($($field:ident),* $(,)?) => {
            $(
                if let Some(value) = &colors.$field
                    && parse_color(value).is_none()
                {
                    diagnostics.push(format!(
                        "unknown color {}.{} = {value:?}",
                        prefix,
                        stringify!($field)
                    ));
                }
            )*
        };
    }
    check!(
        accent,
        panel_bg,
        sidebar_bg,
        active_row_bg,
        selection_bg,
        surface0,
        surface1,
        surface_dim,
        overlay0,
        overlay1,
        text,
        subtext0,
        mauve,
        green,
        yellow,
        red,
        blue,
        teal,
        peach,
    );
}

fn apply_colors(theme: &mut Theme, colors: &Colors) {
    macro_rules! apply {
        ($($field:ident),* $(,)?) => {
            $(
                if let Some(value) = &colors.$field
                    && let Some(color) = parse_color(value)
                {
                    theme.$field = color;
                }
            )*
        };
    }
    apply!(
        accent,
        panel_bg,
        sidebar_bg,
        active_row_bg,
        selection_bg,
        surface0,
        surface1,
        surface_dim,
        overlay0,
        overlay1,
        text,
        subtext0,
        mauve,
        green,
        yellow,
        red,
        blue,
        teal,
        peach,
    );
    if colors.accent.is_some() || colors.panel_bg.is_some() || colors.surface_dim.is_some() {
        theme.accent_fg = None;
    }
    if colors.panel_bg.is_some() {
        theme.bg = theme.panel_bg;
    }
}

fn config_path() -> Option<PathBuf> {
    if let Some(path) = env::var_os("GRAZING_CONFIG_PATH") {
        return Some(PathBuf::from(path));
    }
    home_dir().map(|home| home.join(".grazing").join("config.toml"))
}

fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests;
