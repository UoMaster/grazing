use super::header::stats_text;
use crate::app::{App, patch_lines};
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::theme::Theme;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub(super) fn render_patch(
    app: &mut App,
    area: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    if area.height == 0 {
        return;
    }
    if app.changes.patch_text.is_some() {
        let full_width = area.width.saturating_sub(2) as usize;
        let wrap = app.changes.wrap;
        app.changes.ensure_patch_layout(full_width, wrap);
        if let Some(line) = app.changes.patch_anchor.take() {
            if let Some(index) = app
                .changes
                .patch_rows
                .iter()
                .position(|row| row.line >= line)
            {
                app.changes.patch_scroll = index;
            } else if !app.changes.patch_rows.is_empty() {
                app.changes.patch_scroll = app.changes.patch_rows.len().saturating_sub(1);
            }
        }
    }
    if app.changes.wrap {
        app.changes.patch_x = 0;
    }
    let file = app.changes.current_file().cloned();
    let dir = app.changes.current_dir().cloned();
    let title = match (&file, &dir) {
        (Some(file), _) => {
            if let Some(old) = &file.old_path {
                format!("{}/{} → {}", file.project, old, file.path)
            } else {
                format!("{}/{}", file.project, file.path)
            }
        }
        (None, Some(dir)) => dir.title.clone(),
        _ => app.t("Patch").to_string(),
    };
    let stats = match (&file, &dir) {
        (Some(file), _) => Some(if file.binary {
            app.t("Binary").to_string()
        } else if file.too_large {
            app.t("Large").to_string()
        } else {
            format!("+{} −{}", file.additions, file.deletions)
        }),
        (None, Some(dir)) => Some(stats_text(app, dir.files, dir.additions, dir.deletions)),
        _ => None,
    };
    let overflow = !app.changes.wrap && app.changes.patch_width > app.changes.patch_code_width;
    let stats = stats.map(|stats| {
        if app.changes.patch_x > 0 {
            format!("{stats} ↔{}", app.changes.patch_x)
        } else if overflow {
            format!("{stats} ↔")
        } else {
            stats
        }
    });
    let stats_width = stats
        .as_ref()
        .map(|stats| console::measure_text_width(stats) as u16)
        .unwrap_or(0);
    let active = app.changes.patch_focus;
    widgets::put(
        buf,
        area.x,
        area.y,
        1,
        if active { "▸" } else { " " },
        Style::new()
            .fg(theme.accent_color())
            .bg(theme.page())
            .add_modifier(Modifier::BOLD),
    );
    let title_style = Style::new()
        .fg(if active {
            theme.accent_color()
        } else {
            theme.text_muted()
        })
        .bg(theme.page())
        .add_modifier(if active {
            Modifier::BOLD
        } else {
            Modifier::empty()
        });
    let title_width = area.width.saturating_sub(2 + stats_width + 2);
    let shown = fit_patch_title(&title, title_width.max(1) as usize);
    widgets::put(buf, area.x + 2, area.y, title_width, &shown, title_style);
    if let Some(stats) = &stats {
        widgets::put_right(
            buf,
            Rect::new(area.x, area.y, area.width, 1),
            area.y,
            stats,
            Style::new().fg(theme.text_muted()).bg(theme.page()),
        );
    }
    widgets::hline(
        buf,
        Rect::new(area.x, area.y + 1, area.width, 1),
        area.y + 1,
        Style::new().fg(theme.divider()).bg(theme.page()),
    );
    if area.height < 3 {
        return;
    }
    let body = Rect::new(
        area.x,
        area.y + 2,
        area.width,
        area.height.saturating_sub(2),
    );
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Patch)));
    hits.push(Hit::new(body, HitAction::PatchFocus));
    if file.is_none() {
        if let Some(error) = &app.changes.error {
            widgets::put(
                buf,
                body.x + 2,
                body.y + 1,
                body.width.saturating_sub(2),
                &format!("! {error}"),
                Style::new().fg(theme.danger()).bg(theme.page()),
            );
            return;
        }
        if dir.is_none()
            && let Some(snapshot) = &app.changes.snapshot
            && let Some((project, error)) = snapshot.errors.first()
        {
            let text = format!("! {project}: {error}");
            widgets::put(
                buf,
                body.x + 2,
                body.y + 1,
                body.width.saturating_sub(2),
                &text,
                Style::new().fg(theme.danger()).bg(theme.page()),
            );
            return;
        }
        if dir.is_some() {
            centered_text(
                buf,
                body,
                app.t("Select a file to view patch"),
                Style::new().fg(theme.text_muted()).bg(theme.page()),
            );
            return;
        }
        let text = if app.changes.snapshot.is_some() {
            app.t("No changes · working tree clean")
        } else {
            app.t("Select a file")
        };
        centered_text(
            buf,
            body,
            text,
            Style::new().fg(theme.text_muted()).bg(theme.page()),
        );
        return;
    }
    if app.changes.patch_loading {
        let text = format!("{} {}", app.spinner(), app.t("Loading patch…"));
        centered_text(
            buf,
            body,
            &text,
            Style::new().fg(theme.text_muted()).bg(theme.page()),
        );
        return;
    }
    if let Some(error) = &app.changes.patch_error {
        widgets::put(
            buf,
            body.x + 2,
            body.y + 1,
            body.width.saturating_sub(2),
            &format!("! {error}"),
            Style::new().fg(theme.danger()).bg(theme.page()),
        );
        return;
    }
    if app.changes.patch_text.is_none() {
        centered_text(
            buf,
            body,
            app.t("Loading…"),
            Style::new().fg(theme.text_muted()).bg(theme.page()),
        );
        return;
    }
    let notice = if app.changes.patch_truncated && app.changes.patch_escaped {
        Some(
            app.t("Patch truncated · non-UTF-8 bytes escaped as \\xNN")
                .to_string(),
        )
    } else if app.changes.patch_truncated {
        Some(app.t("Patch truncated").to_string())
    } else if app.changes.patch_escaped {
        Some(app.t("Non-UTF-8 bytes escaped as \\xNN").to_string())
    } else {
        None
    };
    let content = if notice.is_some() {
        Rect::new(
            body.x,
            body.y + 1,
            body.width,
            body.height.saturating_sub(1),
        )
    } else {
        body
    };
    if let Some(notice) = &notice {
        widgets::put(
            buf,
            body.x + 2,
            body.y,
            body.width.saturating_sub(2),
            &format!("! {notice}"),
            Style::new().fg(theme.warning()).bg(theme.page()),
        );
    }
    let inner_width = app.changes.patch_code_width;
    let view = content.height as usize;
    let max_scroll = app.changes.patch_rows.len().saturating_sub(view);
    app.changes.patch_scroll = app.changes.patch_scroll.min(max_scroll);
    let wrap = app.changes.wrap;
    if !wrap {
        let max_x = app.changes.patch_width.saturating_sub(inner_width);
        app.changes.patch_x = app.changes.patch_x.min(max_x);
    }
    let offset = if wrap { 0 } else { app.changes.patch_x };
    let number_width = app.changes.patch_number_width as u16;
    let gutter = app.changes.patch_gutter_width as u16;
    let separator_x = body.x + 1 + number_width * 2 + 2;
    let code_x = body.x + 1 + gutter;
    for y in content.y..content.bottom() {
        buf[(separator_x, y)]
            .set_symbol("│")
            .set_style(Style::new().fg(theme.divider()).bg(theme.page()));
    }
    let text = app.changes.patch_text.as_deref().unwrap_or_default();
    let lines = patch_lines(text);
    let scroll = app.changes.patch_scroll;
    for (visual, row) in app
        .changes
        .patch_rows
        .iter()
        .enumerate()
        .skip(scroll)
        .take(view)
    {
        let y = content.y + (visual - scroll) as u16;
        let Some(line) = lines.get(row.line).copied() else {
            continue;
        };
        if let Some(old) = row.old {
            let number = old.to_string();
            let color = if line.starts_with('-') {
                theme.danger()
            } else {
                theme.text_muted()
            };
            widgets::put_right(
                buf,
                Rect::new(body.x + 1, y, number_width, 1),
                y,
                &number,
                Style::new().fg(color).bg(theme.page()),
            );
        }
        if let Some(new) = row.new {
            let number = new.to_string();
            let color = if line.starts_with('+') {
                theme.success()
            } else {
                theme.text_muted()
            };
            widgets::put_right(
                buf,
                Rect::new(body.x + 1 + number_width + 1, y, number_width, 1),
                y,
                &number,
                Style::new().fg(color).bg(theme.page()),
            );
        }
        let style = patch_style(line, theme);
        let expanded;
        let line_text = if line.contains('\t') {
            expanded = line.replace('\t', "    ");
            expanded.as_str()
        } else {
            line
        };
        let start = row.column + offset;
        let limit = if wrap {
            row.width.min(inner_width)
        } else {
            inner_width
        };
        let segment = widgets::slice(line_text, start, limit);
        widgets::put(buf, code_x, y, limit as u16, &segment, style);
        if !wrap && start + inner_width < console::measure_text_width(line_text) && body.width >= 3
        {
            buf[(body.right() - 2, y)]
                .set_symbol("›")
                .set_style(Style::new().fg(theme.text_faint()).bg(theme.page()));
        }
    }
    if max_scroll > 0 {
        let offset = max_scroll.saturating_sub(app.changes.patch_scroll);
        widgets::scrollbar(
            buf,
            Rect::new(
                content.right().saturating_sub(1),
                content.y,
                1,
                content.height,
            ),
            offset,
            max_scroll,
            theme,
        );
    }
}

