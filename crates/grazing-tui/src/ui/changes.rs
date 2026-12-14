use crate::app::{App, Command};
use crate::data::{DiffMode, FileEntry};
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::input::fit;
use crate::theme::Theme;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

enum Line {
    Project(String, usize),
    File(usize),
}

pub fn render(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    if area.height < 3 {
        return;
    }
    render_header(
        app,
        Rect::new(area.x, area.y, area.width, 2),
        buf,
        hits,
        &theme,
    );
    let body = Rect::new(area.x, area.y + 2, area.width, area.height - 2);
    if app.changes.patch_focus {
        render_patch(app, body, buf, hits, &theme);
        return;
    }
    if body.width >= 84 && body.height >= 8 {
        let list_width = (body.width * 38 / 100).clamp(28, 52);
        let list = Rect::new(body.x, body.y, list_width, body.height);
        let patch = Rect::new(
            body.x + list_width + 1,
            body.y,
            body.width.saturating_sub(list_width + 1),
            body.height,
        );
        for y in body.y..body.bottom() {
            buf[(list.right(), y)]
                .set_symbol("│")
                .set_style(Style::new().fg(theme.surface1).bg(theme.bg));
        }
        render_list(app, list, buf, hits, &theme);
        render_patch(app, patch, buf, hits, &theme);
    } else {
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
            Style::new().fg(theme.surface1).bg(theme.bg),
        );
        render_list(app, list, buf, hits, &theme);
        render_patch(app, patch, buf, hits, &theme);
    }
}

fn render_header(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>, theme: &Theme) {
    let mut x = area.x + 2;
    for mode in [DiffMode::Working, DiffMode::Staged, DiffMode::Base] {
        let label = format!(" {} ", mode.label());
        let width = console::measure_text_width(&label) as u16;
        let rect = Rect::new(x, area.y, width, 1);
        let style = if app.changes.mode == mode {
            Style::new()
                .fg(theme.accent_foreground())
                .bg(theme.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(theme.overlay1).bg(theme.surface0)
        };
        widgets::button(buf, rect, &label, style);
        hits.push(Hit::new(
            rect,
            HitAction::Footer(Command::SetDiffMode(mode)),
        ));
        x += width + 1;
    }
    let (files, additions, deletions) = app.changes.totals();
    let scope = app
        .changes
        .project
        .clone()
        .unwrap_or_else(|| "all projects".to_string());
    let right = format!("{files} files  +{additions}  −{deletions}  ·  {scope}");
    let compact = format!("{files}f +{additions} −{deletions}");
    let right_width = console::measure_text_width(&right) as u16;
    let compact_width = console::measure_text_width(&compact) as u16;
    if x + right_width + 2 <= area.right() {
        widgets::put_right(
            buf,
            Rect::new(area.x, area.y, area.width.saturating_sub(2), 1),
            area.y,
            &right,
            Style::new().fg(theme.overlay1).bg(theme.bg),
        );
    } else if x + compact_width + 2 <= area.right() {
        widgets::put_right(
            buf,
            Rect::new(area.x, area.y, area.width.saturating_sub(2), 1),
            area.y,
            &compact,
            Style::new().fg(theme.overlay1).bg(theme.bg),
        );
    }
    widgets::hline(
        buf,
        Rect::new(area.x + 2, area.y + 1, area.width.saturating_sub(4), 1),
        area.y + 1,
        Style::new().fg(theme.surface1).bg(theme.bg),
    );
}

fn lines(files: &[FileEntry]) -> Vec<Line> {
    let mut rows = Vec::with_capacity(files.len());
    let mut current = None;
    for (index, file) in files.iter().enumerate() {
        if current.as_deref() != Some(file.project.as_str()) {
            let count = files
                .iter()
                .filter(|entry| entry.project == file.project)
                .count();
            rows.push(Line::Project(file.project.clone(), count));
            current = Some(file.project.clone());
        }
        rows.push(Line::File(index));
    }
    rows
}

fn render_list(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>, theme: &Theme) {
    if area.height == 0 {
        return;
    }
    let files = app
        .changes
        .files()
        .into_iter()
        .cloned()
        .collect::<Vec<FileEntry>>();
    if app.changes.snapshot.is_none() {
        let (text, color) = if app.changes.loading {
            (format!("{} reading diff…", app.spinner()), theme.overlay1)
        } else if let Some(error) = &app.changes.error {
            (format!("! {error}"), theme.red)
        } else {
            ("no diff loaded".to_string(), theme.overlay1)
        };
        widgets::put(
            buf,
            area.x + 2,
            area.y + 1,
            area.width.saturating_sub(2),
            &text,
            Style::new().fg(color).bg(theme.bg),
        );
        return;
    }
    let rows = lines(&files);
    let body = area;
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Files)));
    let view = body.height as usize;
    if view == 0 {
        return;
    }
    let selected_line = rows
        .iter()
        .position(|row| matches!(row, Line::File(index) if *index == app.changes.selected))
        .unwrap_or(0);
    let max_scroll = rows.len().saturating_sub(view);
    app.changes.scroll = app.changes.scroll.min(max_scroll);
    if selected_line < app.changes.scroll {
        app.changes.scroll = selected_line;
    } else if selected_line >= app.changes.scroll + view {
        app.changes.scroll = selected_line + 1 - view;
    }
    app.changes.scroll = app.changes.scroll.min(max_scroll);
    let mut y = body.y;
    for row in rows.iter().skip(app.changes.scroll) {
        if y >= body.bottom() {
            break;
        }
        match row {
            Line::Project(project, count) => {
                widgets::put(
                    buf,
                    area.x + 1,
                    y,
                    area.width.saturating_sub(1),
                    project,
                    Style::new()
                        .fg(theme.subtext0)
                        .bg(theme.bg)
                        .add_modifier(Modifier::BOLD),
                );
                widgets::put_right(
                    buf,
                    Rect::new(area.x, y, area.width.saturating_sub(1), 1),
                    y,
                    &format!("{count}"),
                    Style::new().fg(theme.overlay0).bg(theme.bg),
                );
            }
            Line::File(index) => {
                let Some(file) = files.get(*index) else {
                    continue;
                };
                let selected = *index == app.changes.selected;
                let bg = if selected {
                    theme.active_row_bg
                } else {
                    theme.bg
                };
                let rect = Rect::new(area.x, y, area.width, 1);
                widgets::fill(buf, rect, Style::new().bg(bg));
                let stats = if file.binary {
                    "binary".to_string()
                } else {
                    format!("+{} −{}", file.additions, file.deletions)
                };
                let show_stats = area.width >= 40;
                let stats_width = if show_stats {
                    console::measure_text_width(&stats).min(18) as u16 + 1
                } else {
                    0
                };
                let path_width = area.width.saturating_sub(4 + stats_width).max(6);
                widgets::put(
                    buf,
                    area.x + 2,
                    y,
                    path_width,
                    &file.path,
                    Style::new()
                        .fg(if selected { theme.text } else { theme.subtext0 })
                        .bg(bg),
                );
                if show_stats {
                    widgets::put_right(
                        buf,
                        Rect::new(area.x, y, area.width.saturating_sub(2), 1),
                        y,
                        &stats,
                        Style::new().fg(theme.overlay1).bg(bg),
                    );
                }
                hits.push(Hit::new(rect, HitAction::SelectFile(*index)));
            }
        }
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
                area.x + 2,
                y,
                area.width.saturating_sub(2),
                &format!("! {project}: {error}"),
                Style::new().fg(theme.red).bg(theme.bg),
            );
            y += 1;
        }
    }
    if files.is_empty() {
        widgets::put(
            buf,
            area.x + 2,
            area.y + 1,
            area.width.saturating_sub(2),
            "no changes",
            Style::new().fg(theme.overlay1).bg(theme.bg),
        );
    }
}

