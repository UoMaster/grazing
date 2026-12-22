use crate::app::{App, Focus, SideRow};
use crate::data::{BadgeKind, ColorSet, workspace_badge, workspace_color};
use crate::format::format_bytes;
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::theme::Theme;
use crate::ui::design;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

mod subtitle;

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    if area.width == 0 {
        return;
    }
    let theme = app.theme;
    widgets::fill(buf, area, Style::new().bg(theme.sidebar()));
    let content = Rect::new(
        area.x,
        area.y,
        area.width.saturating_sub(design::SIDEBAR_PAD),
        area.height,
    );
    for y in area.y..area.bottom() {
        buf[(area.right() - 1, y)]
            .set_symbol("│")
            .set_style(Style::new().fg(theme.divider()).bg(theme.sidebar()));
    }
    let heading = app.t("Workspaces");
    widgets::put(
        buf,
        content.x + design::SIDEBAR_PAD,
        content.y,
        content.width.saturating_sub(design::SIDEBAR_PAD * 2),
        heading,
        Style::new().fg(theme.text_muted()).bg(theme.sidebar()),
    );
    if content.width >= 30 {
        widgets::put_right(
            buf,
            Rect::new(
                content.x,
                content.y,
                content.width.saturating_sub(design::SIDEBAR_PAD),
                1,
            ),
            content.y,
            &format!("v{}", env!("CARGO_PKG_VERSION")),
            Style::new().fg(theme.text_faint()).bg(theme.sidebar()),
        );
    }
    if content.height >= 2 {
        let row = Rect::new(
            content.x + design::SIDEBAR_PAD,
            content.y + 1,
            content.width.saturating_sub(design::SIDEBAR_PAD * 2),
            1,
        );
        if app.filter_active {
            widgets::put(
                buf,
                row.x,
                row.y,
                1,
                "/",
                Style::new().fg(theme.accent_color()).bg(theme.sidebar()),
            );
            let field = Rect::new(row.x + 1, row.y, row.width.saturating_sub(1), 1);
            widgets::field(buf, field, &app.sidebar_filter, true, &theme);
        } else if app.sidebar_filter.is_empty() {
            widgets::put(
                buf,
                row.x,
                row.y,
                row.width,
                &format!("/ {}", app.t("Filter")),
                Style::new().fg(theme.text_faint()).bg(theme.sidebar()),
            );
        } else {
            let text = format!("/ {}", app.sidebar_filter.value);
            widgets::put(
                buf,
                row.x,
                row.y,
                row.width,
                &text,
                Style::new().fg(theme.text_muted()).bg(theme.sidebar()),
            );
        }
        hits.push(Hit::new(row, HitAction::SidebarFilter));
    }
    let mut body_y = content.y + 2;
    if content.height >= 3 {
        widgets::hline(
            buf,
            Rect::new(content.x, content.y + 2, content.width, 1),
            content.y + 2,
            Style::new().fg(theme.divider()).bg(theme.sidebar()),
        );
        body_y += 1;
    }
    let foot = if content.height >= 8 { 2 } else { 0 };
    if foot > 0 {
        let rule = content.bottom().saturating_sub(2);
        widgets::hline(
            buf,
            Rect::new(content.x, rule, content.width, 1),
            rule,
            Style::new().fg(theme.divider()).bg(theme.sidebar()),
        );
        render_foot(
            app,
            Rect::new(content.x, content.bottom() - 1, content.width, 1),
            buf,
            &theme,
        );
    }
    if body_y + foot >= content.bottom() {
        return;
    }
    let body = Rect::new(
        content.x,
        body_y,
        content.width,
        content.bottom() - body_y - foot,
    );
    render_workspaces(app, body, buf, hits, &theme);
}

