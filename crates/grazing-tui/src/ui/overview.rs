use crate::app::{App, Command};
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::theme::Theme;
use crate::time::relative_time;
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
            "grazing",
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
            "multi-project git worktrees",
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
        widgets::put(
            buf,
            inner.x + 2,
            inner.y + 5,
            inner.width.saturating_sub(2),
            "?   keys",
            Style::new().fg(theme.overlay1).bg(theme.bg),
        );
        let hit = Rect::new(inner.x + 1, inner.y + 4, inner.width.saturating_sub(2), 1);
        hits.push(Hit::new(hit, HitAction::Footer(Command::NewWorkspace)));
    }
}

fn render_header(app: &App, area: Rect, buf: &mut Buffer, _hits: &mut Vec<Hit>, theme: &Theme) {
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
    let agents = if details.agents && area.width >= 60 {
        "AGENTS"
    } else {
        ""
    };
    let agents_width = console::measure_text_width(agents) as u16;
    let branch_x = area.x + 4 + reference_width;
    let branch_room = area
        .right()
        .saturating_sub(branch_x + agents_width + if agents_width > 0 { 3 } else { 0 });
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
    if agents_width > 0 {
        widgets::put_right(
            buf,
            Rect::new(area.x, area.y, area.width.saturating_sub(2), 1),
            area.y,
            agents,
            Style::new().fg(theme.accent).bg(theme.bg),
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
        format!(
            "{} project{}",
            details.projects.len(),
            if details.projects.len() == 1 { "" } else { "s" }
        )
    };
    widgets::put(
        buf,
        area.x + 2,
        area.y + 1,
        area.width.saturating_sub(4),
        &second,
        Style::new()
            .fg(
                if app
                    .snapshot_errors
                    .contains_key(app.selected.as_deref().unwrap_or(""))
                {
                    theme.red
                } else {
                    theme.subtext0
                },
            )
            .bg(theme.bg),
    );
    if area.height >= 4 {
        let path = util::display_path(Path::new(&details.path));
        let source = util::display_path(Path::new(&details.source));
        let text = format!("{path}  ·  source {source}");
        widgets::put(
            buf,
            area.x + 2,
            area.y + 2,
            area.width.saturating_sub(4),
            &text,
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

fn render_detail(app: &App, area: Rect, buf: &mut Buffer, theme: &Theme) {
    widgets::hline(
        buf,
        area,
        area.y,
        Style::new().fg(theme.surface1).bg(theme.bg),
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
        area.x + 2,
        area.y + 1,
        area.width.saturating_sub(4),
        &format!("{}  {path}", project.name),
        Style::new()
            .fg(theme.accent)
            .bg(theme.bg)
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
        .unwrap_or_else(|| "detached".to_string());
    let base = status
        .and_then(|status| status.base.clone())
        .or_else(|| project.base.clone())
        .unwrap_or_else(|| "-".to_string());
    let text = match status {
        Some(status) => format!("{} · base {} · {}", branch, base, string_status(status)),
        None => format!("{branch} · base {base} · {} changes", project.changes),
    };
    let warn = status.is_some_and(|status| {
        status.conflicts > 0 || status.error.is_some() || status.base_error.is_some()
    });
    widgets::put(
        buf,
        area.x + 2,
        area.y + 2,
        area.width.saturating_sub(4),
        &text,
        Style::new()
            .fg(if warn { theme.red } else { theme.subtext0 })
            .bg(theme.bg),
    );
    if area.height >= 4 {
        let text = if let Some(status) = status {
            if let Some(error) = status.error.as_ref().or(status.base_error.as_ref()) {
                format!("! {error}")
            } else if let Some(commit) = &status.last_commit {
                format!(
                    "last {} {} · {}",
                    &commit.hash[..commit.hash.len().min(7)],
                    commit.subject,
                    relative_time(commit.timestamp)
                )
            } else {
                "no commits".to_string()
            }
        } else {
            "inspecting workspace…".to_string()
        };
        widgets::put(
            buf,
            area.x + 2,
            area.y + 3,
            area.width.saturating_sub(4),
            &text,
            Style::new()
                .fg(
                    if status
                        .is_some_and(|status| status.error.is_some() || status.base_error.is_some())
                    {
                        theme.red
                    } else {
                        theme.overlay1
                    },
                )
                .bg(theme.bg),
        );
    }
}

fn string_status(status: &ProjectStatus) -> String {
    if !status.present {
        return "worktree is missing".to_string();
    }
    let mut parts = Vec::new();
    if status.dirty == 0 {
        parts.push("clean".to_string());
    } else {
        parts.push(format!("{} changes", status.dirty));
    }
    if status.conflicts > 0 {
        parts.push(format!(
            "{} conflict{}",
            status.conflicts,
            if status.conflicts == 1 { "" } else { "s" }
        ));
    }
    if status.ahead.unwrap_or(0) > 0 {
        parts.push(format!("ahead {}", status.ahead.unwrap_or(0)));
    }
    if status.behind.unwrap_or(0) > 0 {
        parts.push(format!("pull {}", status.behind.unwrap_or(0)));
    }
    if status.unpushed.unwrap_or(0) > 0 {
        parts.push(format!("push {}", status.unpushed.unwrap_or(0)));
    }
    if let Some(error) = status.error.as_ref().or(status.base_error.as_ref()) {
        parts.push(format!("! {error}"));
    }
    parts.join(" · ")
}
