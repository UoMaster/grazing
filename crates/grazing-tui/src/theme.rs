use ratatui::style::{Color, Style};

mod config;
mod palette;

pub use config::{
    Appearance, DEFAULT_THEME, ThemeConfig, detect_appearance, load, resolve, resolve_manual, save,
};
pub use palette::{THEME_NAMES, canonical_theme_name};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub bg: Color,
    pub panel_bg: Color,
    pub sidebar_bg: Color,
    pub active_row_bg: Color,
    pub selection_bg: Color,
    pub surface0: Color,
    pub surface1: Color,
    pub surface_dim: Color,
    pub overlay0: Color,
    pub overlay1: Color,
    pub text: Color,
    pub subtext0: Color,
    pub accent: Color,
    pub accent_fg: Option<Color>,
    pub mauve: Color,
    pub green: Color,
    pub yellow: Color,
    pub red: Color,
    pub blue: Color,
    pub teal: Color,
    pub peach: Color,
}

impl Theme {
    pub const fn grazing() -> Self {
        palette::grazing()
    }

    pub fn base(&self) -> Style {
        Style::new().fg(self.text).bg(self.bg)
    }

    pub fn accent_foreground(&self) -> Color {
        self.accent_fg.unwrap_or(match self.panel_bg {
            Color::Reset => self.surface_dim,
            color => color,
        })
    }

    pub fn sidebar(&self) -> Color {
        match self.sidebar_bg {
            Color::Reset => self.panel_bg,
            color => color,
        }
    }
}

pub const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