fn render_foot(app: &App, area: Rect, buf: &mut Buffer, theme: &Theme) {
    let style = Style::new().fg(theme.text_faint()).bg(theme.sidebar());
    let memory = if app.stats_ready {
        format_bytes(app.usage.runtime.rss)
    } else {
        "…".to_string()
    };
    let disk = if app.disk_ready {
        format_bytes(app.usage.disk.total)
    } else {
        "…".to_string()
    };
    let labeled = app.tr("Mem {value}", &[("value", &memory)]);
    let labeled_disk = app.tr("Disk {value}", &[("value", &disk)]);
    let labeled_width =
        console::measure_text_width(&labeled) + console::measure_text_width(&labeled_disk) + 3;
    let (left, right) = if labeled_width <= area.width as usize {
        (labeled, labeled_disk)
    } else {
        (memory, disk)
    };
    let left_room = area
        .width
        .saturating_sub(console::measure_text_width(&right) as u16 + 2);
    widgets::put(
        buf,
        area.x + design::SIDEBAR_PAD,
        area.y,
        left_room,
        &left,
        style,
    );
    widgets::put_right(
        buf,
        Rect::new(
            area.x,
            area.y,
            area.width.saturating_sub(design::SIDEBAR_PAD),
            1,
        ),
        area.y,
        &right,
        style,
    );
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
    if rows.is_empty() {
        let text = if app.sidebar_filter.value.trim().is_empty() {
            app.t("No projects")
        } else {
            app.t("No matches")
        };
        widgets::put(
            buf,
            area.x + design::SIDEBAR_PAD,
            area.y,
            area.width.saturating_sub(design::SIDEBAR_PAD * 2),
            text,
            Style::new().fg(theme.text_faint()).bg(theme.sidebar()),
        );
        return;
    }
    let workspace_rows = rows
        .iter()
        .filter(|row| matches!(row, SideRow::Workspace(_)))
        .count();
    let group_rows = rows.len() - workspace_rows;
    let row_height = if workspace_rows * 2 + group_rows <= area.height as usize {
        2usize
    } else {
        1usize
    };
    let heights = rows
        .iter()
        .map(|row| match row {
            SideRow::Group(_) => 1usize,
            SideRow::Workspace(_) => row_height,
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
    let colors = colors(*theme);
    let pane_focused = app.focus == Focus::Sidebar;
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
                widgets::fill(buf, rect, Style::new().bg(theme.sidebar()));
                let marker = if group.collapsed { "▸" } else { "▾" };
                widgets::put(
                    buf,
                    rect.x + design::SIDEBAR_PAD,
                    y,
                    rect.width.saturating_sub(1),
                    &format!("{marker} {}", group.label),
                    Style::new()
                        .fg(theme.text_muted())
                        .bg(theme.sidebar())
                        .add_modifier(Modifier::BOLD),
                );
                widgets::put_right(
                    buf,
                    Rect::new(rect.x, y, rect.width.saturating_sub(1), 1),
                    y,
                    &group.count.to_string(),
                    Style::new().fg(theme.text_faint()).bg(theme.sidebar()),
                );
                hits.push(Hit::new(rect, HitAction::Group(group.key.clone())));
                y += 1;
            }
            SideRow::Workspace(id) => {
                let Some(details) = app.workspace_by_id(id) else {
                    continue;
                };
                let selected = app.selected.as_deref() == Some(id.as_str());
                let snapshot = app.snapshots.get(id).filter(|snapshot| {
                    selected || snapshot.loaded_at.elapsed() <= std::time::Duration::from_secs(30)
                });
                let height = row_height.min(area.bottom().saturating_sub(y) as usize);
                if height == 0 {
                    break;
                }
                let rect = Rect::new(area.x, y, area.width, height as u16);
                let bg = if selected {
                    if pane_focused {
                        theme.selection()
                    } else {
                        theme.active_row_bg
                    }
                } else {
                    theme.sidebar()
                };
                let selected_fg = if pane_focused {
                    theme.selection_fg()
                } else {
                    theme.text_primary()
                };
                widgets::fill(buf, rect, Style::new().bg(bg));
                widgets::put(
                    buf,
                    rect.x + design::SIDEBAR_PAD,
                    y,
                    1,
                    if selected { "▸" } else { " " },
                    Style::new().fg(selected_fg).bg(bg),
                );
                let name_style = Style::new()
                    .fg(if selected {
                        selected_fg
                    } else {
                        theme.text_secondary()
                    })
                    .bg(bg)
                    .add_modifier(Modifier::BOLD);
                let char = if snapshot.is_some() { "●" } else { "○" };
                let color = workspace_color(details, snapshot, colors);
                widgets::put(
                    buf,
                    rect.x + design::SIDEBAR_PAD + 2,
                    y,
                    rect.width.saturating_sub(1),
                    char,
                    Style::new().fg(color).bg(bg),
                );
                let runtime_badge = super::runtime::sidebar_badge(app, id);
                let git_badge = workspace_badge(app.lang, details, snapshot);
                let git_width = git_badge
                    .as_ref()
                    .map(|(text, _)| console::measure_text_width(text) as u16 + 1)
                    .unwrap_or(0);
                let subtitle_room = rect.width.saturating_sub(6 + git_width);
                let row2_git = runtime_badge.is_some()
                    && height >= 2
                    && git_badge.is_some()
                    && subtitle_room >= design::SIDEBAR_SUBTITLE_MIN_WIDTH;
                let row1_git = if runtime_badge.is_some() {
                    None
                } else {
                    git_badge.as_ref()
                };
                let badge_width = if let Some(badge) = &runtime_badge {
                    console::measure_text_width(&badge.text) as u16 + 1
                } else {
                    git_width
                };
                let name_width = rect
                    .width
                    .saturating_sub(design::SIDEBAR_PAD * 2 + 4 + badge_width);
                widgets::put(
                    buf,
                    rect.x + design::SIDEBAR_PAD + 3,
                    y,
                    name_width,
                    &details.name,
                    name_style,
                );
                if let Some(badge) = &runtime_badge {
                    widgets::put_right(
                        buf,
                        Rect::new(rect.x, y, rect.width.saturating_sub(1), 1),
                        y,
                        &badge.text,
                        super::runtime::badge_style(badge.tone, theme),
                    );
                } else if let Some((text, kind)) = row1_git {
                    widgets::put_right(
                        buf,
                        Rect::new(rect.x, y, rect.width.saturating_sub(1), 1),
                        y,
                        text,
                        git_badge_style(*kind, bg, theme),
                    );
                }
                if height >= 2 {
                    let (subtitle_width, render_width) = if row2_git {
                        (subtitle_room as usize, subtitle_room)
                    } else {
                        (
                            rect.width.saturating_sub(design::SIDEBAR_PAD * 2 + 1) as usize,
                            rect.width.saturating_sub(design::SIDEBAR_PAD + 3),
                        )
                    };
                    let subtitle = subtitle::sidebar_subtitle(app, details, subtitle_width);
                    widgets::put(
                        buf,
                        rect.x + design::SIDEBAR_PAD + 3,
                        y + 1,
                        render_width,
                        &subtitle,
                        Style::new()
                            .fg(if selected {
                                if pane_focused {
                                    theme.selection_fg()
                                } else {
                                    theme.text_secondary()
                                }
                            } else {
                                theme.text_faint()
                            })
                            .bg(bg),
                    );
                    if row2_git && let Some((text, kind)) = git_badge.as_ref() {
                        widgets::put_right(
                            buf,
                            Rect::new(rect.x, y + 1, rect.width.saturating_sub(1), 1),
                            y + 1,
                            text,
                            git_badge_style(*kind, bg, theme),
                        );
                    }
                }
                hits.push(Hit::new(rect, HitAction::Workspace(id.clone())));
                y += height as u16;
            }
        }
    }
    if total > view {
        let offset = total.saturating_sub(app.sidebar_scroll + view);
        widgets::scrollbar(
            buf,
            Rect::new(area.right().saturating_sub(1), area.y, 1, area.height),
            offset,
            total - view,
            theme,
        );
    }
}

fn colors(theme: Theme) -> ColorSet {
    ColorSet {
        green: theme.success(),
        yellow: theme.warning(),
        red: theme.danger(),
        blue: theme.info(),
        dim: theme.text_muted(),
    }
}

fn git_badge_style(kind: BadgeKind, bg: ratatui::style::Color, theme: &Theme) -> Style {
    let color = match kind {
        BadgeKind::Red => theme.danger(),
        BadgeKind::Yellow => theme.warning(),
        BadgeKind::Blue => theme.info(),
    };
    Style::new().fg(color).bg(bg)
}
