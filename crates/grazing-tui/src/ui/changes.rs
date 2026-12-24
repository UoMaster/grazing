use crate::app::{App, Command, Focus};
use crate::data::DiffMode;
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::theme::Theme;
use crate::tree::TreeRow;
use crate::ui::design;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

mod header;
mod patch;

const PANE_HEADER: u16 = 2;

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    if area.height < 2 {
        return;
    }
    let notice = header::diff_notice(app);
    let header_height = if notice.is_some() { 4 } else { 3 };
    if area.height <= header_height {
        return;
    }
    header::render_header(
        app,
        Rect::new(area.x, area.y, area.width, header_height),
        buf,
        hits,
        notice.as_deref(),
        &theme,
    );
    let body = Rect::new(
        area.x + design::PAGE_PAD,
        area.y + header_height,
        area.width.saturating_sub(design::PAGE_PAD * 2),
        area.height - header_height,
    );
    if render_empty(app, body, buf, hits, &theme) {
        return;
    }
    if body.height < 3 || body.width == 0 {
        return;
    }
    if body.width >= 84 && body.height >= 8 {
        let list_width = app.changes.list_width(body.width);
        app.changes.body_x = body.x;
        app.changes.body_width = body.width;
        let list = Rect::new(body.x, body.y, list_width, body.height);
        let patch = Rect::new(
            body.x + list_width + 1,
            body.y,
            body.width.saturating_sub(list_width + 1),
            body.height,
        );
        let dragging = matches!(
            app.mouse_state
                .press
                .as_ref()
                .and_then(|press| press.action.as_ref()),
            Some(HitAction::ResizeList)
        );
        let divider = if dragging {
            theme.accent_color()
        } else {
            theme.divider()
        };
        for y in body.y..body.bottom() {
            buf[(list.right(), y)]
                .set_symbol("│")
                .set_style(Style::new().fg(divider).bg(theme.page()));
        }
        hits.push(Hit::new(
            Rect::new(list.right(), body.y, 1, body.height),
            HitAction::ResizeList,
        ));
        render_list_pane(app, list, buf, hits, &theme);
        patch::render_patch(app, patch, buf, hits, &theme);
    } else {
        app.changes.body_width = 0;
        let max_list = (body.height * 42 / 100)
            .max(4)
            .min(body.height.saturating_sub(3));
        let desired = PANE_HEADER.saturating_add(app.changes.rows.len() as u16);
        let list_height = desired.clamp(4, max_list.max(4));
        let list = Rect::new(body.x, body.y, body.width, list_height);
        let patch = Rect::new(
            body.x,
            body.y + list_height + 1,
            body.width,
            body.height.saturating_sub(list_height + 1),
        );
        widgets::hline(
            buf,
            Rect::new(body.x, list.bottom(), body.width, 1),
            list.bottom(),
            Style::new().fg(theme.divider()).bg(theme.page()),
        );
        render_list_pane(app, list, buf, hits, &theme);
        patch::render_patch(app, patch, buf, hits, &theme);
    }
}

fn render_empty(
    app: &mut App,
    body: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) -> bool {
    if app.changes.snapshot.is_none() {
        hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Files)));
        let (text, color) = if app.changes.loading {
            (
                format!("{} {}", app.spinner(), app.t("Reading diff…")),
                theme.accent_color(),
            )
        } else if let Some(error) = &app.changes.error {
            (format!("! {error}"), theme.danger())
        } else {
            (app.t("No diff loaded").to_string(), theme.text_muted())
        };
        widgets::center_lines(
            buf,
            body,
            &[(&text, Style::new().fg(color).bg(theme.page()))],
        );
        return true;
    }
    let Some(snapshot) = &app.changes.snapshot else {
        return true;
    };
    if !snapshot.files.is_empty() || !snapshot.errors.is_empty() {
        return false;
    }
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Files)));
    let empty = if snapshot.staged > 0 {
        app.t("No unstaged changes")
    } else {
        app.t("No changes · working tree clean")
    };
    widgets::center_lines(
        buf,
        body,
        &[(empty, Style::new().fg(theme.text_muted()).bg(theme.page()))],
    );
    if body.height >= 4 {
        let key = "w/S/b";
        let label = app.t("Mode");
        let key_width = console::measure_text_width(key) as u16;
        let width = key_width + 1 + console::measure_text_width(label) as u16;
        let x = body.x + body.width.saturating_sub(width) / 2;
        let y = body.y + body.height / 2 + 1;
        if y < body.bottom() {
            widgets::put(
                buf,
                x,
                y,
                key_width,
                key,
                Style::new()
                    .fg(theme.accent_color())
                    .bg(theme.page())
                    .add_modifier(Modifier::BOLD),
            );
            widgets::put(
                buf,
                x + key_width + 1,
                y,
                console::measure_text_width(label) as u16,
                label,
                Style::new().fg(theme.text_muted()).bg(theme.page()),
            );
        }
    }
    true
}

fn render_list_pane(
    app: &mut App,
    area: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    if area.height <= PANE_HEADER {
        render_list(app, area, buf, hits, theme);
        return;
    }
    widgets::put(
        buf,
        area.x,
        area.y,
        area.width,
        app.t("Files"),
        Style::new()
            .fg(theme.text_muted())
            .bg(theme.page())
            .add_modifier(Modifier::BOLD),
    );
    widgets::hline(
        buf,
        Rect::new(area.x, area.y + 1, area.width, 1),
        area.y + 1,
        Style::new().fg(theme.divider()).bg(theme.page()),
    );
    let body = Rect::new(
        area.x,
        area.y + PANE_HEADER,
        area.width,
        area.height - PANE_HEADER,
    );
    render_list(app, body, buf, hits, theme);
}

