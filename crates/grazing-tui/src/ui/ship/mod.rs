use crate::app::{App, Command};
use crate::hit::{Hit, HitAction};
use crate::theme::Theme;
use crate::ui::widgets;
use crate::util;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use std::path::Path;

use table::{Row, rows};

mod table;

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    if app.selected.is_none() || app.selected_details().is_none() {
        render_empty(app, area, buf, hits);
        return;
    }
    let theme = app.theme;
    let header_height = if area.height >= 26 {
        4
    } else if area.height >= 9 {
        3
    } else {
        2
    };
    render_header(
        app,
        Rect::new(area.x, area.y, area.width, header_height),
        buf,
        &theme,
    );
    if area.height <= header_height + 1 {
        return;
    }
    let detail_height = if area.height >= header_height + 6 {
        3
    } else {
        0
    };
    let table_height = area.height.saturating_sub(header_height + detail_height);
    let rows = rows(app);
    let table = Rect::new(area.x, area.y + header_height, area.width, table_height);
    table::render_table(app, &rows, table, buf, hits, &theme);
    if detail_height > 0 {
        let detail = Rect::new(
            area.x,
            area.bottom().saturating_sub(detail_height),
            area.width,
            detail_height,
        );
        render_detail(app, &rows, detail, buf, &theme);
    }
}

fn render_empty(app: &App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let width = area.width.min(58);
    let height = 9;
    let rect = Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    let theme = app.theme;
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
            Style::new().fg(theme.overlay1).bg(theme.bg),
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
    let right = if let Some(snapshot) = app.selected_ship() {
        let seconds = snapshot.loaded_at.elapsed().as_secs();
        let updated = if seconds < 2 {
            "just now".to_string()
        } else if seconds < 60 {
            format!("{seconds}s ago")
        } else {
            format!("{}m ago", seconds / 60)
        };
        format!("checks {updated}")
    } else if app
        .selected
        .as_ref()
        .is_some_and(|id| app.ship_loading.contains(id))
    {
        "checking…".to_string()
    } else {
        String::new()
    };
    let right_width = console::measure_text_width(&right) as u16;
    let branch_x = area.x + 4 + reference_width;
    let branch_room = area
        .right()
        .saturating_sub(branch_x + right_width + if right_width > 0 { 3 } else { 0 });
    if branch_room >= 7 {
        widgets::put(
            buf,
            branch_x,
            area.y,
            branch_room,
            &format!("branch {}", details.branch),
            Style::new().fg(theme.overlay1).bg(theme.bg),
        );
    }
    if right_width > 0 {
        widgets::put_right(
            buf,
            Rect::new(area.x, area.y, area.width.saturating_sub(2), 1),
            area.y,
            &right,
            Style::new().fg(theme.overlay0).bg(theme.bg),
        );
    }
    if area.height < 3 {
        rule(buf, area, theme);
        return;
    }
    let selected_error = app.selected.as_ref().and_then(|id| app.ship_errors.get(id));
    let second = if let Some(error) = selected_error {
        format!("! {error}")
    } else if let Some(snapshot) = app.selected_ship() {
        let summary = &snapshot.summary;
        let mut text = format!(
            "{} project{} · {}/{} ready · {} failing · {} pending · ✓{}",
            summary.projects,
            if summary.projects == 1 { "" } else { "s" },
            summary.ready,
            summary.projects,
            summary.failing,
            summary.pending,
            summary.passing
        );
        if summary.errors > 0 {
            text.push_str(&format!(" · {} error", summary.errors));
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
                theme.subtext0
            })
            .bg(theme.bg),
    );
    if area.height >= 4 {
        let path = util::display_path(Path::new(&details.path));
        let source = util::display_path(Path::new(&details.source));
        widgets::put(
            buf,
            area.x + 2,
            area.y + 2,
            area.width.saturating_sub(4),
            &format!("{path}  ·  source {source}"),
            Style::new().fg(theme.overlay0).bg(theme.bg),
        );
    }
    rule(buf, area, theme);
}

fn rule(buf: &mut Buffer, area: Rect, theme: &Theme) {
    let y = area.bottom().saturating_sub(1);
    widgets::hline(
        buf,
        Rect::new(area.x + 2, y, area.width.saturating_sub(4), 1),
        y,
        Style::new().fg(theme.surface1).bg(theme.bg),
    );
}

fn render_detail(app: &App, rows: &[Row], area: Rect, buf: &mut Buffer, theme: &Theme) {
    widgets::hline(
        buf,
        area,
        area.y,
        Style::new().fg(theme.surface1).bg(theme.bg),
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
                theme.overlay1
            })
            .bg(theme.bg),
    );
}
