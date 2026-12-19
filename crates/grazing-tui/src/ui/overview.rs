use crate::app::{App, Command};
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::theme::Theme;
use crate::time::relative_time;
use crate::ui::design;
use crate::ui::widgets;
use crate::util;
use grazing_schema::ProjectStatus;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use std::path::Path;

mod table;

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    if app.selected.as_ref().is_none() || app.selected_details().is_none() {
        render_empty(app, area, buf, hits);
        return;
    }
    let theme = app.theme;
    let header_height = if area.height >= 26 {
        5
    } else if area.height >= 10 {
        4
    } else {
        3
    };
    render_header(
        app,
        Rect::new(area.x, area.y, area.width, header_height),
        buf,
        hits,
        &theme,
    );
    if area.height <= header_height + 1 {
        return;
    }
    let detail_height = if area.height >= header_height + 6 {
        4
    } else {
        0
    };
    let table_height = area.height.saturating_sub(header_height + detail_height);
    let table = Rect::new(area.x, area.y + header_height, area.width, table_height);
    table::render(app, table, buf, hits, &theme);
    if detail_height > 0 {
        let detail = Rect::new(
            area.x,
            area.bottom().saturating_sub(detail_height),
            area.width,
            detail_height,
        );
        render_detail(app, detail, buf, &theme);
    }
}

fn render_empty(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let width = area.width.saturating_sub(design::MODAL_MARGIN_X).min(58);
    let height = area.height.saturating_sub(design::MODAL_MARGIN_Y).min(9);
    if width < 8 || height < 3 {
        widgets::center_lines(
            buf,
            area,
            &[(
                app.t("n   Create your first workspace"),
                Style::new()
                    .fg(app.theme.text_primary())
                    .bg(app.theme.page()),
            )],
        );
        return;
    }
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
        Style::new().fg(theme.divider()).bg(theme.page()),
        Style::new().bg(theme.page()),
    ) {
        let x = inner.x + design::PAGE_PAD;
        let max = inner.width.saturating_sub(design::PAGE_PAD * 2);
        let compact = inner.height < 7;
        let top = if compact { inner.y } else { inner.y + 1 };
        widgets::put(
            buf,
            x,
            top,
            max,
            "grazing",
            Style::new()
                .fg(theme.accent_color())
                .bg(theme.page())
                .add_modifier(Modifier::BOLD),
        );
        if inner.height >= 2 {
            widgets::put(
                buf,
                x,
                top + 1,
                max,
                app.t("Multi-project Git worktrees"),
                Style::new().fg(theme.text_muted()).bg(theme.page()),
            );
        }
        let action_y = if compact { top + 2 } else { top + 3 };
        if action_y < inner.bottom() {
            widgets::put(
                buf,
                x,
                action_y,
                max,
                app.t("n   Create your first workspace"),
                Style::new().fg(theme.text_primary()).bg(theme.page()),
            );
            let hit = Rect::new(inner.x, action_y, inner.width, 1);
            hits.push(Hit::new(hit, HitAction::Footer(Command::NewWorkspace)));
        }
        let keys_y = action_y + 1;
        if keys_y < inner.bottom() {
            widgets::put(
                buf,
                x,
                keys_y,
                max,
                app.t("?   Keys"),
                Style::new().fg(theme.text_muted()).bg(theme.page()),
            );
        }
    }
}

