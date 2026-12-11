use crate::tui::app::{App, Command};
use crate::tui::hit::{Hit, HitAction};
use crate::tui::theme::{THEME, Theme};
use crate::tui::ui::widgets;
use crate::util;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use std::path::Path;

use table::{Row, rows};

mod table;

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    if app.selected.is_none() || app.selected_details().is_none() {
        render_empty(area, buf, hits);
        return;
    }
    let theme = THEME;
    let header_height = if area.height >= 14 { 4 } else { 2 };
    render_header(
        app,
        Rect::new(area.x, area.y, area.width, header_height),
        buf,
        &theme,
    );
    if area.height <= header_height + 1 {
        return;
    }
    let remaining = area.height.saturating_sub(header_height);
    let detail_height = if remaining >= 12 { 3 } else { 0 };
    let rows = rows(app);
    let table_height = if detail_height > 0 {
        (rows.len() as u16 + 2)
            .min(remaining.saturating_sub(detail_height))
            .max(3)
    } else {
        remaining
    };
    let table = Rect::new(area.x, area.y + header_height, area.width, table_height);
    table::render_table(app, &rows, table, buf, hits, &theme);
    if detail_height > 0 {
        let detail = Rect::new(
            area.x,
            area.y + header_height + table_height,
            area.width,
            detail_height,
        );
        render_detail(app, &rows, detail, buf, &theme);
    }
}

fn render_empty(area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let width = area.width.min(58);
    let height = 9;
    let rect = Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    let theme = THEME;
    if let Some(inner) = widgets::panel(
        buf,
        rect,
        Style::new().fg(theme.accent).bg(theme.bg),
        Style::new().bg(theme.bg),
    ) {
        widgets::put(
            buf,
            inner.x + 2,
            inner.y + 1,
            inner.width.saturating_sub(2),
            "ship",
            Style::new()
                .fg(theme.accent)
                .bg(theme.bg)
                .add_modifier(Modifier::BOLD),
        );
        widgets::put(
            buf,
            inner.x + 2,
            inner.y + 2,
            inner.width.saturating_sub(2),
            "pull requests, checks, and merge readiness",
            Style::new().fg(theme.dim).bg(theme.bg),
        );
        widgets::put(
            buf,
            inner.x + 2,
            inner.y + 4,
            inner.width.saturating_sub(2),
            "n   create your first workspace",
            Style::new().fg(theme.text).bg(theme.bg),
        );
        let hit = Rect::new(inner.x + 1, inner.y + 4, inner.width.saturating_sub(2), 1);
        hits.push(Hit::new(hit, HitAction::Footer(Command::NewWorkspace)));
    }
}

