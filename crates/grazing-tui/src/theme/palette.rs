use super::Theme;
use ratatui::style::Color;

mod dark;
mod light;

pub const THEME_NAMES: &[&str] = &[
    "grazing",
    "catppuccin",
    "catppuccin-latte",
    "terminal",
    "tokyo-night",
    "tokyo-night-day",
    "dracula",
    "nord",
    "gruvbox",
    "gruvbox-light",
    "one-dark",
    "one-light",
    "solarized",
    "solarized-light",
    "kanagawa",
    "kanagawa-lotus",
    "rose-pine",
    "rose-pine-dawn",
    "vesper",
];

pub fn canonical_theme_name(name: &str) -> Option<&'static str> {
    match name.to_lowercase().replace([' ', '_'], "-").as_str() {
        "grazing" => Some("grazing"),
        "catppuccin" | "catppuccin-mocha" => Some("catppuccin"),
        "catppuccin-latte" | "latte" | "light" => Some("catppuccin-latte"),
        "terminal" => Some("terminal"),
        "tokyo-night" | "tokyonight" => Some("tokyo-night"),
        "tokyo-night-day" | "tokyo-day" | "tokyonight-day" => Some("tokyo-night-day"),
        "dracula" => Some("dracula"),
        "nord" => Some("nord"),
        "gruvbox" | "gruvbox-dark" => Some("gruvbox"),
        "gruvbox-light" => Some("gruvbox-light"),
        "one-dark" | "onedark" => Some("one-dark"),
        "one-light" | "onelight" => Some("one-light"),
        "solarized" | "solarized-dark" => Some("solarized"),
        "solarized-light" => Some("solarized-light"),
        "kanagawa" => Some("kanagawa"),
        "kanagawa-lotus" | "lotus" => Some("kanagawa-lotus"),
        "rose-pine" | "rosepine" => Some("rose-pine"),
        "rose-pine-dawn" | "rosepine-dawn" | "dawn" => Some("rose-pine-dawn"),
        "vesper" => Some("vesper"),
        _ => None,
    }
}

pub(super) fn from_name(name: &str) -> Option<Theme> {
    match canonical_theme_name(name)? {
        "grazing" => Some(grazing()),
        "catppuccin" => Some(dark::catppuccin()),
        "catppuccin-latte" => Some(light::catppuccin_latte()),
        "terminal" => Some(dark::terminal()),
        "tokyo-night" => Some(dark::tokyo_night()),
        "tokyo-night-day" => Some(light::tokyo_night_day()),
        "dracula" => Some(dark::dracula()),
        "nord" => Some(dark::nord()),
        "gruvbox" => Some(dark::gruvbox()),
        "gruvbox-light" => Some(light::gruvbox_light()),
        "one-dark" => Some(dark::one_dark()),
        "one-light" => Some(light::one_light()),
        "solarized" => Some(dark::solarized()),
        "solarized-light" => Some(light::solarized_light()),
        "kanagawa" => Some(dark::kanagawa()),
        "kanagawa-lotus" => Some(light::kanagawa_lotus()),
        "rose-pine" => Some(dark::rose_pine()),
        "rose-pine-dawn" => Some(light::rose_pine_dawn()),
        "vesper" => Some(dark::vesper()),
        _ => None,
    }
}

pub const fn grazing() -> Theme {
    Theme {
        bg: Color::Rgb(15, 19, 17),
        panel_bg: Color::Rgb(21, 26, 23),
        sidebar_bg: Color::Rgb(18, 23, 20),
        active_row_bg: Color::Rgb(34, 47, 39),
        selection_bg: Color::Rgb(34, 47, 39),
        surface0: Color::Rgb(28, 34, 30),
        surface1: Color::Rgb(38, 46, 40),
        surface_dim: Color::Rgb(18, 23, 20),
        overlay0: Color::Rgb(73, 81, 74),
        overlay1: Color::Rgb(110, 120, 111),
        text: Color::Rgb(229, 233, 227),
        subtext0: Color::Rgb(182, 190, 183),
        accent: Color::Rgb(168, 217, 139),
        accent_fg: Some(Color::Rgb(17, 24, 13)),
        mauve: Color::Rgb(201, 167, 245),
        green: Color::Rgb(154, 217, 139),
        yellow: Color::Rgb(227, 196, 122),
        red: Color::Rgb(224, 113, 120),
        blue: Color::Rgb(130, 170, 255),
        teal: Color::Rgb(127, 214, 194),
        peach: Color::Rgb(232, 185, 138),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_theme_resolves() {
        for name in THEME_NAMES {
            assert!(from_name(name).is_some(), "{name}");
            assert_eq!(canonical_theme_name(name), Some(*name));
        }
    }

    #[test]
    fn aliases_resolve_to_canonical_names() {
        for (alias, name) in [
            ("catppuccin-mocha", "catppuccin"),
            ("latte", "catppuccin-latte"),
            ("tokyonight", "tokyo-night"),
            ("gruvbox-dark", "gruvbox"),
            ("onedark", "one-dark"),
            ("solarized-dark", "solarized"),
            ("lotus", "kanagawa-lotus"),
            ("rosepine", "rose-pine"),
            ("dawn", "rose-pine-dawn"),
        ] {
            assert_eq!(canonical_theme_name(alias), Some(name), "{alias}");
        }
    }
}
