use crate::app::App;
use crate::theme::Theme;
use crate::time::relative_time;
use crate::ui::design;
use crate::ui::widgets;
use crate::util;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use std::path::Path;

pub(super) fn render(app: &App, area: Rect, buf: &mut Buffer, theme: &Theme) {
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
    let name = &project.name;
    let name_width = console::measure_text_width(name) as u16;
    widgets::put(
        buf,
        page_x,
        area.y + 1,
        page_width,
        name,
        Style::new()
            .fg(theme.text_primary())
            .bg(theme.page())
            .add_modifier(Modifier::BOLD),
    );
    if page_width > name_width + design::INLINE_GAP {
        let path = util::display_path(Path::new(&project.worktree));
        widgets::put(
            buf,
            page_x + name_width + design::INLINE_GAP,
            area.y + 1,
            page_width.saturating_sub(name_width + design::INLINE_GAP),
            &path,
            Style::new().fg(theme.text_muted()).bg(theme.page()),
        );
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
    if area.height >= 3 {
        let changes = match status {
            Some(status) if !status.present => app.t("Worktree is missing").to_string(),
            Some(status) if status.dirty == 0 => app.t("Clean").to_string(),
            Some(status) => {
                let count = status.dirty.to_string();
                let staged = status.staged.to_string();
                let unstaged = status.unstaged.to_string();
                let untracked = status.untracked.to_string();
                app.tr(
                    "{changes} changes (staged {staged} · unstaged {unstaged} · untracked {untracked})",
                    &[
                        ("changes", &count),
                        ("staged", &staged),
                        ("unstaged", &unstaged),
                        ("untracked", &untracked),
                    ],
                )
            }
            None => {
                let changes = project.changes.to_string();
                app.tr("{changes} changes", &[("changes", &changes)])
            }
        };
        let line = app.tr(
            "{branch} · base {base} · {status}",
            &[("branch", &branch), ("base", &base), ("status", &changes)],
        );
        let missing = status.is_some_and(|status| !status.present);
        widgets::put(
            buf,
            page_x,
            area.y + 2,
            page_width,
            &line,
            Style::new()
                .fg(if missing {
                    theme.danger()
                } else {
                    theme.text_secondary()
                })
                .bg(theme.page()),
        );
    }
    if area.height < 4 {
        return;
    }
    match status {
        Some(status) => {
            let mut parts = Vec::new();
            if let Some(error) = status.error.as_ref().or(status.base_error.as_ref()) {
                parts.push(format!("! {error}"));
            } else {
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
            }
            let warn =
                status.conflicts > 0 || status.error.is_some() || status.base_error.is_some();
            let text = parts.join(" · ");
            widgets::put(
                buf,
                page_x,
                area.y + 3,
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
        }
        None => {
            widgets::put(
                buf,
                page_x,
                area.y + 3,
                page_width,
                app.t("Inspecting workspace…"),
                Style::new().fg(theme.text_faint()).bg(theme.page()),
            );
        }
    }
    if area.height >= 5 {
        let (text, color) = match status {
            Some(status) => {
                if let Some(error) = status.error.as_ref().or(status.base_error.as_ref()) {
                    (format!("! {error}"), theme.danger())
                } else if let Some(commit) = &status.last_commit {
                    (
                        app.tr(
                            "Last {hash} {subject} · {when}",
                            &[
                                ("hash", &commit.hash[..commit.hash.len().min(7)]),
                                ("subject", &commit.subject),
                                ("when", &relative_time(app.lang, commit.timestamp)),
                            ],
                        ),
                        theme.text_muted(),
                    )
                } else {
                    (app.t("No commits").to_string(), theme.text_muted())
                }
            }
            None => (
                app.t("Inspecting workspace…").to_string(),
                theme.text_faint(),
            ),
        };
        widgets::put(
            buf,
            page_x,
            area.y + 4,
            page_width,
            &text,
            Style::new().fg(color).bg(theme.page()),
        );
    }
}