fn render_list(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>, theme: &Theme) {
    if area.height == 0 {
        return;
    }
    let body = area;
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Files)));
    let view = body.height as usize;
    if view == 0 {
        return;
    }
    app.changes.clamp_scroll(view);
    let state = &app.changes;
    let scroll = state.scroll;
    let cursor = state.cursor;
    let list_focused = app.focus == Focus::Main && !app.changes.patch_focus;
    let show_stats = area.width >= 40;
    let mut y = body.y;
    for (offset, row) in state.rows.iter().skip(scroll).take(view).enumerate() {
        if y >= body.bottom() {
            break;
        }
        let index = scroll + offset;
        let selected = index == cursor;
        let bg = if selected {
            if list_focused {
                theme.selection()
            } else {
                theme.active_row_bg
            }
        } else {
            theme.page()
        };
        let selected_fg = if list_focused {
            theme.selection_fg()
        } else {
            theme.text_primary()
        };
        let row_fg = if selected {
            selected_fg
        } else {
            theme.text_secondary()
        };
        let rect = Rect::new(area.x, y, area.width, 1);
        widgets::fill(buf, rect, Style::new().bg(bg));
        widgets::put(
            buf,
            area.x,
            y,
            1,
            if selected { "▸" } else { " " },
            Style::new().fg(selected_fg).bg(bg),
        );
        let depth = row.depth();
        let base = 2usize
            .saturating_add(depth.saturating_mul(2))
            .min((area.width as usize).saturating_sub(6));
        let base = base as u16;
        match row {
            TreeRow::Dir(dir) => {
                let arrow = if dir.collapsed { "▸" } else { "▾" };
                widgets::put(
                    buf,
                    area.x + base,
                    y,
                    1,
                    arrow,
                    Style::new()
                        .fg(if selected {
                            selected_fg
                        } else {
                            theme.text_muted()
                        })
                        .bg(bg),
                );
                let stats = format!("+{} −{}", dir.additions, dir.deletions);
                let stats_width = if show_stats {
                    console::measure_text_width(&stats).min(18) as u16 + 2
                } else {
                    0
                };
                let label_x = area.x + base + 2;
                let label_width = area.width.saturating_sub(base + 2 + stats_width).max(1);
                let label_text = widgets::elide_start(&dir.label, label_width as usize);
                widgets::put(
                    buf,
                    label_x,
                    y,
                    label_width,
                    &label_text,
                    Style::new().fg(row_fg).bg(bg).add_modifier(Modifier::BOLD),
                );
                if show_stats {
                    widgets::put_right(
                        buf,
                        Rect::new(area.x, y, area.width.saturating_sub(2), 1),
                        y,
                        &stats,
                        Style::new()
                            .fg(if selected {
                                selected_fg
                            } else {
                                theme.text_muted()
                            })
                            .bg(bg),
                    );
                }
            }
            TreeRow::File(file) => {
                let stats = if file.binary {
                    app.t("Binary").to_string()
                } else if file.too_large {
                    app.t("Large").to_string()
                } else {
                    format!("+{} −{}", file.additions, file.deletions)
                };
                let stats_width = if show_stats {
                    console::measure_text_width(&stats).min(18) as u16 + 2
                } else {
                    0
                };
                let label_x = area.x + base + 2;
                let path_width = area.width.saturating_sub(base + 2 + stats_width).max(1);
                let display = if let Some(old) = &file.old_path {
                    format!("{old} → {}", file.label)
                } else if file.status == grazing_schema::FileStatus::Unmerged {
                    format!("! {}", file.label)
                } else {
                    file.label.clone()
                };
                let label = widgets::elide_start(&display, path_width as usize);
                widgets::put(
                    buf,
                    label_x,
                    y,
                    path_width,
                    &label,
                    Style::new().fg(row_fg).bg(bg).add_modifier(if selected {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
                );
                if show_stats {
                    widgets::put_right(
                        buf,
                        Rect::new(area.x, y, area.width.saturating_sub(2), 1),
                        y,
                        &stats,
                        Style::new()
                            .fg(if selected {
                                selected_fg
                            } else {
                                theme.text_muted()
                            })
                            .bg(bg),
                    );
                }
            }
        }
        hits.push(Hit::new(rect, HitAction::SelectRow(index)));
        y += 1;
    }
    let total_rows = state.rows.len();
    if total_rows > view {
        let max_scroll = total_rows - view;
        widgets::scrollbar(
            buf,
            Rect::new(area.right().saturating_sub(1), body.y, 1, body.height),
            max_scroll.saturating_sub(scroll),
            max_scroll,
            theme,
        );
    }
    if let Some(snapshot) = &app.changes.snapshot {
        let mut errors = snapshot.errors.iter();
        while y < body.bottom() {
            let Some((project, error)) = errors.next() else {
                break;
            };
            widgets::put(
                buf,
                area.x + 1,
                y,
                area.width.saturating_sub(1),
                &format!("! {project}: {error}"),
                Style::new().fg(theme.danger()).bg(theme.page()),
            );
            y += 1;
        }
    }
}

fn lower_first_age(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}
