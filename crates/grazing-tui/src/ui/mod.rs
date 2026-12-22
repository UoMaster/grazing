mod activity;
mod build;
mod changes;
pub(crate) mod design;
mod footer;
mod logo;
pub(crate) mod modal;
pub(crate) mod overlay;
mod overview;
mod runtime;
mod sidebar;
mod update;
mod widgets;

#[cfg(test)]
mod tests;

use crate::app::{App, View};
use crate::hit::{self, Hit, HitAction};
use crate::overlay::Overlay;
use crate::theme::Theme;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub fn render(app: &mut App, frame: &mut Frame) -> Vec<Hit> {
    if crate::theme::no_color() {
        let original = app.theme;
        app.theme = app.theme.monochrome();
        let hits = render_frame(app, frame);
        app.theme = original;
        hits
    } else {
        render_frame(app, frame)
    }
}

fn render_frame(app: &mut App, frame: &mut Frame) -> Vec<Hit> {
    let area = frame.area();
    app.screen = (area.width, area.height);
    let theme = app.theme;
    let buf = frame.buffer_mut();
    widgets::fill(buf, area, theme.base());
    if area.width < design::MIN_TERMINAL_WIDTH || area.height < design::MIN_TERMINAL_HEIGHT {
        render_small(app, area, buf, theme);
        return Vec::new();
    }
    let mut hits = Vec::new();
    let fullscreen = app.view == View::Changes && app.changes.fullscreen;
    let main = if fullscreen {
        app.sidebar_visible = false;
        app.focus = crate::app::Focus::Main;
        let content = Rect::new(
            area.x,
            area.y + 1,
            area.width,
            area.height.saturating_sub(2),
        );
        changes::render(app, content, buf, &mut hits);
        render_footer(
            app,
            Rect::new(area.x, area.height - 1, area.width, 1),
            buf,
            &mut hits,
            theme,
        );
        Rect::new(area.x, area.y, area.width, area.height)
    } else {
        let sidebar_width = app.sidebar_width(area.width);
        app.sidebar_visible = sidebar_width > 0;
        if !app.sidebar_visible {
            app.focus = crate::app::Focus::Main;
        }
        logo::render(
            buf,
            Rect::new(area.x, area.y, area.width, 1),
            theme,
            if app.sidebar_visible {
                design::SIDEBAR_PAD
            } else {
                design::PAGE_PAD
            },
        );
        let top_row = Rect::new(area.x, area.y, area.width, 1);
        let inset = if app.sidebar_visible {
            design::SIDEBAR_PAD
        } else {
            design::PAGE_PAD
        };
        let start =
            area.x + inset + console::measure_text_width("grazing") as u16 + design::INLINE_GAP;
        let end = area.right().saturating_sub(design::PAGE_PAD);
        let room = end.saturating_sub(start);
        let notice_width = app
            .update
            .notice(app.lang)
            .map(|(text, _)| console::measure_text_width(&text) as u16)
            .unwrap_or(0);
        let reserve = if notice_width > 0
            && notice_width
                .saturating_add(design::INLINE_GAP)
                .saturating_add(design::RUNTIME_CHROME_MIN_WIDTH)
                <= room
        {
            notice_width.saturating_add(design::INLINE_GAP)
        } else {
            0
        };
        let runtime_end = runtime::render_chrome(app, top_row, end.saturating_sub(reserve), buf);
        let notice_min = if runtime_end > 0 {
            runtime_end.saturating_add(design::INLINE_GAP)
        } else {
            0
        };
        update::render_notice(app, top_row, buf, &mut hits, notice_min);
        let body = Rect::new(
            area.x,
            area.y + 1,
            area.width,
            area.height.saturating_sub(1),
        );
        let main_rect = Rect::new(
            sidebar_width,
            body.y,
            area.width.saturating_sub(sidebar_width),
            body.height,
        );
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
            Rect::new(main_rect.x, main_rect.y, main_rect.width, 1),
            buf,
            &mut hits,
        );
        let content_y = main_rect.y + 1 + design::CHROME_GAP;
        let content_bottom = area.height.saturating_sub(1);
        let content = Rect::new(
            main_rect.x,
            content_y,
            main_rect.width,
            content_bottom.saturating_sub(content_y),
        );
        match app.view {
            View::Overview => overview::render(app, content, buf, &mut hits),
            View::Changes => changes::render(app, content, buf, &mut hits),
            View::Activity => activity::render(app, content, buf, &mut hits),
        }
        render_footer(
            app,
            Rect::new(main_rect.x, area.height - 1, main_rect.width, 1),
            buf,
            &mut hits,
            theme,
        );
        main_rect
    };
    if app.overlays.iter().any(|overlay| overlay.dims_background()) {
        widgets::dim(buf, area);
    }
    for overlay in &app.overlays {
        hits.clear();
        overlay::render(app, overlay, buf, &mut hits);
    }
    let hover = if app.mouse_state.dragging() {
        None
    } else {
        hit::hover(&hits, app.mouse.0, app.mouse.1)
    };
    if let Some(hit) = hover {
        widgets::hover(buf, hit.rect, &theme);
    }
    app.mouse_state.hover = hover.map(|hit| hit.action.clone());
    render_toast(app, main, buf);
    if let Some(selection) = app
        .mouse_state
        .selection
        .filter(|selection| selection.dragged())
    {
        widgets::selection(buf, &selection, theme.selection());
        app.mouse_state.text = crate::select::capture(buf);
    }
    hits
}

