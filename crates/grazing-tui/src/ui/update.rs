use crate::app::{App, Command};
use crate::hit::{Hit, HitAction};
use crate::ui::{design, widgets};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub fn render_notice(
    app: &App,
    area: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    min_left: u16,
) -> Option<Rect> {
    let (text, success) = app.update.notice(app.lang)?;
    let brand_width = console::measure_text_width("grazing") as u16;
    let inset = if app.sidebar_visible {
        design::SIDEBAR_PAD
    } else {
        design::PAGE_PAD
    };
    let min_start = (area.x + inset + brand_width + design::INLINE_GAP).max(min_left);
    let end = area.right().saturating_sub(design::PAGE_PAD);
    if end.saturating_sub(min_start) < 12 {
        return None;
    }
    let width = (console::measure_text_width(&text) as u16).min(end.saturating_sub(min_start));
    let rect = Rect::new(end.saturating_sub(width), area.y, width, 1);
    let color = if success {
        app.theme.success()
    } else {
        app.theme.warning()
    };
    widgets::put(
        buf,
        rect.x,
        rect.y,
        rect.width,
        &text,
        Style::new()
            .fg(color)
            .bg(app.theme.panel())
            .add_modifier(Modifier::BOLD),
    );
    hits.push(Hit::new(rect, HitAction::Footer(Command::Upgrade)));
    Some(rect)
}
