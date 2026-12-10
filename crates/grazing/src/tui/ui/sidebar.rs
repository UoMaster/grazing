use crate::tui::app::{App, SideRow};
use crate::tui::data::{ColorSet, workspace_badge, workspace_color};
use crate::tui::hit::{Hit, HitAction, ScrollArea};
use crate::tui::theme::{THEME, Theme};
use crate::tui::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    if area.width == 0 {
        return;
    }
    let theme = THEME;
    widgets::fill(buf, area, Style::new().bg(theme.sidebar));
    let content = Rect::new(area.x, area.y, area.width.saturating_sub(1), area.height);
    for y in area.y..area.bottom() {
        buf[(area.right() - 1, y)]
            .set_symbol("│")
            .set_style(Style::new().fg(theme.surface_hi).bg(theme.sidebar));
    }
    let header = Style::new()
        .fg(theme.accent)
        .bg(theme.sidebar)
        .add_modifier(Modifier::BOLD);
    widgets::put(
        buf,
        content.x + 1,
        content.y,
        content.width - 1,
        "grazing",
        header,
    );
    widgets::put_right(
        buf,
        Rect::new(content.x, content.y, content.width.saturating_sub(1), 1),
        content.y,
        &format!("v{}", env!("CARGO_PKG_VERSION")),
        Style::new().fg(theme.faint).bg(theme.sidebar),
    );
    if content.height >= 2 {
        let filter = Rect::new(content.x, content.y + 1, content.width, 1);
        if app.filter_active {
            widgets::field(buf, filter, &app.sidebar_filter, true, &theme);
        } else if app.sidebar_filter.is_empty() {
            widgets::put(
                buf,
                filter.x,
                filter.y,
                filter.width,
                " / filter",
                Style::new().fg(theme.faint).bg(theme.sidebar),
            );
        } else {
            let text = format!(" / {}", app.sidebar_filter.value);
            widgets::put(
                buf,
                filter.x,
                filter.y,
                filter.width,
                &text,
                Style::new().fg(theme.dim).bg(theme.sidebar),
            );
        }
        hits.push(Hit::new(filter, HitAction::SidebarFilter));
    }
    let mut body_y = content.y + 2;
    if content.height >= 3 {
        widgets::hline(
            buf,
            Rect::new(content.x, content.y + 2, content.width, 1),
            content.y + 2,
            Style::new().fg(theme.surface_hi).bg(theme.sidebar),
        );
        body_y += 1;
    }
    if body_y >= content.bottom() {
        return;
    }
    let body = Rect::new(content.x, body_y, content.width, content.bottom() - body_y);
    render_workspaces(app, body, buf, hits, &theme);
}

