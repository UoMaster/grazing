use crate::app::{App, Command};
use crate::hit::{Hit, HitAction};
use crate::theme::Theme;
use crate::ui::design;
use crate::ui::widgets;
use crate::util;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use std::path::Path;

mod detail;
mod table;

const DETAIL_HEIGHT: u16 = 5;

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    if app.selected.as_ref().is_none() || app.selected_details().is_none() {
        render_empty(app, area, buf, hits);
        return;
    }
    let theme = app.theme;
    let (header_height, lines) = header_plan(area.height);
    render_header(
        app,
        Rect::new(area.x, area.y, area.width, header_height),
        lines,
        buf,
        &theme,
    );
    if area.height <= header_height {
        return;
    }
    let mut available = area.height - header_height;
    let mut body_y = area.y + header_height;
    if app.selected_runtime().is_some() && available >= 8 {
        super::runtime::render_overview_strip(
            app,
            Rect::new(area.x, body_y, area.width, 1),
            buf,
            hits,
        );
        available -= 2;
        body_y += 2;
    }
    let rows = table::row_count(app) as u16;
    if rows == 0 {
        let body = Rect::new(area.x, body_y, area.width, available);
        let sub = format!("a {}", app.t("Add project"));
        widgets::center_lines(
            buf,
            body,
            &[
                (
                    app.t("No projects in this workspace · press a to add one"),
                    Style::new().fg(theme.text_muted()).bg(theme.page()),
                ),
                (&sub, Style::new().fg(theme.text_faint()).bg(theme.page())),
            ],
        );
        return;
    }
    let table_desired = rows.saturating_add(1);
    if available >= table_desired + design::SECTION_GAP + DETAIL_HEIGHT {
        let table = Rect::new(area.x, body_y, area.width, table_desired);
        table::render(app, table, buf, hits, &theme);
        let detail = Rect::new(
            area.x,
            table.bottom() + design::SECTION_GAP,
            area.width,
            DETAIL_HEIGHT,
        );
        detail::render(app, detail, buf, &theme);
    } else if available >= 3 + DETAIL_HEIGHT {
        let table_height = available - DETAIL_HEIGHT;
        let table = Rect::new(area.x, body_y, area.width, table_height);
        table::render(app, table, buf, hits, &theme);
        let detail = Rect::new(
            area.x,
            area.bottom().saturating_sub(DETAIL_HEIGHT),
            area.width,
            DETAIL_HEIGHT,
        );
        detail::render(app, detail, buf, &theme);
    } else {
        let table = Rect::new(area.x, body_y, area.width, available);
        table::render(app, table, buf, hits, &theme);
    }
}

fn header_plan(height: u16) -> (u16, usize) {
    if height >= 24 {
        (6, 4)
    } else if height >= 12 {
        (5, 3)
    } else if height >= 7 {
        (3, 2)
    } else if height >= 4 {
        (2, 1)
    } else {
        (1, 1)
    }
}

fn render_empty(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let width = area.width.saturating_sub(design::MODAL_MARGIN_X).min(56);
    let height = area.height.saturating_sub(design::MODAL_MARGIN_Y).min(9);
    if width < 12 || height < 4 {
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
        let title_style = Style::new()
            .fg(theme.accent_color())
            .bg(theme.page())
            .add_modifier(Modifier::BOLD);
        let muted = Style::new().fg(theme.text_muted()).bg(theme.page());
        let primary = Style::new().fg(theme.text_primary()).bg(theme.page());
        let key_style = Style::new()
            .fg(theme.accent_color())
            .bg(theme.page())
            .add_modifier(Modifier::BOLD);
        let action = app.t("Create your first workspace");
        let keys = app.t("Keys");
        let put_hint = |buf: &mut Buffer, y: u16, key: &str, label: &str, style: Style| {
            widgets::put(buf, x, y, 1, key, key_style);
            widgets::put(
                buf,
                x + 2,
                y,
                max.saturating_sub(2),
                &format!("  {label}"),
                style,
            );
        };
        if inner.height >= 7 {
            widgets::put(buf, x, inner.y + 1, max, "grazing", title_style);
            widgets::put(
                buf,
                x,
                inner.y + 2,
                max,
                app.t("Multi-project Git worktrees"),
                muted,
            );
            let action_y = inner.y + 4;
            put_hint(buf, action_y, "n", action, primary);
            let hit = Rect::new(inner.x, action_y, inner.width, 1);
            hits.push(Hit::new(hit, HitAction::Footer(Command::NewWorkspace)));
            put_hint(buf, inner.y + 6, "?", keys, muted);
        } else {
            widgets::put(buf, x, inner.y, max, "grazing", title_style);
            if inner.height >= 2 {
                widgets::put(
                    buf,
                    x,
                    inner.y + 1,
                    max,
                    app.t("Multi-project Git worktrees"),
                    muted,
                );
            }
            let action_y = inner.y + 2.min(inner.height.saturating_sub(1));
            if action_y < inner.bottom() {
                put_hint(buf, action_y, "n", action, primary);
                let hit = Rect::new(inner.x, action_y, inner.width, 1);
                hits.push(Hit::new(hit, HitAction::Footer(Command::NewWorkspace)));
            }
            if inner.height >= 4 {
                put_hint(buf, inner.y + 3, "?", keys, muted);
            }
        }
    }
}

fn render_header(app: &App, area: Rect, lines: usize, buf: &mut Buffer, theme: &Theme) {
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
    let branch_x = page_x + reference_width + design::INLINE_GAP;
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
    if lines >= 2 && area.height >= 2 {
        let error = app
            .selected
            .as_ref()
            .and_then(|id| app.snapshot_errors.get(id));
        let second = if let Some(error) = error {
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
                .fg(if error.is_some() {
                    theme.danger()
                } else {
                    theme.text_secondary()
                })
                .bg(theme.page()),
        );
    }
    if lines >= 3 && area.height >= 3 {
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
    if lines >= 4 && area.height >= 4 {
        widgets::put(
            buf,
            page_x,
            area.y + 3,
            page_width,
            app.t("Ahead/behind vs local base ref (not fetched) · F fetch"),
            Style::new().fg(theme.text_faint()).bg(theme.page()),
        );
    }
    let rule_y = area.bottom().saturating_sub(1);
    if area.height >= 2 {
        widgets::hline(
            buf,
            Rect::new(page_x, rule_y, page_width, 1),
            rule_y,
            Style::new().fg(theme.divider()).bg(theme.page()),
        );
    }
}
