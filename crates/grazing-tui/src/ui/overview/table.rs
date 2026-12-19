use super::*;
use crate::app::Focus;
use crate::hit::ScrollArea;
use crate::time::relative_time;
use crate::ui::design;
use ratatui::style::Style;

pub(super) fn row_count(app: &App) -> usize {
    rows(app).len()
}

struct Row {
    name: String,
    branch: String,
    off_branch: bool,
    changes: usize,
    present: bool,
    changes_ahead: Option<usize>,
    behind: Option<usize>,
    unpushed: Option<usize>,
    conflicts: usize,
    error: Option<String>,
    last: String,
}

struct Plan {
    name: u16,
    conflict: u16,
    last: u16,
}

const MARKER_WIDTH: u16 = 4;
const CHANGES_WIDTH: u16 = 7;
const AHEAD_WIDTH: u16 = 5;
const SYNC_WIDTH: u16 = 4;
const PULL_WIDTH: u16 = 4;
const PUSH_WIDTH: u16 = 4;
const CONFLICT_WIDTH: u16 = 8;

fn rows(app: &App) -> Vec<Row> {
    let Some(details) = app.selected_details() else {
        return Vec::new();
    };
    let snapshot = app.selected_snapshot();
    if let Some(snapshot) = snapshot {
        return snapshot
            .projects
            .iter()
            .map(|project| row_from_status(app, project, &details.branch))
            .collect();
    }
    details
        .projects
        .iter()
        .map(|project| Row {
            name: project.name.clone(),
            branch: project.branch_label(),
            off_branch: false,
            changes: project.changes,
            present: project.present,
            changes_ahead: None,
            behind: None,
            unpushed: None,
            conflicts: 0,
            error: None,
            last: String::new(),
        })
        .collect()
}

fn row_from_status(
    app: &App,
    project: &grazing_schema::ProjectStatus,
    workspace_branch: &str,
) -> Row {
    let last = project
        .last_commit
        .as_ref()
        .map(|commit| {
            app.tr(
                "{hash} {subject} · {when}",
                &[
                    ("hash", &commit.hash[..commit.hash.len().min(7)]),
                    ("subject", &commit.subject),
                    ("when", &relative_time(app.lang, commit.timestamp)),
                ],
            )
        })
        .unwrap_or_else(|| "-".to_string());
    let error = project.error.clone().or_else(|| project.base_error.clone());
    let branch = project.branch.clone().unwrap_or_else(|| {
        if project.present {
            app.t("Detached").to_string()
        } else {
            "-".to_string()
        }
    });
    let off_branch = project.present && project.branch.as_deref() != Some(workspace_branch);
    Row {
        name: project.name.clone(),
        branch,
        off_branch,
        changes: project.dirty,
        present: project.present,
        changes_ahead: project.ahead,
        behind: project.behind,
        unpushed: project.unpushed,
        conflicts: project.conflicts,
        error,
        last,
    }
}

fn plan(usable: u16, max_name: u16) -> Plan {
    let mut name = max_name.clamp(8, 22);
    let fixed = MARKER_WIDTH
        + 1
        + CHANGES_WIDTH
        + 1
        + AHEAD_WIDTH
        + 1
        + SYNC_WIDTH
        + 1
        + PULL_WIDTH
        + 1
        + PUSH_WIDTH;
    let mut used = fixed + name;
    if usable < used {
        name = usable.saturating_sub(fixed).max(5);
        used = fixed + name;
    }
    let conflict = if usable >= used + 1 + CONFLICT_WIDTH {
        used += 1 + CONFLICT_WIDTH;
        CONFLICT_WIDTH
    } else {
        0
    };
    let last = if usable >= used + 1 + 7 {
        usable - used - 1
    } else {
        0
    };
    Plan {
        name,
        conflict,
        last,
    }
}

fn count(value: Option<usize>) -> String {
    match value.filter(|value| *value > 0) {
        Some(value) => value.to_string(),
        None => "-".to_string(),
    }
}

