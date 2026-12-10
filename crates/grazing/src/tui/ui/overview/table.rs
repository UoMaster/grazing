use super::*;
use crate::status::relative_time;
use crate::status::render::ProjectStatus;

pub(super) fn render(
    app: &mut App,
    area: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    render_table(app, area, buf, hits, theme)
}

struct Row {
    name: String,
    branch: String,
    base: String,
    changes: usize,
    present: bool,
    ahead: Option<usize>,
    behind: Option<usize>,
    unpushed: Option<usize>,
    conflicts: usize,
    error: Option<String>,
    last: String,
}

fn rows(app: &App) -> Vec<Row> {
    let Some(details) = app.selected_details() else {
        return Vec::new();
    };
    let snapshot = app.selected_snapshot();
    if let Some(snapshot) = snapshot {
        return snapshot.projects.iter().map(row_from_status).collect();
    }
    details
        .projects
        .iter()
        .map(|project| Row {
            name: project.name.clone(),
            branch: project.branch_label(),
            base: project.base_label(),
            changes: project.changes,
            present: project.present,
            ahead: None,
            behind: None,
            unpushed: None,
            conflicts: 0,
            error: None,
            last: String::new(),
        })
        .collect()
}

fn row_from_status(project: &ProjectStatus) -> Row {
    let last = project
        .last_commit
        .as_ref()
        .map(|commit| {
            format!(
                "{} {} · {}",
                &commit.hash[..commit.hash.len().min(7)],
                commit.subject,
                relative_time(commit.timestamp)
            )
        })
        .unwrap_or_else(|| "-".to_string());
    let error = project.error.clone().or_else(|| project.base_error.clone());
    Row {
        name: project.name.clone(),
        branch: project
            .branch
            .clone()
            .unwrap_or_else(|| if project.present { "detached" } else { "-" }.to_string()),
        base: project.base.clone().unwrap_or_else(|| "-".to_string()),
        changes: project.dirty,
        present: project.present,
        ahead: project.ahead,
        behind: project.behind,
        unpushed: project.unpushed,
        conflicts: project.conflicts,
        error,
        last,
    }
}