fn render_footer(app: &App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>, theme: Theme) {
    if let Some(overlay) = app.overlays.last()
        && !matches!(overlay, Overlay::Context(_))
    {
        widgets::fill(buf, area, Style::new().bg(theme.panel()));
        return;
    }
    let hints = footer::hints(app);
    footer::render(buf, area, &hints, hits, theme, app);
}

fn render_small(app: &App, area: Rect, buf: &mut Buffer, theme: Theme) {
    let style = Style::new()
        .fg(theme.danger())
        .bg(theme.page())
        .add_modifier(Modifier::BOLD);
    if area.height > 2 {
        let title = app.t("Terminal too small");
        let detail = app.tr(
            "{width}x{height} · resize to at least 40x8",
            &[
                ("width", &area.width.to_string()),
                ("height", &area.height.to_string()),
            ],
        );
        widgets::center_lines(
            buf,
            area,
            &[
                (title, style),
                (
                    &detail,
                    Style::new().fg(theme.text_muted()).bg(theme.page()),
                ),
            ],
        );
    }
}

fn render_tabs(app: &App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    widgets::fill(buf, area, Style::new().bg(theme.panel()));
    if area.height == 0 || area.width == 0 {
        return;
    }
    let inner_left = area.x + design::PAGE_PAD;
    let inner_right = area.right().saturating_sub(design::PAGE_PAD);
    let mut label_x = inner_left;
    if !app.sidebar_visible {
        let name = match app.selected_details() {
            Some(details) => details.reference.clone(),
            None => app.t("Workspaces").to_string(),
        };
        let width = 2 + console::measure_text_width(&name) as u16;
        if label_x + width <= inner_right {
            let rect = Rect::new(label_x, area.y, width, 1);
            widgets::put(
                buf,
                label_x,
                area.y,
                1,
                "▥",
                Style::new().fg(theme.accent_color()).bg(theme.panel()),
            );
            widgets::put(
                buf,
                label_x + 2,
                area.y,
                width.saturating_sub(2),
                &name,
                Style::new().fg(theme.text_secondary()).bg(theme.panel()),
            );
            hits.push(Hit::new(rect, HitAction::WorkspaceSwitcher));
            label_x = label_x + width + design::INLINE_GAP;
        }
    }
    let mut tabs = Vec::with_capacity(3);
    for view in [View::Overview, View::Changes, View::Activity] {
        let spinner = view == View::Activity && app.activity.running();
        let label = if spinner {
            format!(
                "{} {} {}",
                view.index() + 1,
                app.spinner(),
                app.t(view.label())
            )
        } else {
            format!("{} {}", view.index() + 1, app.t(view.label()))
        };
        let width = console::measure_text_width(&label) as u16 + design::TAB_PAD * 2;
        tabs.push((view, label, width));
    }
    let start_rect_x = label_x.saturating_sub(design::TAB_PAD).max(area.x);
    let mut cursor = start_rect_x;
    for (view, label, full_width) in tabs {
        let room = inner_right.saturating_sub(cursor);
        if full_width > room && (view != app.view || room < 6) {
            continue;
        }
        let width = full_width.min(room);
        let text_room = width.saturating_sub(design::TAB_PAD * 2) as usize;
        let text = crate::input::fit(&label, text_room);
        let rect = Rect::new(cursor, area.y, width, 1);
        let style = if view == app.view {
            theme.tab_active()
        } else {
            theme.tab_idle()
        };
        widgets::put(
            buf,
            rect.x + design::TAB_PAD,
            area.y,
            width.saturating_sub(design::TAB_PAD * 2),
            &text,
            style,
        );
        hits.push(Hit::new(rect, HitAction::Tab(view)));
        cursor = rect.right();
    }
    let tabs_end = cursor;
    if app.workspaces.is_empty() {
        return;
    }
    let summary = match app.selected_snapshot() {
        Some(_) => {
            let text = app.status_summary();
            if text.is_empty() {
                app.t("Clean").to_string()
            } else {
                text
            }
        }
        None => app.t("Inspecting").to_string(),
    };
    let full = if app.selected_snapshot().is_some() {
        let age = app.updated_ago();
        let age = lower_first(&age);
        format!("{} · {}", summary, app.tr("Status {age}", &[("age", &age)]))
    } else {
        summary.clone()
    };
    let candidates = [full, summary];
    let mut chosen = None;
    for candidate in &candidates {
        let width = 2u16.saturating_add(console::measure_text_width(candidate) as u16);
        if tabs_end + design::INLINE_GAP + width <= inner_right {
            chosen = Some((candidate.as_str(), width));
            break;
        }
    }
    let Some((text, width)) = chosen else {
        return;
    };
    let x = inner_right.saturating_sub(width);
    let color = app
        .selected_snapshot()
        .map(|snapshot| {
            if snapshot.summary.conflicts > 0 || snapshot.summary.missing > 0 {
                theme.danger()
            } else if snapshot.summary.dirty > 0 {
                theme.warning()
            } else if snapshot.summary.ahead > 0 || snapshot.summary.unpushed > 0 {
                theme.info()
            } else {
                theme.success()
            }
        })
        .unwrap_or(theme.text_muted());
    widgets::put(
        buf,
        x,
        area.y,
        1,
        if app.selected_snapshot().is_some() {
            "●"
        } else {
            "○"
        },
        Style::new().fg(color).bg(theme.panel()),
    );
    widgets::put(
        buf,
        x + 2,
        area.y,
        width.saturating_sub(2),
        text,
        Style::new().fg(theme.text_muted()).bg(theme.panel()),
    );
}

