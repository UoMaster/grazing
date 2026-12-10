use ratatui::style::{Color, Style};

#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: Color,
    pub sidebar: Color,
    pub panel: Color,
    pub surface: Color,
    pub surface_hi: Color,
    pub selection: Color,
    pub text: Color,
    pub muted: Color,
    pub dim: Color,
    pub faint: Color,
    pub accent: Color,
    pub accent_text: Color,
    pub green: Color,
    pub yellow: Color,
    pub red: Color,
    pub blue: Color,
    pub mauve: Color,
}

pub const THEME: Theme = Theme {
    bg: Color::Rgb(15, 19, 17),
    sidebar: Color::Rgb(18, 23, 20),
    panel: Color::Rgb(21, 26, 23),
    surface: Color::Rgb(28, 34, 30),
    surface_hi: Color::Rgb(38, 46, 40),
    selection: Color::Rgb(34, 47, 39),
    text: Color::Rgb(229, 233, 227),
    muted: Color::Rgb(182, 190, 183),
    dim: Color::Rgb(110, 120, 111),
    faint: Color::Rgb(73, 81, 74),
    accent: Color::Rgb(168, 217, 139),
    accent_text: Color::Rgb(17, 24, 13),
    green: Color::Rgb(154, 217, 139),
    yellow: Color::Rgb(227, 196, 122),
    red: Color::Rgb(224, 113, 120),
    blue: Color::Rgb(130, 170, 255),
    mauve: Color::Rgb(201, 167, 245),
};

impl Theme {
    pub fn base(&self) -> Style {
        Style::new().fg(self.text).bg(self.bg)
    }
}

pub const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
