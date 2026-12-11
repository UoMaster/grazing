use crate::app::App;
use crate::format::{format_bytes, format_percent};
use crate::theme::{THEME, Theme};
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

pub fn render(app: &App, area: Rect, buf: &mut Buffer) {
    if area.width == 0 {
        return;
    }
    let theme = THEME;
    let background = Style::new().bg(theme.surface);
    widgets::fill(buf, area, background);
    let right = system_memory(app);
    let reserve = right
        .as_ref()
        .filter(|_| area.width >= 72)
        .map(|text| console::measure_text_width(text) as u16 + 2)
        .unwrap_or(0);
    let limit = area.right().saturating_sub(reserve + 1);
    let mut x = area.x + 1;
    let mut first = true;
    for (text, style) in items(app, &theme) {
        if !push(buf, &mut x, area.y, limit, &text, style, &mut first) {
            break;
        }
    }
    if let Some(text) = right
        && area.width >= 72
        && x < area.right().saturating_sub(2)
    {
        widgets::put_right(
            buf,
            Rect::new(area.x, area.y, area.width.saturating_sub(1), 1),
            area.y,
            &text,
            Style::new().fg(theme.faint).bg(theme.surface),
        );
    }
}

fn items(app: &App, theme: &Theme) -> Vec<(String, Style)> {
    let background = theme.surface;
    let value = Style::new().fg(theme.muted).bg(background);
    let dim = Style::new().fg(theme.dim).bg(background);
    let mut items = Vec::new();
    if app.stats_ready {
        let count = app.usage.runtime.processes.len();
        let suffix = if count > 1 {
            format!(" ({count})")
        } else {
            String::new()
        };
        items.push((
            format!("mem {} rss{suffix}", format_bytes(app.usage.runtime.rss)),
            value,
        ));
    } else {
        items.push(("mem …".to_string(), dim));
    }
    if app.disk_ready {
        items.push((
            format!("disk {}", format_bytes(app.usage.disk.total)),
            value,
        ));
    } else {
        items.push(("disk …".to_string(), dim));
    }
    if let Some(percent) = app.stats_cpu {
        let style = Style::new()
            .fg(if percent >= 80.0 {
                theme.red
            } else if percent >= 40.0 {
                theme.yellow
            } else {
                theme.green
            })
            .bg(background);
        items.push((format!("cpu {}", format_percent(percent)), style));
    }
    let workspaces = app.workspaces.len();
    let projects = app
        .workspaces
        .iter()
        .map(|workspace| workspace.projects.len())
        .sum::<usize>();
    items.push((
        format!(
            "{workspaces} ws · {projects} project{}",
            if projects == 1 { "" } else { "s" }
        ),
        dim,
    ));
    items.push((
        if app.core_connected {
            "core online".to_string()
        } else {
            "core offline".to_string()
        },
        if app.core_connected {
            Style::new().fg(theme.green).bg(background)
        } else {
            Style::new().fg(theme.red).bg(background)
        },
    ));
    items
}

fn system_memory(app: &App) -> Option<String> {
    if !app.stats_ready || app.usage.memory.total == 0 {
        return None;
    }
    Some(format!(
        "sys {} free",
        format_bytes(app.usage.memory.available)
    ))
}

fn push(
    buf: &mut Buffer,
    x: &mut u16,
    y: u16,
    limit: u16,
    text: &str,
    style: Style,
    first: &mut bool,
) -> bool {
    let separator = if *first { "" } else { " · " };
    let width = console::measure_text_width(text) as u16;
    let separator_width = console::measure_text_width(separator) as u16;
    if (*x).saturating_add(separator_width).saturating_add(width) > limit {
        return false;
    }
    if !*first {
        widgets::put(
            buf,
            *x,
            y,
            separator_width,
            separator,
            Style::new().fg(THEME.faint).bg(THEME.surface),
        );
        *x = (*x).saturating_add(separator_width);
    }
    widgets::put(buf, *x, y, width, text, style);
    *x = (*x).saturating_add(width);
    *first = false;
    true
}