fn render_toast(app: &App, main: Rect, buf: &mut Buffer) {
    let theme = app.theme;
    let Some(toast) = &app.toast else {
        return;
    };
    if main.width < 8 || main.height < 6 {
        return;
    }
    let (icon, color) = match toast.kind {
        crate::app::ToastKind::Info => ("ℹ", theme.accent_color()),
        crate::app::ToastKind::Success => ("✓", theme.success()),
        crate::app::ToastKind::Error => ("✕", theme.danger()),
    };
    let text = format!("{icon} {}", toast.text);
    let max = (main.width.saturating_sub(4)).min(design::TOAST_MAX_WIDTH);
    let min = design::TOAST_MIN_WIDTH.min(max);
    let width = ((console::measure_text_width(&text) as u16 + 4).clamp(min, max)).max(1);
    let rect = Rect::new(
        main.right().saturating_sub(width + design::PAGE_PAD),
        main.bottom().saturating_sub(design::TOAST_HEIGHT + 2),
        width,
        design::TOAST_HEIGHT,
    );
    if rect.width < 8 || rect.y < main.y + design::PAGE_PAD {
        return;
    }
    let border = Style::new().fg(color).bg(theme.panel());
    if let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel())) {
        widgets::put(
            buf,
            inner.x + 1,
            inner.y,
            inner.width.saturating_sub(2),
            &text,
            Style::new().fg(theme.text_primary()).bg(theme.panel()),
        );
    }
}

fn lower_first(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}
