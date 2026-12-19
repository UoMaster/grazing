use crate::app::{App, LogKind};
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::theme::Theme;
use crate::ui::design;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

const HEADER_HEIGHT: u16 = 3;

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    if area.height < HEADER_HEIGHT + 1 {
        return;
    }
    let page_x = area.x + design::PAGE_PAD;
    let page_width = area.width.saturating_sub(design::PAGE_PAD * 2);
    let title = app.t("Activity");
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
        let suffix = format!(" · {elapsed}s");
        let fixed = title_width
            + design::INLINE_GAP
            + console::measure_text_width(&prefix) as u16
            + console::measure_text_width(&suffix) as u16;
        let room = page_width.saturating_sub(fixed).max(1) as usize;
        let text = format!("{prefix}{}{suffix}", crate::input::fit(&job.title, room));
        widgets::put(
            buf,
            page_x + title_width + design::INLINE_GAP,
            area.y,
            page_width.saturating_sub(title_width + design::INLINE_GAP),
            &text,
            Style::new().fg(theme.accent_color()).bg(theme.page()),
        );
    }
    let body_y = area.y + HEADER_HEIGHT;
    let body = Rect::new(
        page_x,
        body_y,
        page_width,
        area.bottom().saturating_sub(body_y),
    );
    let view = body.height as usize;
    let max_scroll = app.activity.lines.len().saturating_sub(view);
    app.activity.scroll_from_bottom = app.activity.scroll_from_bottom.min(max_scroll);
    let offset = app.activity.scroll_from_bottom;
    let status = if offset > 0 {
        Some((
            format!("↑ {offset}"),
            Style::new().fg(theme.warning()).bg(theme.page()),
        ))
    } else if !app.activity.lines.is_empty() {
        Some((
            app.tr(
                "{count} lines",
                &[("count", &app.activity.lines.len().to_string())],
            ),
            Style::new().fg(theme.text_faint()).bg(theme.page()),
        ))
    } else {
        None
    };
    if let Some((text, style)) = status {
        widgets::put_right(
            buf,
            Rect::new(page_x, area.y, page_width, 1),
            area.y,
            &text,
            style,
        );
    }
    widgets::hline(
        buf,
        Rect::new(page_x, area.y + 2, page_width, 1),
        area.y + 2,
        Style::new().fg(theme.divider()).bg(theme.page()),
    );
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Activity)));
    hits.push(Hit::new(body, HitAction::ActivityArea));
    if app.activity.lines.is_empty() {
        widgets::center_lines(
            buf,
            body,
            &[
                (
                    app.t("Operations appear here"),
                    Style::new().fg(theme.text_muted()).bg(theme.page()),
                ),
                (
                    app.t("x Run command · n New workspace"),
                    Style::new().fg(theme.text_faint()).bg(theme.page()),
                ),
            ],
        );
        return;
    }
    if view == 0 {
        return;
    }
    let end = app.activity.lines.len().saturating_sub(offset);
    let start = end.saturating_sub(view);
    let text_width = body
        .width
        .saturating_sub(if max_scroll > 0 { 1 } else { 0 });
    for (row, line) in app.activity.lines[start..end].iter().enumerate() {
        let y = body.y + row as u16;
        let text = line.text.replace('\t', "    ");
        widgets::put(
            buf,
            body.x,
            y,
            text_width,
            &text,
            line_style(line.kind, &theme),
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