fn render_patch(app: &mut App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>, theme: &Theme) {
    if area.height == 0 {
        return;
    }
    let file = app.changes.current_file().cloned();
    let title = match &file {
        Some(file) => format!("{}/{}", file.project, file.path),
        None => "patch".to_string(),
    };
    let stats = file.as_ref().map(|file| {
        if file.binary {
            "binary".to_string()
        } else {
            format!("+{} −{}", file.additions, file.deletions)
        }
    });
    let overflow = app.changes.patch_width > area.width.saturating_sub(2) as usize;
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
        let text = if app.changes.snapshot.is_some() {
            "no changes · working tree clean"
        } else {
            "select a file"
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
        let text = format!("{} loading patch…", app.spinner());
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
    let Some(text) = &app.changes.patch_text else {
        centered_text(
            buf,
            body,
            "loading…",
            Style::new().fg(theme.overlay1).bg(theme.bg),
        );
        return;
    };
    let lines = text.lines().collect::<Vec<_>>();
    let view = body.height as usize;
    let max_scroll = lines.len().saturating_sub(view);
    app.changes.patch_scroll = app.changes.patch_scroll.min(max_scroll);
    let inner_width = body.width.saturating_sub(2) as usize;
    let max_x = app.changes.patch_width.saturating_sub(inner_width);
    app.changes.patch_x = app.changes.patch_x.min(max_x);
    let offset = app.changes.patch_x;
    for (row, line) in lines
        .iter()
        .skip(app.changes.patch_scroll)
        .take(view)
        .enumerate()
    {
        let y = body.y + row as u16;
        let style = patch_style(line, theme);
        let expanded;
        let text = if line.contains('\t') {
            expanded = line.replace('\t', "    ");
            expanded.as_str()
        } else {
            line
        };
        let cut = offset + inner_width < console::measure_text_width(text);
        let text = widgets::slice(text, offset, inner_width);
        widgets::put(buf, body.x + 1, y, inner_width as u16, &text, style);
        if cut && body.width >= 3 {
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
