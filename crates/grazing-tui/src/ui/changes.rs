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

mod patch;

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    if area.height < 3 {
        return;
    }
    let notice = untracked_notice(app);
    let header_height = if notice.is_some() { 3 } else { 2 };
    if area.height <= header_height {
        return;
    }
    render_header(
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
        render_list(app, list, buf, hits, &theme);
        patch::render_patch(app, patch, buf, hits, &theme);
    } else {
        app.changes.body_width = 0;
        let list_height = (body.height * 42 / 100)
            .max(3)
            .min(body.height.saturating_sub(2));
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
        render_list(app, list, buf, hits, &theme);
        patch::render_patch(app, patch, buf, hits, &theme);
    }
}

fn untracked_notice(app: &App) -> Option<String> {
    if app.changes.mode == DiffMode::Base {
        return None;
    }
    let snapshot = app.changes.snapshot.as_ref()?;
    if snapshot.untracked == 0 {
        return None;
    }
    let count = snapshot.untracked.to_string();
    if snapshot.untracked == 1 {
        Some(app.tr(
            "1 untracked file not included in this diff · press b for the base diff including new files",
            &[("count", &count)],
        ))
    } else {
        Some(app.tr(
            "{count} untracked files not included in this diff · press b for the base diff including new files",
            &[("count", &count)],
        ))
    }
}

fn render_header(
    app: &mut App,
    area: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    notice: Option<&str>,
    theme: &Theme,
) {
    let page_x = area.x + design::PAGE_PAD;
    let page_width = area.width.saturating_sub(design::PAGE_PAD * 2);
    let mut x = page_x;
    for mode in [DiffMode::Working, DiffMode::Staged, DiffMode::Base] {
        let label = app.t(match mode {
            DiffMode::Working => "Working",
            DiffMode::Staged => "Staged",
            DiffMode::Base => "Base",
        });
        let width = widgets::button_width(label).min(area.right().saturating_sub(x));
        if width < 4 {
            break;
        }
        let rect = Rect::new(x, area.y, width, 1);
        let style = if app.changes.mode == mode {
            theme.segment_active()
        } else {
            theme.segment_idle()
        };
        widgets::button(buf, rect, label, style);
        hits.push(Hit::new(
            rect,
            HitAction::Footer(Command::SetDiffMode(mode)),
        ));
        x = rect.right().saturating_add(design::COLUMN_GAP);
    }
    let full_label = if app.changes.fullscreen {
        format!("f {}", app.t("Exit full"))
    } else {
        format!("f {}", app.t("Full"))
    };
    let full_width = widgets::button_width(&full_label);
    let full_rect = if x + full_width + 2 <= area.right() {
        let rect = Rect::new(
            area.right().saturating_sub(full_width + design::PAGE_PAD),
            area.y,
            full_width,
            1,
        );
        widgets::button(buf, rect, &full_label, theme.segment_idle());
        hits.push(Hit::new(rect, HitAction::ToggleFullscreen));
        Some(rect)
    } else {
        None
    };
    let info_end = full_rect
        .map(|rect| rect.x.saturating_sub(2))
        .unwrap_or_else(|| area.right().saturating_sub(design::PAGE_PAD));
    let (files, additions, deletions) = app.changes.totals();
    let scope = app
        .changes
        .project
        .clone()
        .unwrap_or_else(|| app.t("All projects").to_string());
    let age = app.diff_updated_ago();
    let files_text = files.to_string();
    let additions_text = additions.to_string();
    let deletions_text = deletions.to_string();
    let right = format!(
        "{} · {}",
        age,
        app.tr(
            "{files} files  +{additions}  −{deletions} · {scope}",
            &[
                ("files", &files_text),
                ("additions", &additions_text),
                ("deletions", &deletions_text),
                ("scope", &scope),
            ],
        )
    );
    let compact = app.tr(
        "{files} files +{additions} −{deletions}",
        &[
            ("files", &files_text),
            ("additions", &additions_text),
            ("deletions", &deletions_text),
        ],
    );
    let compact = format!("{age} · {compact}");
    let right_width = console::measure_text_width(&right) as u16;
    let compact_width = console::measure_text_width(&compact) as u16;
    let info_width = info_end.saturating_sub(area.x + design::PAGE_PAD);
    if info_width > 0 {
        let info = Rect::new(page_x, area.y, info_width, 1);
        if x + right_width < info_end {
            widgets::put_right(
                buf,
                info,
                area.y,
                &right,
                Style::new().fg(theme.text_muted()).bg(theme.page()),
            );
        } else if x + compact_width < info_end {
            widgets::put_right(
                buf,
                info,
                area.y,
                &compact,
                Style::new().fg(theme.text_muted()).bg(theme.page()),
            );
        }
    }
    if let Some(notice) = notice {
        let text = format!("! {notice}");
        widgets::put(
            buf,
            page_x,
            area.y + 1,
            page_width,
            &text,
            Style::new().fg(theme.warning()).bg(theme.page()),
        );
    }
    let rule_y = area.bottom().saturating_sub(1);
    widgets::hline(
        buf,
        Rect::new(page_x, rule_y, page_width, 1),
        rule_y,
        Style::new().fg(theme.divider()).bg(theme.page()),
    );
}

fn render_list(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>, theme: &Theme) {
    if area.height == 0 {
        return;
    }
    if app.changes.snapshot.is_none() {
        let (text, color) = if app.changes.loading {
            (
                format!("{} {}", app.spinner(), app.t("Reading diff…")),
                theme.text_muted(),
            )
        } else if let Some(error) = &app.changes.error {
            (format!("! {error}"), theme.danger())
        } else {
            (app.t("No diff loaded").to_string(), theme.text_muted())
        };
        widgets::center_lines(
            buf,
            area,
            &[(&text, Style::new().fg(color).bg(theme.page()))],
        );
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
    if state.rows.is_empty() {
        widgets::center_lines(
            buf,
            body,
            &[(
                app.t("No changes"),
                Style::new().fg(theme.text_muted()).bg(theme.page()),
            )],
        );
    }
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
                let label = widgets::elide_start(&file.label, path_width as usize);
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