fn render_header(app: &App, area: Rect, buf: &mut Buffer, _hits: &mut Vec<Hit>, theme: &Theme) {
    if area.height == 0 {
        return;
    }
    let Some(details) = app.selected_details() else {
        return;
    };
    let page_x = area.x + design::PAGE_PAD;
    let page_width = area.width.saturating_sub(design::PAGE_PAD * 2);
    widgets::put(
        buf,
        page_x,
        area.y,
        page_width,
        &details.reference,
        Style::new()
            .fg(theme.text_primary())
            .bg(theme.page())
            .add_modifier(Modifier::BOLD),
    );
    let reference_width = console::measure_text_width(&details.reference) as u16;
    let agents = if details.agents && area.width >= 60 {
        "AGENTS"
    } else {
        ""
    };
    let agents_width = console::measure_text_width(agents) as u16;
    let branch_x = page_x + reference_width + 2;
    let branch_room = area
        .right()
        .saturating_sub(branch_x + agents_width + if agents_width > 0 { 3 } else { 0 });
    if branch_room >= 7 {
        widgets::put(
            buf,
            branch_x,
            area.y,
            branch_room,
            &app.tr("Branch {branch}", &[("branch", &details.branch)]),
            Style::new().fg(theme.text_muted()).bg(theme.page()),
        );
    }
    if agents_width > 0 {
        widgets::put_right(
            buf,
            Rect::new(page_x, area.y, page_width, 1),
            area.y,
            agents,
            Style::new().fg(theme.accent_color()).bg(theme.page()),
        );
    }
    if area.height < 3 {
        rule(buf, area, theme);
        return;
    }
    let second = if let Some(error) = app
        .selected
        .as_ref()
        .and_then(|id| app.snapshot_errors.get(id))
    {
        format!("! {error}")
    } else if let Some(intent) = &details.intent {
        format!("↳ {intent}")
    } else {
        let count = details.projects.len().to_string();
        if details.projects.len() == 1 {
            app.tr("1 project", &[("count", &count)])
        } else {
            app.tr("{count} projects", &[("count", &count)])
        }
    };
    widgets::put(
        buf,
        page_x,
        area.y + 1,
        page_width,
        &second,
        Style::new()
            .fg(
                if app
                    .snapshot_errors
                    .contains_key(app.selected.as_deref().unwrap_or(""))
                {
                    theme.danger()
                } else {
                    theme.text_secondary()
                },
            )
            .bg(theme.page()),
    );
    if area.height >= 4 {
        let path = util::display_path(Path::new(&details.path));
        let source = util::display_path(Path::new(&details.source));
        let text = format!(
            "{path} · {}",
            app.tr("Source {source}", &[("source", &source)])
        );
        widgets::put(
            buf,
            page_x,
            area.y + 2,
            page_width,
            &text,
            Style::new().fg(theme.text_faint()).bg(theme.page()),
        );
    }
    if area.height >= 5 {
        widgets::put(
            buf,
            page_x,
            area.y + 3,
            page_width,
            app.t("Ahead/behind vs local base ref (not fetched) · F fetch"),
            Style::new().fg(theme.text_faint()).bg(theme.page()),
        );
    }
    rule(buf, area, theme);
}

fn rule(buf: &mut Buffer, area: Rect, theme: &Theme) {
    let y = area.bottom().saturating_sub(1);
    widgets::hline(
        buf,
        Rect::new(
            area.x + design::PAGE_PAD,
            y,
            area.width.saturating_sub(design::PAGE_PAD * 2),
            1,
        ),
        y,
        Style::new().fg(theme.divider()).bg(theme.page()),
    );
}