fn render_workspaces(
    app: &mut App,
    area: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    if area.height == 0 {
        return;
    }
    hits.push(Hit::new(area, HitAction::Scroll(ScrollArea::Sidebar)));
    let rows = app.sidebar_rows();
    let heights = rows
        .iter()
        .map(|row| match row {
            SideRow::Group(_) => 1usize,
            SideRow::Workspace(_) => 2,
        })
        .collect::<Vec<_>>();
    let total = heights.iter().sum::<usize>();
    let view = area.height as usize;
    let max_scroll = total.saturating_sub(view);
    app.sidebar_scroll = app.sidebar_scroll.min(max_scroll);
    let mut offsets = Vec::with_capacity(rows.len());
    let mut cursor = 0usize;
    for height in &heights {
        offsets.push(cursor);
        cursor += height;
    }
    let selected = app.selected.clone();
    let mut selected_offset = None;
    for (index, row) in rows.iter().enumerate() {
        if let SideRow::Workspace(id) = row
            && Some(id) == selected.as_ref()
        {
            selected_offset = Some((offsets[index], heights[index]));
        }
    }
    if let Some((offset, height)) = selected_offset {
        if offset < app.sidebar_scroll {
            app.sidebar_scroll = offset;
        } else if offset + height > app.sidebar_scroll + view {
            app.sidebar_scroll = offset + height - view;
        }
        app.sidebar_scroll = app.sidebar_scroll.min(max_scroll);
    }
    let snapped = offsets
        .iter()
        .copied()
        .take_while(|offset| *offset <= app.sidebar_scroll)
        .last()
        .unwrap_or(0);
    app.sidebar_scroll = snapped;
    let colors = colors();
    let mut y = area.y;
    for (index, row) in rows.iter().enumerate() {
        if offsets[index] < snapped {
            continue;
        }
        if y >= area.bottom() {
            break;
        }
        match row {
            SideRow::Group(group) => {
                let rect = Rect::new(area.x, y, area.width, 1);
                widgets::fill(buf, rect, Style::new().bg(theme.sidebar));
                let marker = if group.collapsed { "▸" } else { "▾" };
                widgets::put(
                    buf,
                    rect.x + 1,
                    y,
                    rect.width.saturating_sub(1),
                    &format!("{marker} {}", group.label),
                    Style::new()
                        .fg(theme.dim)
                        .bg(theme.sidebar)
                        .add_modifier(Modifier::BOLD),
                );
                widgets::put_right(
                    buf,
                    rect,
                    y,
                    &group.count.to_string(),
                    Style::new().fg(theme.faint).bg(theme.sidebar),
                );
                hits.push(Hit::new(rect, HitAction::Group(group.key.clone())));
                y += 1;
            }
            SideRow::Workspace(id) => {
                let Some(details) = app.workspace_by_id(id) else {
                    continue;
                };
                let snapshot = app.snapshots.get(id);
                let selected = app.selected.as_deref() == Some(id.as_str());
                let height = 2.min(area.bottom().saturating_sub(y)) as usize;
                if height == 0 {
                    break;
                }
                let rect = Rect::new(area.x, y, area.width, height as u16);
                let bg = if selected {
                    theme.selection
                } else {
                    theme.sidebar
                };
                widgets::fill(buf, rect, Style::new().bg(bg));
                let name_style = Style::new()
                    .fg(if selected { theme.text } else { theme.muted })
                    .bg(bg)
                    .add_modifier(Modifier::BOLD);
                let char = if snapshot.is_some() { "●" } else { "○" };
                let color = workspace_color(details, snapshot, colors);
                widgets::put(
                    buf,
                    rect.x + 1,
                    y,
                    rect.width.saturating_sub(1),
                    char,
                    Style::new().fg(color).bg(bg),
                );
                let badge = workspace_badge(details, snapshot);
                let badge_width = if badge.is_empty() {
                    0
                } else {
                    console::measure_text_width(&badge) as u16 + 1
                };
                let name_width = rect.width.saturating_sub(3 + badge_width).max(6);
                widgets::put(buf, rect.x + 3, y, name_width, &details.name, name_style);
                if !badge.is_empty() {
                    let badge_style = Style::new()
                        .fg(if badge.contains('⚑') {
                            theme.red
                        } else if badge.contains('Δ') {
                            theme.yellow
                        } else {
                            theme.blue
                        })
                        .bg(bg);
                    widgets::put_right(
                        buf,
                        Rect::new(rect.x, y, rect.width.saturating_sub(1), 1),
                        y,
                        &badge,
                        badge_style,
                    );
                }
                if height >= 2 {
                    let subtitle = sidebar_subtitle(details, rect.width.saturating_sub(3) as usize);
                    widgets::put(
                        buf,
                        rect.x + 3,
                        y + 1,
                        rect.width.saturating_sub(3),
                        &subtitle,
                        Style::new().fg(theme.faint).bg(bg),
                    );
                }
                hits.push(Hit::new(rect, HitAction::Workspace(id.clone())));
                y += height as u16;
            }
        }
    }
}

fn colors() -> ColorSet {
    ColorSet {
        green: THEME.green,
        yellow: THEME.yellow,
        red: THEME.red,
        blue: THEME.blue,
        dim: THEME.dim,
    }
}

fn sidebar_subtitle(details: &crate::details::WorkspaceDetails, width: usize) -> String {
    if let Some(intent) = &details.intent {
        return crate::tui::input::fit(&format!("↳ {intent}"), width);
    }
    if details.projects.is_empty() {
        return "no projects".to_string();
    }
    let mut text = String::new();
    for (index, project) in details.projects.iter().enumerate() {
        let part = if index == 0 {
            project.name.clone()
        } else {
            format!(" · {}", project.name)
        };
        let remaining = details.projects.len() - index;
        let suffix = if remaining > 1 {
            format!(" +{remaining}")
        } else {
            String::new()
        };
        if console::measure_text_width(&format!("{text}{part}{suffix}")) > width {
            let suffix = if remaining > 0 {
                format!(" +{remaining}")
            } else {
                String::new()
            };
            let candidate = format!("{text}{suffix}");
            return crate::tui::input::fit(&candidate, width);
        }
        text.push_str(&part);
    }
    crate::tui::input::fit(&text, width)
}
