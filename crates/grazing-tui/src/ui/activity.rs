use crate::app::{App, LogKind};
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::theme::Theme;
use crate::ui::design;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    if area.height < 2 {
        return;
    }
    let page_x = area.x + design::PAGE_PAD;
    let page_width = area.width.saturating_sub(design::PAGE_PAD * 2);
    let title = app.t("activity");
    widgets::put(
        buf,
        page_x,
        area.y,
        page_width,
        title,
        Style::new()
            .fg(theme.text_primary())
            .bg(theme.page())
            .add_modifier(Modifier::BOLD),
    );
    let title_width = console::measure_text_width(title) as u16;
    if let Some(job) = &app.activity.job {
        let elapsed = job.started.elapsed().as_secs();
        let spinner = app.spinner();
        let prefix = format!("{spinner} ");
        let room = page_width.saturating_sub(title_width + 2 + prefix.len() as u16 + 6) as usize;
        let text = format!(
            "{prefix}{} · {elapsed}s",
            crate::input::fit(&job.title, room.max(1))
        );
        widgets::put(
            buf,
            page_x + title_width + 2,
            area.y,
            page_width.saturating_sub(title_width + 2),
            &text,
            Style::new().fg(theme.accent_color()).bg(theme.page()),
        );
    } else if !app.activity.lines.is_empty() {
        widgets::put_right(
            buf,
            Rect::new(page_x, area.y, page_width, 1),
            area.y,
            &app.tr(
                "{count} lines",
                &[("count", &app.activity.lines.len().to_string())],
            ),
            Style::new().fg(theme.text_faint()).bg(theme.page()),
        );
    }
    widgets::hline(
        buf,
        Rect::new(page_x, area.y + 1, page_width, 1),
        area.y + 1,
        Style::new().fg(theme.divider()).bg(theme.page()),
    );
    let body = Rect::new(
        area.x,
        area.y + 2,
        area.width,
        area.height.saturating_sub(2),
    );
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Activity)));
    hits.push(Hit::new(body, HitAction::ActivityArea));
    if app.activity.lines.is_empty() {
        widgets::center_lines(
            buf,
            body,
            &[
                (
                    app.t("operations appear here"),
                    Style::new().fg(theme.text_muted()).bg(theme.page()),
                ),
                (
                    app.t("x run command · n new workspace"),
                    Style::new().fg(theme.text_faint()).bg(theme.page()),
                ),
            ],
        );
        return;
    }
    let view = body.height as usize;
    if view == 0 {
        return;
    }
    let max_scroll = app.activity.lines.len().saturating_sub(view);
    app.activity.scroll_from_bottom = app.activity.scroll_from_bottom.min(max_scroll);
    let offset = app.activity.scroll_from_bottom;
    let end = app.activity.lines.len().saturating_sub(offset);
    let start = end.saturating_sub(view);
    for (row, line) in app.activity.lines[start..end].iter().enumerate() {
        let y = body.y + row as u16;
        let text = line.text.replace('\t', "    ");
        widgets::put(
            buf,
            body.x + design::PAGE_PAD,
            y,
            body.width.saturating_sub(design::PAGE_PAD + 1),
            &text,
            line_style(line.kind, &theme),
        );
    }
    if offset > 0 {
        widgets::put_right(
            buf,
            Rect::new(page_x, area.y, page_width, 1),
            area.y,
            &format!("↑ {offset}"),
            Style::new().fg(theme.warning()).bg(theme.page()),
        );
    }
    if max_scroll > 0 {
        widgets::scrollbar(
            buf,
            Rect::new(body.right().saturating_sub(1), body.y, 1, body.height),
            offset,
            max_scroll,
            &theme,
        );
    }
}

fn line_style(kind: LogKind, theme: &Theme) -> Style {
    match kind {
        LogKind::Command => Style::new()
            .fg(theme.accent_color())
            .bg(theme.page())
            .add_modifier(Modifier::BOLD),
        LogKind::Output => Style::new().fg(theme.text_secondary()).bg(theme.page()),
        LogKind::Stderr => Style::new().fg(theme.warning()).bg(theme.page()),
        LogKind::Success => Style::new().fg(theme.success()).bg(theme.page()),
        LogKind::Error => Style::new().fg(theme.danger()).bg(theme.page()),
        LogKind::Dim => Style::new().fg(theme.text_faint()).bg(theme.page()),
    }
}
