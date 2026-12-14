use crate::app::App;
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::theme::Theme;
use crate::ui::widgets;
use grazing_schema::ProjectCheck;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub(super) struct Row {
    pub(super) name: String,
    pub(super) number: Option<u64>,
    pub(super) url: Option<String>,
    pub(super) checks: String,
    pub(super) merge: String,
    pub(super) ready: bool,
    pub(super) error: Option<String>,
}

pub(super) fn rows(app: &App) -> Vec<Row> {
    if let Some(snapshot) = app.selected_ship() {
        return snapshot.projects.iter().map(row_from_check).collect();
    }
    let Some(details) = app.selected_details() else {
        return Vec::new();
    };
    details
        .projects
        .iter()
        .map(|project| {
            let pull = project.pull_request.as_ref();
            Row {
                name: project.name.clone(),
                number: pull.map(|pull| pull.number),
                url: pull.map(|pull| pull.url.clone()),
                checks: if app.ship_loading.contains(&details.id) {
                    "loading".to_string()
                } else {
                    "none".to_string()
                },
                merge: "-".to_string(),
                ready: false,
                error: None,
            }
        })
        .collect()
}

fn row_from_check(project: &ProjectCheck) -> Row {
    let merge = if project.merge_state.is_empty() {
        project.mergeable.to_ascii_lowercase()
    } else {
        project.merge_state.to_ascii_lowercase()
    };
    Row {
        name: project.project.clone(),
        number: project.number,
        url: project.url.clone(),
        checks: project.check_state.clone(),
        merge,
        ready: project.ready,
        error: project.error.clone(),
    }
}

pub(super) fn render_table(
    app: &mut App,
    rows: &[Row],
    area: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    if area.height == 0 {
        return;
    }
    if rows.is_empty() {
        widgets::put(
            buf,
            area.x + 2,
            area.y + 1,
            area.width.saturating_sub(4),
            "no projects in this workspace · press a to add one",
            Style::new().fg(theme.overlay1).bg(theme.bg),
        );
        hits.push(Hit::new(area, HitAction::Scroll(ScrollArea::Ship)));
        return;
    }
    let inner_x = area.x + 2;
    let width = area.width.saturating_sub(4);
    let name_width = rows
        .iter()
        .map(|row| console::measure_text_width(&row.name))
        .max()
        .unwrap_or(6)
        .clamp(8, 22) as u16;
    let pr_width = 7;
    let check_width = 9;
    let merge_width = if width >= 64 { 12 } else { 0 };
    let ready_width = if width >= 50 { 5 } else { 0 };
    let fixed = 2 + name_width + pr_width + check_width + merge_width + ready_width;
    let error_width = if width > fixed + 12 { width - fixed } else { 0 };
    let mut x = inner_x + 2;
    for (label, value_width) in [
        ("project", name_width),
        ("pr", pr_width),
        ("checks", check_width),
    ] {
        widgets::put(
            buf,
            x,
            area.y,
            value_width,
            label,
            Style::new().fg(theme.overlay0).bg(theme.bg),
        );
        x += value_width + 1;
    }
    if merge_width > 0 {
        widgets::put(
            buf,
            x,
            area.y,
            merge_width,
            "merge",
            Style::new().fg(theme.overlay0).bg(theme.bg),
        );
        x += merge_width + 1;
    }
    if ready_width > 0 {
        widgets::put(
            buf,
            x,
            area.y,
            ready_width,
            "ready",
            Style::new().fg(theme.overlay0).bg(theme.bg),
        );
        x += ready_width + 1;
    }
    if error_width > 0 {
        widgets::put(
            buf,
            x,
            area.y,
            error_width,
            "detail",
            Style::new().fg(theme.overlay0).bg(theme.bg),
        );
    }
    let body = Rect::new(
        area.x,
        area.y + 1,
        area.width,
        area.height.saturating_sub(1),
    );
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Ship)));
    let view = body.height as usize;
    if view == 0 {
        return;
    }
    let selected = app
        .project
        .as_ref()
        .and_then(|name| rows.iter().position(|row| &row.name == name))
        .unwrap_or(0);
    let max_scroll = rows.len().saturating_sub(view);
    app.ship_scroll = app.ship_scroll.min(max_scroll);
    if selected < app.ship_scroll {
        app.ship_scroll = selected;
    } else if selected >= app.ship_scroll + view {
        app.ship_scroll = selected + 1 - view;
    }
    app.ship_scroll = app.ship_scroll.min(max_scroll);
    for (y, (index, row)) in (body.y..).zip(rows.iter().enumerate().skip(app.ship_scroll)) {
        if y >= body.bottom() {
            break;
        }
        let is_selected = index == selected;
        let bg = if is_selected {
            theme.active_row_bg
        } else {
            theme.bg
        };
        let rect = Rect::new(area.x, y, area.width, 1);
        widgets::fill(buf, rect, Style::new().bg(bg));
        let color = state_color(row, theme);
        widgets::put(
            buf,
            inner_x,
            y,
            area.width.saturating_sub(2),
            "●",
            Style::new().fg(color).bg(bg),
        );
        let mut x = inner_x + 2;
        widgets::put(
            buf,
            x,
            y,
            name_width,
            &row.name,
            Style::new()
                .fg(if is_selected {
                    theme.text
                } else {
                    theme.subtext0
                })
                .bg(bg)
                .add_modifier(if is_selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        );
        x += name_width + 1;
        widgets::put(
            buf,
            x,
            y,
            pr_width,
            &row.number
                .map(|number| format!("#{number}"))
                .unwrap_or_else(|| "-".to_string()),
            Style::new().fg(theme.accent).bg(bg),
        );
        x += pr_width + 1;
        widgets::put(
            buf,
            x,
            y,
            check_width,
            &row.checks,
            Style::new().fg(check_color(&row.checks, theme)).bg(bg),
        );
        x += check_width + 1;
        if merge_width > 0 {
            widgets::put(
                buf,
                x,
                y,
                merge_width,
                &row.merge,
                Style::new().fg(theme.overlay1).bg(bg),
            );
            x += merge_width + 1;
        }
        if ready_width > 0 {
            widgets::put(
                buf,
                x,
                y,
                ready_width,
                if row.ready { "yes" } else { "no" },
                Style::new()
                    .fg(if row.ready { theme.green } else { theme.yellow })
                    .bg(bg),
            );
            x += ready_width + 1;
        }
        if error_width > 0 {
            let detail = row.error.as_deref().unwrap_or("");
            widgets::put(
                buf,
                x,
                y,
                error_width,
                detail,
                Style::new()
                    .fg(if row.error.is_some() {
                        theme.red
                    } else {
                        theme.overlay1
                    })
                    .bg(bg),
            );
        }
        hits.push(Hit::new(rect, HitAction::Project(row.name.clone())));
    }
}

fn state_color(row: &Row, theme: &Theme) -> ratatui::style::Color {
    if row.error.is_some() || row.checks == "failing" {
        theme.red
    } else if !row.ready || row.checks == "pending" {
        theme.yellow
    } else if row.checks == "none" || row.merge == "-" {
        theme.overlay1
    } else {
        theme.green
    }
}

fn check_color(state: &str, theme: &Theme) -> ratatui::style::Color {
    match state {
        "passing" => theme.green,
        "pending" => theme.yellow,
        "failing" => theme.red,
        _ => theme.overlay0,
    }
}
