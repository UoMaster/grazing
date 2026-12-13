use crate::theme::THEME;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub fn render(buf: &mut Buffer, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    widgets::fill(buf, area, Style::new().bg(THEME.panel));
    let text = "grazing";
    let width = console::measure_text_width(text) as u16;
    if width > area.width {
        return;
    }
    widgets::put(
        buf,
        area.x + (area.width - width) / 2,
        area.y,
        width,
        text,
        Style::new()
            .fg(THEME.accent)
            .bg(THEME.panel)
            .add_modifier(Modifier::BOLD),
    );
}
