use crate::theme::Theme;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub fn render(buf: &mut Buffer, area: Rect, theme: Theme, inset: u16) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    widgets::fill(buf, area, Style::new().bg(theme.panel()));
    let text = "grazing";
    let width = console::measure_text_width(text) as u16;
    if width > area.width {
        return;
    }
    let x = (area.x + inset).min(area.right().saturating_sub(width));
    widgets::put(
        buf,
        x,
        area.y,
        width,
        text,
        Style::new()
            .fg(theme.accent_color())
            .bg(theme.panel())
            .add_modifier(Modifier::BOLD),
    );
}
