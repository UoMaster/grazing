use crate::tui::app::{App, LogKind};
use crate::tui::hit::{Hit, HitAction, ScrollArea};
use crate::tui::theme::{THEME, Theme};
use crate::tui::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = THEME;
    if area.height < 2 {
        return;
    }
    let title_style = Style::new()
        .fg(theme.dim)
        .bg(theme.bg)
        .add_modifier(Modifier::BOLD);
    widgets::put(
        buf,
        area.x + 2,
        area.y,
        area.width.saturating_sub(2),
        "activity",
        title_style,
    );
    if let Some(job) = &app.activity.job {
        let elapsed = job.started.elapsed().as_secs();
        let text = format!(
            "{} {} · {}s",
            app.spinner(),
            crate::tui::input::fit(&job.title, area.width.saturating_sub(28) as usize),
            elapsed
        );
        widgets::put(
            buf,
            area.x + 12,
            area.y,
            area.width.saturating_sub(14),
            &text,
            Style::new().fg(theme.accent).bg(theme.bg),
        );
    } else if let Some(last) = app.activity.lines.last() {
        widgets::put_right(
            buf,
            Rect::new(area.x, area.y, area.width.saturating_sub(2), 1),
            area.y,
            &format!("{} lines", app.activity.lines.len()),
            Style::new().fg(theme.faint).bg(theme.bg),
        );
        let _ = last;
    }
    widgets::hline(
        buf,
        Rect::new(area.x + 2, area.y + 1, area.width.saturating_sub(4), 1),
        area.y + 1,
        Style::new().fg(theme.surface_hi).bg(theme.bg),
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
        centered(
            buf,
            body,
            "operations appear here",
            "s sync · x run command · n new workspace",
            &theme,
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
            body.x + 2,
            y,
            body.width.saturating_sub(3),
            &text,
            line_style(line.kind, &theme),
        );
    }
    if offset > 0 {
        widgets::put_right(
            buf,
            Rect::new(area.x, area.y, area.width.saturating_sub(2), 1),
            area.y,
            &format!("↑ {offset}"),
            Style::new().fg(theme.yellow).bg(theme.bg),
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
            .fg(theme.accent)
            .bg(theme.bg)
            .add_modifier(Modifier::BOLD),
        LogKind::Output => Style::new().fg(theme.muted).bg(theme.bg),
        LogKind::Stderr => Style::new().fg(theme.yellow).bg(theme.bg),
        LogKind::Success => Style::new().fg(theme.green).bg(theme.bg),
        LogKind::Error => Style::new().fg(theme.red).bg(theme.bg),
        LogKind::Dim => Style::new().fg(theme.faint).bg(theme.bg),
    }
}

fn centered(buf: &mut Buffer, area: Rect, title: &str, hint: &str, theme: &Theme) {
    let y = area.y + area.height / 2;
    let width = console::measure_text_width(title).min(area.width as usize) as u16;
    widgets::put(
        buf,
        area.x + area.width.saturating_sub(width) / 2,
        y.saturating_sub(1),
        width,
        title,
        Style::new().fg(theme.dim).bg(theme.bg),
    );
    let width = console::measure_text_width(hint).min(area.width as usize) as u16;
    widgets::put(
        buf,
        area.x + area.width.saturating_sub(width) / 2,
        y,
        width,
        hint,
        Style::new().fg(theme.faint).bg(theme.bg),
    );
}
