mod activity;
mod build;
mod changes;
mod footer;
mod overlay;
mod overview;
mod ship;
mod sidebar;
mod status;
mod widgets;

use crate::tui::app::{App, View};
use crate::tui::hit::{Hit, HitAction};
use crate::tui::theme::THEME;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub fn render(app: &mut App, frame: &mut Frame) -> Vec<Hit> {
    let area = frame.area();
    let buf = frame.buffer_mut();
    widgets::fill(buf, area, THEME.base());
    if area.width < 40 || area.height < 8 {
        render_small(area, buf);
        return Vec::new();
    }
    status::render(app, Rect::new(area.x, area.y, area.width, 1), buf);
    let body = Rect::new(
        area.x,
        area.y + 1,
        area.width,
        area.height.saturating_sub(1),
    );
    let sidebar_width = app.sidebar_width(area.width);
    app.sidebar_visible = sidebar_width > 0;
    if !app.sidebar_visible {
        app.focus = crate::tui::app::Focus::Main;
    }
    let main = Rect::new(
        sidebar_width,
        body.y,
        area.width.saturating_sub(sidebar_width),
        body.height,
    );
    let mut hits = Vec::new();
    if sidebar_width > 0 {
        sidebar::render(
            app,
            Rect::new(body.x, body.y, sidebar_width, body.height),
            buf,
            &mut hits,
        );
    }
    render_tabs(
        app,
        Rect::new(main.x, main.y, main.width, 1),
        buf,
        &mut hits,
    );
    let content = Rect::new(
        main.x,
        main.y + 1,
        main.width,
        main.height.saturating_sub(2),
    );
    match app.view {
        View::Overview => overview::render(app, content, buf, &mut hits),
        View::Changes => changes::render(app, content, buf, &mut hits),
        View::Activity => activity::render(app, content, buf, &mut hits),
        View::Ship => ship::render(app, content, buf, &mut hits),
    }
    let footer = Rect::new(main.x, area.height - 1, main.width, 1);
    let hints = footer::hints(app);
    footer::render(buf, footer, &hints, &mut hits);
    if app.overlays.iter().any(|overlay| overlay.dims_background()) {
        widgets::dim(buf, area);
    }
    for overlay in &app.overlays {
        hits.clear();
        overlay::render(app, overlay, buf, &mut hits);
    }
    render_toast(app, main, buf);
    hits
}

fn render_small(area: Rect, buf: &mut Buffer) {
    let style = Style::new().fg(THEME.red).add_modifier(Modifier::BOLD);
    if area.height > 2 {
        widgets::put(
            buf,
            area.x,
            area.y + area.height / 2 - 1,
            area.width,
            "terminal too small",
            style,
        );
        widgets::put(
            buf,
            area.x,
            area.y + area.height / 2,
            area.width,
            &format!("{}x{} · resize to at least 40x8", area.width, area.height),
            Style::new().fg(THEME.dim),
        );
    }
}

fn render_tabs(app: &App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    widgets::fill(buf, area, Style::new().bg(THEME.panel));
    let mut x = area.x + 1;
    for view in [View::Overview, View::Changes, View::Activity, View::Ship] {
        let ship_loading = view == View::Ship
            && app
                .selected
                .as_ref()
                .is_some_and(|id| app.ship_loading.contains(id));
        let spinner = (view == View::Activity && app.activity.running()) || ship_loading;
        let label = if spinner {
            format!(" {} {} {} ", view.index() + 1, app.spinner(), view.label())
        } else {
            format!(" {} {} ", view.index() + 1, view.label())
        };
        let width = console::measure_text_width(&label) as u16;
        if x + width >= area.right().saturating_sub(20) && area.width < 72 && view != app.view {
            continue;
        }
        let rect = Rect::new(x, area.y, width, 1);
        let style = if view == app.view {
            Style::new()
                .fg(THEME.accent_text)
                .bg(THEME.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(THEME.dim).bg(THEME.surface)
        };
        widgets::button(buf, rect, &label, style);
        hits.push(Hit::new(rect, HitAction::Tab(view)));
        x += width + 1;
    }
    if area.width >= 58 && !app.workspaces.is_empty() {
        let summary = match app.selected_snapshot() {
            Some(_) => {
                let text = app.status_summary();
                if text.is_empty() {
                    "clean".to_string()
                } else {
                    text
                }
            }
            None => "inspecting".to_string(),
        };
        let mut right = summary;
        if area.width >= 86 {
            right.push_str(&format!("  ·  {}", app.updated_ago()));
        }
        let width = console::measure_text_width(&right) as u16;
        let dot_x = area.right().saturating_sub(width + 2);
        if dot_x > x + 1 {
            let color = app
                .selected_snapshot()
                .map(|snapshot| {
                    if snapshot.summary.conflicts > 0 || snapshot.summary.missing > 0 {
                        THEME.red
                    } else if snapshot.summary.dirty > 0 {
                        THEME.yellow
                    } else if snapshot.summary.ahead > 0 || snapshot.summary.unpushed > 0 {
                        THEME.blue
                    } else {
                        THEME.green
                    }
                })
                .unwrap_or(THEME.dim);
            widgets::put(
                buf,
                dot_x,
                area.y,
                1,
                if app.selected_snapshot().is_some() {
                    "●"
                } else {
                    "○"
                },
                Style::new().fg(color).bg(THEME.panel),
            );
            widgets::put(
                buf,
                dot_x + 2,
                area.y,
                area.right().saturating_sub(dot_x + 2),
                &right,
                Style::new().fg(THEME.dim).bg(THEME.panel),
            );
        }
    }
}

fn render_toast(app: &App, main: Rect, buf: &mut Buffer) {
    let Some(toast) = &app.toast else {
        return;
    };
    let width = (console::measure_text_width(&toast.text) as u16 + 6)
        .clamp(16, main.width.saturating_sub(4));
    let rect = Rect::new(
        main.right().saturating_sub(width + 2),
        main.bottom().saturating_sub(4),
        width,
        3,
    );
    if rect.width < 8 || main.height < 6 {
        return;
    }
    let color = match toast.kind {
        crate::tui::app::ToastKind::Info => THEME.accent,
        crate::tui::app::ToastKind::Success => THEME.green,
        crate::tui::app::ToastKind::Error => THEME.red,
    };
    let border = Style::new().fg(color).bg(THEME.panel);
    if let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(THEME.panel)) {
        widgets::put(
            buf,
            inner.x + 1,
            inner.y,
            inner.width.saturating_sub(1),
            &toast.text,
            Style::new().fg(THEME.text).bg(THEME.panel),
        );
    }
}
