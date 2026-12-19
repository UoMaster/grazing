use crate::app::{App, Command};
use crate::hit::{Hit, HitAction};
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

pub fn render_notice(app: &App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let Some((text, success)) = app.update.notice(app.lang) else {
        return;
    };
    let start = area.x + area.width / 2 + 5;
    let room = area.right().saturating_sub(start);
    if room < 12 {
        return;
    }
    let width = (console::measure_text_width(&text) as u16).min(room);
    let rect = Rect::new(area.right().saturating_sub(width), area.y, width, 1);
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
            .add_modifier(ratatui::style::Modifier::BOLD),
    );
    hits.push(Hit::new(rect, HitAction::Footer(Command::Upgrade)));
}