fn patch_style(line: &str, theme: &Theme) -> Style {
    let style = Style::new().bg(theme.page());
    if line.starts_with("diff --git") || line.starts_with("diff --cc") {
        style.fg(theme.accent_color()).add_modifier(Modifier::BOLD)
    } else if line.starts_with("@@") {
        style.fg(theme.special())
    } else if line.starts_with("+++") || line.starts_with("---") || line.starts_with("index ") {
        style.fg(theme.text_muted())
    } else if line.starts_with("Binary") {
        style.fg(theme.warning())
    } else {
        let prefix = line.chars().take(2).collect::<Vec<_>>();
        let has_plus = prefix.contains(&'+');
        let has_minus = prefix.contains(&'-');
        if has_plus && !has_minus {
            style.fg(theme.success())
        } else if has_minus && !has_plus {
            style.fg(theme.danger())
        } else if has_plus && has_minus {
            style.fg(theme.warning())
        } else {
            style.fg(theme.text_secondary())
        }
    }
}

fn centered_text(buf: &mut Buffer, area: Rect, text: &str, style: Style) {
    widgets::center_lines(buf, area, &[(text, style)]);
}

fn fit_patch_title(title: &str, width: usize) -> String {
    if console::measure_text_width(title) <= width {
        return title.to_string();
    }
    if let Some((project, path)) = title.split_once('/') {
        let leaf = path.rsplit('/').next().unwrap_or(path);
        let short = format!("{project}/…/{leaf}");
        if console::measure_text_width(&short) <= width {
            return short;
        }
    }
    widgets::elide_start(title, width)
}
