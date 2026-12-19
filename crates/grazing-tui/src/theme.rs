use ratatui::style::{Color, Modifier, Style};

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

    pub fn is_monochrome(&self) -> bool {
        self.bg == Color::Reset && self.text == Color::Reset && self.accent == Color::Reset
    }

    pub fn monochrome(mut self) -> Self {
        self.bg = Color::Reset;
        self.panel_bg = Color::Reset;
        self.sidebar_bg = Color::Reset;
        self.active_row_bg = Color::Reset;
        self.selection_bg = Color::Reset;
        self.surface0 = Color::Reset;
        self.surface1 = Color::Reset;
        self.surface_dim = Color::Reset;
        self.overlay0 = Color::Reset;
        self.overlay1 = Color::Reset;
        self.text = Color::Reset;
        self.subtext0 = Color::Reset;
        self.accent = Color::Reset;
        self.accent_fg = None;
        self.mauve = Color::Reset;
        self.green = Color::Reset;
        self.yellow = Color::Reset;
        self.red = Color::Reset;
        self.blue = Color::Reset;
        self.teal = Color::Reset;
        self.peach = Color::Reset;
        self
    }

    pub fn base(&self) -> Style {
        Style::new().fg(self.text).bg(self.bg)
    }

    pub fn page(&self) -> Color {
        self.bg
    }

    pub fn panel(&self) -> Color {
        self.panel_bg
    }

    pub fn control(&self) -> Color {
        self.surface0
    }

    pub fn control_active(&self) -> Color {
        self.surface1
    }

    pub fn divider(&self) -> Color {
        self.surface1
    }

    pub fn text_primary(&self) -> Color {
        self.text
    }

    pub fn text_secondary(&self) -> Color {
        self.subtext0
    }

    pub fn text_muted(&self) -> Color {
        self.overlay1
    }

    pub fn text_faint(&self) -> Color {
        self.overlay0
    }

    pub fn accent_color(&self) -> Color {
        self.accent
    }

    pub fn danger(&self) -> Color {
        self.red
    }

    pub fn warning(&self) -> Color {
        self.yellow
    }

    pub fn success(&self) -> Color {
        self.green
    }

    pub fn info(&self) -> Color {
        self.blue
    }

    pub fn special(&self) -> Color {
        self.mauve
    }

    pub fn accent_foreground(&self) -> Color {
        self.accent_fg.unwrap_or(match self.panel_bg {
            Color::Reset => self.surface_dim,
            color => color,
        })
    }

    pub fn on_color(&self, fill: Color) -> Color {
        if fill == self.accent {
            return self.accent_foreground();
        }
        match (fill, self.bg, self.text) {
            (Color::Rgb(r, g, b), Color::Rgb(br, bg, bb), Color::Rgb(tr, tg, tb)) => {
                if contrast((r, g, b), (br, bg, bb)) >= contrast((r, g, b), (tr, tg, tb)) {
                    self.bg
                } else {
                    self.text
                }
            }
            _ => self.accent_foreground(),
        }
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
                blend(red, ar, 22),
                blend(green, ag, 22),
                blend(blue, ab, 22),
            ),
            _ => self.overlay0,
        }
    }

    pub fn selection_fg(&self) -> Color {
        self.on_color(self.selection())
    }

    pub fn button_primary(&self) -> Style {
        Style::new()
            .fg(self.accent_foreground())
            .bg(self.accent)
            .add_modifier(Modifier::BOLD)
    }

    pub fn button_secondary(&self) -> Style {
        Style::new().fg(self.text).bg(self.surface0)
    }

    pub fn button_ghost(&self) -> Style {
        Style::new().fg(self.text_muted()).bg(self.panel_bg)
    }

    pub fn button_danger(&self) -> Style {
        Style::new()
            .fg(self.on_color(self.red))
            .bg(self.red)
            .add_modifier(Modifier::BOLD)
    }

    pub fn tab_active(&self) -> Style {
        Style::new()
            .fg(self.accent)
            .bg(self.panel_bg)
            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    }

    pub fn tab_idle(&self) -> Style {
        Style::new().fg(self.text_muted()).bg(self.panel_bg)
    }

    pub fn mode_active(&self) -> Style {
        Style::new()
            .fg(self.text_primary())
            .bg(self.control_active())
            .add_modifier(Modifier::BOLD)
    }

    pub fn mode_idle(&self) -> Style {
        Style::new().fg(self.text_muted()).bg(self.page())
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

pub fn no_color() -> bool {
    std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty())
        || std::env::var("TERM").is_ok_and(|value| value == "dumb")
}

fn mix(base: u8, target: u8) -> u8 {
    ((base as u16 * 90 + target as u16 * 10) / 100) as u8
}

fn contrast(left: (u8, u8, u8), right: (u8, u8, u8)) -> f32 {
    let left = luminance(left);
    let right = luminance(right);
    let (bright, dark) = if left > right {
        (left, right)
    } else {
        (right, left)
    };
    (bright + 0.05) / (dark + 0.05)
}

fn luminance((red, green, blue): (u8, u8, u8)) -> f32 {
    let channel = |value: u8| {
        let value = value as f32 / 255.0;
        if value <= 0.03928 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(red) + 0.7152 * channel(green) + 0.0722 * channel(blue)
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
        assert_ne!(theme.selection(), theme.hover_bg(theme.page()));
    }

    #[test]
    fn monochrome_resets_every_color_role() {
        let theme = Theme::grazing().monochrome();
        assert_eq!(theme.page(), Color::Reset);
        assert_eq!(theme.panel(), Color::Reset);
        assert_eq!(theme.selection(), Color::Reset);
        assert_eq!(theme.danger(), Color::Reset);
        assert_eq!(theme.accent_color(), Color::Reset);
        assert_eq!(theme.selection_fg(), Color::Reset);
    }
}