fn render_header(app: &App, area: Rect, buf: &mut Buffer, theme: &Theme) {
    if area.height == 0 {
        return;
    }
    let Some(details) = app.selected_details() else {
        return;
    };
    widgets::put(
        buf,
        area.x + 2,
        area.y,
        area.width.saturating_sub(4),
        &details.reference,
        Style::new()
            .fg(theme.text)
            .bg(theme.bg)
            .add_modifier(Modifier::BOLD),
    );
    let reference_width = console::measure_text_width(&details.reference) as u16;
    let branch = format!("branch {}", details.branch);
    widgets::put(
        buf,
        area.x + 4 + reference_width,
        area.y,
        area.width.saturating_sub(reference_width + 6),
        &branch,
        Style::new().fg(theme.dim).bg(theme.bg),
    );
    if let Some(snapshot) = app.selected_ship() {
        let seconds = snapshot.loaded_at.elapsed().as_secs();
        let updated = if seconds < 2 {
            "just now".to_string()
        } else if seconds < 60 {
            format!("{seconds}s ago")
        } else {
            format!("{}m ago", seconds / 60)
        };
        widgets::put_right(
            buf,
            Rect::new(area.x, area.y, area.width.saturating_sub(2), 1),
            area.y,
            &format!("checks {updated}"),
            Style::new().fg(theme.faint).bg(theme.bg),
        );
    } else if app
        .selected
        .as_ref()
        .is_some_and(|id| app.ship_loading.contains(id))
    {
        widgets::put_right(
            buf,
            Rect::new(area.x, area.y, area.width.saturating_sub(2), 1),
            area.y,
            "checking…",
            Style::new().fg(theme.faint).bg(theme.bg),
        );
    }
    if area.height < 2 {
        return;
    }
    let selected_error = app.selected.as_ref().and_then(|id| app.ship_errors.get(id));
    let second = if let Some(error) = selected_error {
        format!("! {error}")
    } else if let Some(snapshot) = app.selected_ship() {
        let summary = &snapshot.summary;
        let mut text = format!(
            "{} projects  ·  {} passing  ·  {} pending  ·  {} failing  ·  {} ready",
            summary.projects, summary.passing, summary.pending, summary.failing, summary.ready
        );
        if summary.errors > 0 {
            text.push_str(&format!("  ·  {} error", summary.errors));
        }
        text
    } else if let Some(intent) = &details.intent {
        format!("↳ {intent}")
    } else {
        "loading pull request checks…".to_string()
    };
    widgets::put(
        buf,
        area.x + 2,
        area.y + 1,
        area.width.saturating_sub(4),
        &second,
        Style::new()
            .fg(if selected_error.is_some() {
                theme.red
            } else {
                theme.muted
            })
            .bg(theme.bg),
    );
    if area.height >= 3 {
        let path = util::display_path(Path::new(&details.path));
        let source = util::display_path(Path::new(&details.source));
        widgets::put(
            buf,
            area.x + 2,
            area.y + 2,
            area.width.saturating_sub(4),
            &format!("{path}  ·  source {source}"),
            Style::new().fg(theme.faint).bg(theme.bg),
        );
    }
    if area.height >= 4 {
        widgets::hline(
            buf,
            Rect::new(area.x + 2, area.y + 3, area.width.saturating_sub(4), 1),
            area.y + 3,
            Style::new().fg(theme.surface_hi).bg(theme.bg),
        );
    }
}

fn render_detail(app: &App, rows: &[Row], area: Rect, buf: &mut Buffer, theme: &Theme) {
    widgets::hline(
        buf,
        area,
        area.y,
        Style::new().fg(theme.surface_hi).bg(theme.bg),
    );
    let Some(project) = app.selected_project() else {
        return;
    };
    let Some(row) = rows.iter().find(|row| row.name == project.name) else {
        return;
    };
    let title = format!(
        "{}  {}  {}",
        row.name,
        row.number
            .map(|number| format!("#{number}"))
            .unwrap_or_else(|| "-".to_string()),
        row.url.as_deref().unwrap_or("no pull request")
    );
    widgets::put(
        buf,
        area.x + 2,
        area.y + 1,
        area.width.saturating_sub(4),
        &title,
        Style::new()
            .fg(theme.accent)
            .bg(theme.bg)
            .add_modifier(Modifier::BOLD),
    );
    let detail = if let Some(error) = &row.error {
        format!("! {error}")
    } else if let Some(snapshot) = app.selected_ship()
        && let Some(check) = snapshot.project(&row.name)
    {
        if check.checks.is_empty() {
            format!("{} · nothing to land", check.state)
        } else {
            check
                .checks
                .iter()
                .map(|check| format!("{} {}", check.name, check.state))
                .collect::<Vec<_>>()
                .join(" · ")
        }
    } else {
        "loading pull request checks…".to_string()
    };
    widgets::put(
        buf,
        area.x + 2,
        area.y + 2,
        area.width.saturating_sub(4),
        &detail,
        Style::new()
            .fg(if row.error.is_some() {
                theme.red
            } else {
                theme.dim
            })
            .bg(theme.bg),
    );
}
