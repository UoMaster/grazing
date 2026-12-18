use crate::app::App;
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::input::fit;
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
        (Some(file), _) => format!("{}/{}", file.project, file.path),
        (None, Some(dir)) => dir.title.clone(),
        _ => app.t("patch").to_string(),
    };
    let stats = match (&file, &dir) {
        (Some(file), _) => Some(if file.binary {
            app.t("binary").to_string()
        } else {
            format!("+{} −{}", file.additions, file.deletions)
        }),
        (None, Some(dir)) => Some(app.tr(
            "{files} files  +{additions}  −{deletions}",
            &[
                ("files", &dir.files.to_string()),
                ("additions", &dir.additions.to_string()),
                ("deletions", &dir.deletions.to_string()),
            ],
        )),
        _ => None,
    };
    let overflow = !app.changes.wrap && app.changes.patch_width > app.changes.patch_code_width;
    let stats = stats.map(|stats| {
        if app.changes.patch_x > 0 {
            format!("{stats}  ↔{}", app.changes.patch_x)
        } else if overflow {
            format!("{stats}  ↔")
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
        area.x + 1,
        area.y,
        area.width.saturating_sub(2 + stats_width + 2),
        &title,
        Style::new()
            .fg(if active { theme.accent } else { theme.overlay1 })
            .bg(theme.bg),
    );
    if let Some(stats) = &stats {
        widgets::put_right(
            buf,
            Rect::new(area.x, area.y, area.width.saturating_sub(2), 1),
            area.y,
            stats,
            Style::new().fg(theme.overlay1).bg(theme.bg),
        );
    }
    widgets::hline(
        buf,
        Rect::new(area.x, area.y + 1, area.width.saturating_sub(1), 1),
        area.y + 1,
        Style::new().fg(theme.surface1).bg(theme.bg),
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
                Style::new().fg(theme.red).bg(theme.bg),
            );
            return;
        }
        if dir.is_some() {
            centered_text(
                buf,
                body,
                app.t("select a file to view patch"),
                Style::new().fg(theme.overlay1).bg(theme.bg),
            );
            return;
        }
        let text = if app.changes.snapshot.is_some() {
            app.t("no changes · working tree clean")
        } else {
            app.t("select a file")
        };
        centered_text(
            buf,
            body,
            text,
            Style::new().fg(theme.overlay1).bg(theme.bg),
        );
        return;
    }
    if app.changes.patch_loading {
        let text = format!("{} {}", app.spinner(), app.t("loading patch…"));
        centered_text(
            buf,
            body,
            &text,
            Style::new().fg(theme.overlay1).bg(theme.bg),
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
            Style::new().fg(theme.red).bg(theme.bg),
        );
        return;
    }
    if app.changes.patch_text.is_none() {
        centered_text(
            buf,
            body,
            app.t("loading…"),
            Style::new().fg(theme.overlay1).bg(theme.bg),
        );
        return;
    }
    let inner_width = app.changes.patch_code_width;
    let view = body.height as usize;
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
    for y in body.y..body.bottom() {
        buf[(separator_x, y)]
            .set_symbol("│")
            .set_style(Style::new().fg(theme.surface1).bg(theme.bg));
    }
    let text = app.changes.patch_text.as_deref().unwrap_or_default();
    let lines = text.lines().collect::<Vec<_>>();
    let scroll = app.changes.patch_scroll;
    for (visual, row) in app
        .changes
        .patch_rows
        .iter()
        .enumerate()
        .skip(scroll)
        .take(view)
    {
        let y = body.y + (visual - scroll) as u16;
        let Some(line) = lines.get(row.line).copied() else {
            continue;
        };
        if let Some(old) = row.old {
            let number = old.to_string();
            let color = if line.starts_with('-') {
                theme.red
            } else {
                theme.overlay1
            };
            widgets::put_right(
                buf,
                Rect::new(body.x + 1, y, number_width, 1),
                y,
                &number,
                Style::new().fg(color).bg(theme.bg),
            );
        }
        if let Some(new) = row.new {
            let number = new.to_string();
            let color = if line.starts_with('+') {
                theme.green
            } else {
                theme.overlay1
            };
            widgets::put_right(
                buf,
                Rect::new(body.x + 1 + number_width + 1, y, number_width, 1),
                y,
                &number,
                Style::new().fg(color).bg(theme.bg),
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
                .set_style(Style::new().fg(theme.overlay0).bg(theme.bg));
        }
    }
    if max_scroll > 0 {
        let offset = max_scroll.saturating_sub(app.changes.patch_scroll);
        widgets::scrollbar(
            buf,
            Rect::new(body.right().saturating_sub(1), body.y, 1, body.height),
            offset,
            max_scroll,
            theme,
        );
    }
}

fn patch_style(line: &str, theme: &Theme) -> Style {
    let style = Style::new().bg(theme.bg);
    if line.starts_with("diff --git") {
        style.fg(theme.accent).add_modifier(Modifier::BOLD)
    } else if line.starts_with("@@") {
        style.fg(theme.mauve)
    } else if line.starts_with("+++") || line.starts_with("---") || line.starts_with("index ") {
        style.fg(theme.overlay1)
    } else if line.starts_with('+') {
        style.fg(theme.green)
    } else if line.starts_with('-') {
        style.fg(theme.red)
    } else if line.starts_with("Binary") {
        style.fg(theme.yellow)
    } else {
        style.fg(theme.subtext0)
    }
}

fn centered_text(buf: &mut Buffer, area: Rect, text: &str, style: Style) {
    if area.height == 0 {
        return;
    }
    let width = console::measure_text_width(text).min(area.width as usize) as u16;
    widgets::put(
        buf,
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height / 2,
        width,
        &fit(text, width as usize),
        style,
    );
}