fn render_detail(app: &App, area: Rect, buf: &mut Buffer, theme: &Theme) {
    let page_x = area.x + design::PAGE_PAD;
    let page_width = area.width.saturating_sub(design::PAGE_PAD * 2);
    widgets::hline(
        buf,
        Rect::new(page_x, area.y, page_width, 1),
        area.y,
        Style::new().fg(theme.divider()).bg(theme.page()),
    );
    let Some(project) = app.selected_project() else {
        return;
    };
    if area.height < 2 {
        return;
    }
    let path = util::display_path(Path::new(&project.worktree));
    widgets::put(
        buf,
        page_x,
        area.y + 1,
        page_width,
        &format!("{}  {path}", project.name),
        Style::new()
            .fg(theme.text_primary())
            .bg(theme.page())
            .add_modifier(Modifier::BOLD),
    );
    if area.height < 3 {
        return;
    }
    let status = app
        .selected_snapshot()
        .and_then(|snapshot| snapshot.project(&project.name));
    let branch = status
        .and_then(|status| status.branch.clone())
        .or_else(|| project.branch.clone())
        .unwrap_or_else(|| app.t("Detached").to_string());
    let base = status
        .and_then(|status| status.base.clone())
        .or_else(|| project.base.clone())
        .unwrap_or_else(|| "-".to_string());
    let text = match status {
        Some(status) => app.tr(
            "{branch} · base {base} · {status}",
            &[
                ("branch", &branch),
                ("base", &base),
                ("status", &string_status(app, status)),
            ],
        ),
        None => {
            let changes = project.changes.to_string();
            app.tr(
                "{branch} · base {base} · {changes} changes",
                &[("branch", &branch), ("base", &base), ("changes", &changes)],
            )
        }
    };
    let warn = status.is_some_and(|status| {
        status.conflicts > 0 || status.error.is_some() || status.base_error.is_some()
    });
    widgets::put(
        buf,
        page_x,
        area.y + 2,
        page_width,
        &text,
        Style::new()
            .fg(if warn {
                theme.danger()
            } else {
                theme.text_secondary()
            })
            .bg(theme.page()),
    );
    if area.height >= 4 {
        let text = if let Some(status) = status {
            if let Some(error) = status.error.as_ref().or(status.base_error.as_ref()) {
                format!("! {error}")
            } else if let Some(commit) = &status.last_commit {
                app.tr(
                    "Last {hash} {subject} · {when}",
                    &[
                        ("hash", &commit.hash[..commit.hash.len().min(7)]),
                        ("subject", &commit.subject),
                        ("when", &relative_time(app.lang, commit.timestamp)),
                    ],
                )
            } else {
                app.t("No commits").to_string()
            }
        } else {
            app.t("Inspecting workspace…").to_string()
        };
        widgets::put(
            buf,
            page_x,
            area.y + 3,
            page_width,
            &text,
            Style::new()
                .fg(
                    if status
                        .is_some_and(|status| status.error.is_some() || status.base_error.is_some())
                    {
                        theme.danger()
                    } else {
                        theme.text_muted()
                    },
                )
                .bg(theme.page()),
        );
    }
}

fn string_status(app: &App, status: &ProjectStatus) -> String {
    if !status.present {
        return app.t("Worktree is missing").to_string();
    }
    let mut parts = Vec::new();
    if status.dirty == 0 {
        parts.push(app.t("Clean").to_string());
    } else {
        let changes = status.dirty.to_string();
        let staged = status.staged.to_string();
        let unstaged = status.unstaged.to_string();
        let untracked = status.untracked.to_string();
        parts.push(app.tr(
            "{changes} changes (staged {staged} · unstaged {unstaged} · untracked {untracked})",
            &[
                ("changes", &changes),
                ("staged", &staged),
                ("unstaged", &unstaged),
                ("untracked", &untracked),
            ],
        ));
    }
    if status.conflicts > 0 {
        let count = status.conflicts.to_string();
        if status.conflicts == 1 {
            parts.push(app.tr("1 conflict", &[("count", &count)]));
        } else {
            parts.push(app.tr("{count} conflicts", &[("count", &count)]));
        }
    }
    if status.ahead.unwrap_or(0) > 0 {
        let count = status.ahead.unwrap_or(0).to_string();
        parts.push(app.tr("Ahead {count}", &[("count", &count)]));
    }
    if status.behind.unwrap_or(0) > 0 {
        let count = status.behind.unwrap_or(0).to_string();
        parts.push(app.tr("Pull {count}", &[("count", &count)]));
    }
    if status.unpushed.unwrap_or(0) > 0 {
        let count = status.unpushed.unwrap_or(0).to_string();
        parts.push(app.tr("Push {count}", &[("count", &count)]));
    }
    if let Some(error) = status.error.as_ref().or(status.base_error.as_ref()) {
        parts.push(format!("! {error}"));
    }
    parts.join(" · ")
}
