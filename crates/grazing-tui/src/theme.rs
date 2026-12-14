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

    pub fn selection(&self) -> Color {
        let color = match self.selection_bg {
            Color::Reset => self.surface1,
            color => color,
        };
        if color != self.active_row_bg {
            return color;
        }
        match (color, self.accent) {
            (Color::Rgb(red, green, blue), Color::Rgb(ar, ag, ab)) => Color::Rgb(
                blend(red, ar, 45),
                blend(green, ag, 45),
                blend(blue, ab, 45),
            ),
            _ => self.overlay0,
        }
    }

    pub fn hover_bg(&self, bg: Color) -> Color {
        match bg {
            Color::Reset => self.surface1,
            Color::Rgb(red, green, blue) => match self.text {
                Color::Rgb(tr, tg, tb) => Color::Rgb(mix(red, tr), mix(green, tg), mix(blue, tb)),
                _ => Color::Rgb(lift(red), lift(green), lift(blue)),
            },
            Color::Black => Color::DarkGray,
            Color::DarkGray => Color::Gray,
            Color::Red => Color::LightRed,
            Color::Green => Color::LightGreen,
            Color::Yellow => Color::LightYellow,
            Color::Blue => Color::LightBlue,
            Color::Magenta => Color::LightMagenta,
            Color::Cyan => Color::LightCyan,
            Color::Gray => Color::White,
            color => color,
        }
    }
}

fn mix(base: u8, target: u8) -> u8 {
    ((base as u16 * 78 + target as u16 * 22) / 100) as u8
}

fn blend(base: u8, target: u8, weight: u16) -> u8 {
    ((base as u16 * (100 - weight) + target as u16 * weight) / 100) as u8
}

fn lift(channel: u8) -> u8 {
    channel + (255 - channel) / 8
}

pub const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

#[cfg(test)]
mod tests {
    use super::Theme;
    use ratatui::style::Color;

    #[test]
    fn hover_lifts_the_background_toward_the_text() {
        let theme = Theme::grazing();
        assert_ne!(theme.hover_bg(theme.panel_bg), theme.panel_bg);
        assert_ne!(theme.hover_bg(Color::Reset), Color::Reset);
        assert_ne!(theme.selection(), theme.active_row_bg);
    }
}