pub(super) fn render(
    app: &mut App,
    area: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    if area.height == 0 {
        return;
    }
    let rows = rows(app);
    if rows.is_empty() {
        widgets::center_lines(
            buf,
            area,
            &[(
                app.t("No projects in this workspace · press a to add one"),
                Style::new().fg(theme.text_muted()).bg(theme.page()),
            )],
        );
        hits.push(Hit::new(area, HitAction::Scroll(ScrollArea::Overview)));
        return;
    }
    let page_x = area.x + design::PAGE_PAD;
    let width = area.width.saturating_sub(design::PAGE_PAD * 2);
    let max_name = rows
        .iter()
        .map(|row| console::measure_text_width(&row.name))
        .max()
        .unwrap_or(6) as u16;
    let plan = plan(width, max_name);
    let header_style = Style::new().fg(theme.text_faint()).bg(theme.page());
    let columns = [
        (app.t("Project"), plan.name, false),
        (app.t("Changes"), CHANGES_WIDTH, true),
        (app.t("Ahead"), AHEAD_WIDTH, true),
        (app.t("Sync"), SYNC_WIDTH, true),
        (app.t("Pull"), PULL_WIDTH, true),
        (app.t("Push"), PUSH_WIDTH, true),
    ];
    let mut x = page_x + MARKER_WIDTH;
    for (label, value_width, right) in columns {
        put_col(buf, x, area.y, value_width, label, header_style, right);
        x += value_width + 1;
    }
    if plan.conflict > 0 {
        put_col(
            buf,
            x,
            area.y,
            plan.conflict,
            app.t("Conflict"),
            header_style,
            true,
        );
        x += plan.conflict + 1;
    }
    if plan.last > 0 {
        put_col(
            buf,
            x,
            area.y,
            plan.last,
            app.t("Last"),
            header_style,
            false,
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
        let pane_focused = app.focus == Focus::Main;
        let bg = if is_selected {
            if pane_focused {
                theme.selection()
            } else {
                theme.active_row_bg
            }
        } else {
            theme.page()
        };
        let selected_fg = if pane_focused {
            theme.selection_fg()
        } else {
            theme.text_primary()
        };
        let rect = Rect::new(page_x, y, width, 1);
        widgets::fill(buf, rect, Style::new().bg(bg));
        widgets::put(
            buf,
            page_x,
            y,
            1,
            if is_selected { "▸" } else { " " },
            Style::new().fg(selected_fg).bg(bg),
        );
        let color = if !row.present || row.error.is_some() || row.conflicts > 0 {
            theme.danger()
        } else if row.changes > 0 {
            theme.warning()
        } else if row.changes_ahead.unwrap_or(0) > 0 || row.unpushed.unwrap_or(0) > 0 {
            theme.info()
        } else {
            theme.success()
        };
        widgets::put(buf, page_x + 2, y, 1, "●", Style::new().fg(color).bg(bg));
        let mut x = page_x + MARKER_WIDTH;
        widgets::put(
            buf,
            x,
            y,
            plan.name,
            &row.name,
            Style::new()
                .fg(if is_selected {
                    selected_fg
                } else {
                    theme.text_secondary()
                })
                .bg(bg)
                .add_modifier(if is_selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        );
        x += plan.name + 1;
        let (changes, changes_color) = if !row.present {
            (app.t("Missing").to_string(), theme.danger())
        } else if row.error.is_some() {
            (app.t("Error").to_string(), theme.danger())
        } else if row.changes == 0 {
            (app.t("Clean").to_string(), theme.text_muted())
        } else {
            (row.changes.to_string(), theme.warning())
        };
        put_col(
            buf,
            x,
            y,
            CHANGES_WIDTH,
            &changes,
            Style::new().fg(changes_color).bg(bg),
            true,
        );
        x += CHANGES_WIDTH + 1;
        let ahead = count(row.changes_ahead);
        put_col(
            buf,
            x,
            y,
            AHEAD_WIDTH,
            &ahead,
            Style::new()
                .fg(if ahead == "-" {
                    theme.text_faint()
                } else {
                    theme.info()
                })
                .bg(bg),
            true,
        );
        x += AHEAD_WIDTH + 1;
        let has_sync = row.behind.unwrap_or(0) > 0;
        let sync = if has_sync { app.t("Yes") } else { "-" };
        put_col(
            buf,
            x,
            y,
            SYNC_WIDTH,
            sync,
            Style::new()
                .fg(if has_sync {
                    theme.warning()
                } else {
                    theme.text_faint()
                })
                .bg(bg),
            true,
        );
        x += SYNC_WIDTH + 1;
        let pull = count(row.behind);
        put_col(
            buf,
            x,
            y,
            PULL_WIDTH,
            &pull,
            Style::new()
                .fg(if pull == "-" {
                    theme.text_faint()
                } else {
                    theme.info()
                })
                .bg(bg),
            true,
        );
        x += PULL_WIDTH + 1;
        let push = count(row.unpushed);
        put_col(
            buf,
            x,
            y,
            PUSH_WIDTH,
            &push,
            Style::new()
                .fg(if push == "-" {
                    theme.text_faint()
                } else {
                    theme.info()
                })
                .bg(bg),
            true,
        );
        x += PUSH_WIDTH + 1;
        if plan.conflict > 0 {
            let conflict = count(Some(row.conflicts));
            put_col(
                buf,
                x,
                y,
                plan.conflict,
                &conflict,
                Style::new()
                    .fg(if row.conflicts > 0 {
                        theme.danger()
                    } else {
                        theme.text_faint()
                    })
                    .bg(bg),
                true,
            );
            x += plan.conflict + 1;
        }
        if plan.last > 0 {
            if let Some(error) = &row.error {
                widgets::put(
                    buf,
                    x,
                    y,
                    plan.last,
                    &format!("! {error}"),
                    Style::new().fg(theme.danger()).bg(bg),
                );
            } else if row.off_branch {
                widgets::put(
                    buf,
                    x,
                    y,
                    plan.last,
                    &format!("⚠ {} · {}", row.branch, row.last),
                    Style::new().fg(theme.warning()).bg(bg),
                );
            } else {
                widgets::put(
                    buf,
                    x,
                    y,
                    plan.last,
                    &row.last,
                    Style::new()
                        .fg(if is_selected {
                            selected_fg
                        } else {
                            theme.text_muted()
                        })
                        .bg(bg),
                );
            }
        }
        hits.push(Hit::new(rect, HitAction::Project(row.name.clone())));
    }
}

fn put_col(buf: &mut Buffer, x: u16, y: u16, width: u16, text: &str, style: Style, right: bool) {
    if right {
        widgets::put_right(buf, Rect::new(x, y, width, 1), y, text, style);
    } else {
        widgets::put(buf, x, y, width, text, style);
    }
}

#[cfg(test)]
mod tests {
    use super::{Plan, plan};

    fn widths(plan: &Plan) -> (u16, u16, u16) {
        (plan.name, plan.conflict, plan.last)
    }

    #[test]
    fn keeps_the_git_columns_on_narrow_terminals() {
        let plan = plan(36, 24);
        let (name, conflict, last) = widths(&plan);
        assert!(name >= 5);
        assert_eq!(conflict, 0);
        assert_eq!(last, 0);
    }

    #[test]
    fn grows_the_last_column_before_the_conflict_column() {
        let plan = plan(76, 14);
        let (name, conflict, last) = widths(&plan);
        assert_eq!(name, 14);
        assert_eq!(conflict, 8);
        assert!(last >= 18);
    }

    #[test]
    fn keeps_all_columns_on_a_wide_terminal() {
        let plan = plan(120, 20);
        let (name, conflict, last) = widths(&plan);
        assert_eq!(name, 20);
        assert_eq!(conflict, 8);
        assert!(last > 40);
    }
}