fn render_table(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>, theme: &Theme) {
    if area.height == 0 {
        return;
    }
    let rows = rows(app);
    if rows.is_empty() {
        widgets::put(
            buf,
            area.x + 2,
            area.y + 1,
            area.width.saturating_sub(4),
            "no projects in this workspace · press a to add one",
            Style::new().fg(theme.dim).bg(theme.bg),
        );
        hits.push(Hit::new(area, HitAction::Scroll(ScrollArea::Overview)));
        return;
    }
    let inner_x = area.x + 2;
    let width = area.width.saturating_sub(4);
    let show_base = width >= 64;
    let show_extra = width >= 88;
    let show_last = width >= 58;
    let name_width = rows
        .iter()
        .map(|row| console::measure_text_width(&row.name))
        .max()
        .unwrap_or(6)
        .clamp(8, 22) as u16;
    let branch_width = rows
        .iter()
        .map(|row| console::measure_text_width(&row.branch))
        .max()
        .unwrap_or(6)
        .clamp(9, if width >= 120 { 28 } else { 13 }) as u16;
    let base_width = if show_base {
        rows.iter()
            .map(|row| console::measure_text_width(&row.base))
            .max()
            .unwrap_or(6)
            .clamp(8, if width >= 120 { 22 } else { 12 }) as u16
    } else {
        0
    };
    let dirty_width = 7;
    let ahead_width = if show_extra { 5 } else { 0 };
    let behind_width = if show_extra { 6 } else { 0 };
    let unpushed_width = if show_extra { 9 } else { 0 };
    let conflict_width = if show_extra { 8 } else { 0 };
    let fixed = 2
        + name_width
        + branch_width
        + base_width
        + dirty_width
        + ahead_width
        + behind_width
        + unpushed_width
        + conflict_width;
    let last_width = if show_last && width > fixed + 10 {
        width - fixed
    } else {
        0
    };
    let mut x = inner_x + 2;
    widgets::put(
        buf,
        x,
        area.y,
        name_width,
        "project",
        Style::new().fg(theme.faint).bg(theme.bg),
    );
    x += name_width + 1;
    widgets::put(
        buf,
        x,
        area.y,
        branch_width,
        "branch",
        Style::new().fg(theme.faint).bg(theme.bg),
    );
    x += branch_width + 1;
    if show_base {
        widgets::put(
            buf,
            x,
            area.y,
            base_width,
            "base",
            Style::new().fg(theme.faint).bg(theme.bg),
        );
        x += base_width + 1;
    }
    widgets::put(
        buf,
        x,
        area.y,
        dirty_width,
        "dirty",
        Style::new().fg(theme.faint).bg(theme.bg),
    );
    x += dirty_width + 1;
    if show_extra {
        widgets::put(
            buf,
            x,
            area.y,
            ahead_width,
            "ahead",
            Style::new().fg(theme.faint).bg(theme.bg),
        );
        x += ahead_width + 1;
        widgets::put(
            buf,
            x,
            area.y,
            behind_width,
            "behind",
            Style::new().fg(theme.faint).bg(theme.bg),
        );
        x += behind_width + 1;
        widgets::put(
            buf,
            x,
            area.y,
            unpushed_width,
            "unpushed",
            Style::new().fg(theme.faint).bg(theme.bg),
        );
        x += unpushed_width + 1;
        widgets::put(
            buf,
            x,
            area.y,
            conflict_width,
            "conflict",
            Style::new().fg(theme.faint).bg(theme.bg),
        );
        x += conflict_width + 1;
    }
    if last_width > 0 {
        widgets::put(
            buf,
            x,
            area.y,
            last_width,
            "last",
            Style::new().fg(theme.faint).bg(theme.bg),
        );
    }
    let body = Rect::new(
        area.x,
        area.y + 1,
        area.width,
        area.height.saturating_sub(1),
    );
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Overview)));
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
    app.overview_scroll = app.overview_scroll.min(max_scroll);
    if selected < app.overview_scroll {
        app.overview_scroll = selected;
    } else if selected >= app.overview_scroll + view {
        app.overview_scroll = selected + 1 - view;
    }
    app.overview_scroll = app.overview_scroll.min(max_scroll);
    for (y, (index, row)) in (body.y..).zip(rows.iter().enumerate().skip(app.overview_scroll)) {
        if y >= body.bottom() {
            break;
        }
        let is_selected = index == selected;
        let bg = if is_selected {
            theme.selection
        } else {
            theme.bg
        };
        let rect = Rect::new(area.x, y, area.width, 1);
        widgets::fill(buf, rect, Style::new().bg(bg));
        let color = if !row.present || row.error.is_some() || row.conflicts > 0 {
            theme.red
        } else if row.changes > 0 {
            theme.yellow
        } else if row.ahead.unwrap_or(0) > 0 || row.unpushed.unwrap_or(0) > 0 {
            theme.blue
        } else {
            theme.green
        };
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
                .fg(if is_selected { theme.text } else { theme.muted })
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
            branch_width,
            &row.branch,
            Style::new().fg(theme.dim).bg(bg),
        );
        x += branch_width + 1;
        if show_base {
            widgets::put(
                buf,
                x,
                y,
                base_width,
                &row.base,
                Style::new().fg(theme.dim).bg(bg),
            );
            x += base_width + 1;
        }
        let dirty = if !row.present {
            ("missing".to_string(), theme.red)
        } else if row.error.is_some() {
            ("error".to_string(), theme.red)
        } else if row.changes == 0 {
            ("clean".to_string(), theme.dim)
        } else {
            (row.changes.to_string(), theme.yellow)
        };
        widgets::put(
            buf,
            x,
            y,
            dirty_width,
            &dirty.0,
            Style::new().fg(dirty.1).bg(bg),
        );
        x += dirty_width + 1;
        if show_extra {
            let value = count(row.ahead, theme, bg);
            widgets::put(buf, x, y, ahead_width, &value.0, value.1);
            x += ahead_width + 1;
            let value = count(row.behind, theme, bg);
            widgets::put(buf, x, y, behind_width, &value.0, value.1);
            x += behind_width + 1;
            let value = count(row.unpushed, theme, bg);
            widgets::put(buf, x, y, unpushed_width, &value.0, value.1);
            x += unpushed_width + 1;
            if row.conflicts > 0 {
                widgets::put(
                    buf,
                    x,
                    y,
                    conflict_width,
                    &row.conflicts.to_string(),
                    Style::new().fg(theme.red).bg(bg),
                );
            } else {
                widgets::put(
                    buf,
                    x,
                    y,
                    conflict_width,
                    "-",
                    Style::new().fg(theme.faint).bg(bg),
                );
            }
            x += conflict_width + 1;
        }
        if last_width > 0 {
            if let Some(error) = &row.error {
                widgets::put(
                    buf,
                    x,
                    y,
                    last_width,
                    &format!("! {error}"),
                    Style::new().fg(theme.red).bg(bg),
                );
            } else {
                widgets::put(
                    buf,
                    x,
                    y,
                    last_width,
                    &row.last,
                    Style::new().fg(theme.dim).bg(bg),
                );
            }
        }
        hits.push(Hit::new(rect, HitAction::Project(row.name.clone())));
    }
}

fn count(value: Option<usize>, theme: &Theme, bg: ratatui::style::Color) -> (String, Style) {
    match value {
        Some(0) => ("-".to_string(), Style::new().fg(theme.faint).bg(bg)),
        Some(value) => (value.to_string(), Style::new().fg(theme.blue).bg(bg)),
        None => ("-".to_string(), Style::new().fg(theme.faint).bg(bg)),
    }
}
