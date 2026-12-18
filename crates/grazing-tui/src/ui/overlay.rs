use crate::app::App;
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::overlay::{Overlay, PaletteOverlay};
use crate::theme::Theme;
use crate::ui::{build, widgets};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

mod agents;
pub(crate) mod confirm;
mod dialog;
mod settings;
mod theme;

pub fn render(app: &App, overlay: &Overlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    match overlay {
        Overlay::Help(help) => render_help(app, help.scroll, buf, hits),
        Overlay::Palette(palette) => render_palette(app, palette, buf, hits),
        Overlay::Context(context) => render_context(app, context, buf, hits),
        Overlay::Confirm(confirm) => confirm::render(app, confirm, buf, hits),
        Overlay::Input(input) => dialog::render_input(app, input, buf, hits, &theme),
        Overlay::Picker(picker) => dialog::render_picker(app, picker, buf, hits, &theme),
        Overlay::Build(state) => build::render(app, state, buf, hits),
        Overlay::AgentTools(state) => agents::render(app, state, buf, hits),
        Overlay::Theme(overlay) => theme::render(app, overlay, buf, hits),
        Overlay::Settings(overlay) => settings::render(app, overlay, buf, hits),
    }
}

pub(super) fn rect_for(area: Rect, width: u16, height: u16) -> Option<Rect> {
    widgets::centered(area, width, height)
}

fn render_help(app: &App, scroll: usize, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let Some(rect) = rect_for(area, 76, 24) else {
        return;
    };
    let border = Style::new().fg(theme.accent).bg(theme.panel_bg);
    let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel_bg)) else {
        return;
    };
    widgets::panel_title(
        buf,
        rect,
        app.t("keys"),
        Style::new()
            .fg(theme.accent)
            .bg(theme.panel_bg)
            .add_modifier(Modifier::BOLD),
        Style::new().bg(theme.panel_bg),
    );
    let close_width = console::measure_text_width(&format!(
        " {} ",
        app.tr("esc {action}", &[("action", app.t("close"))])
    )) as u16;
    let close = Rect::new(
        inner.right().saturating_sub(close_width),
        inner.y,
        close_width,
        1,
    );
    let close_label = format!(
        " {} ",
        app.tr("esc {action}", &[("action", app.t("close"))])
    );
    widgets::button(
        buf,
        close,
        &close_label,
        Style::new()
            .fg(theme.accent_foreground())
            .bg(theme.accent)
            .add_modifier(Modifier::BOLD),
    );
    hits.push(Hit::new(close, HitAction::HelpClose));
    let lines = help_lines(app.lang);
    let body = Rect::new(
        inner.x,
        inner.y + 1,
        inner.width,
        inner.height.saturating_sub(2),
    );
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Help)));
    let view = body.height as usize;
    let max_scroll = lines.len().saturating_sub(view);
    let scroll = scroll.min(max_scroll);
    for (y, line) in (body.y..).zip(lines.iter().skip(scroll).take(view)) {
        match line {
            HelpLine::Section(title) => {
                widgets::put(
                    buf,
                    inner.x,
                    y,
                    inner.width,
                    title,
                    Style::new()
                        .fg(theme.accent)
                        .bg(theme.panel_bg)
                        .add_modifier(Modifier::BOLD),
                );
            }
            HelpLine::Item(key, text) => {
                widgets::put(
                    buf,
                    inner.x + 2,
                    y,
                    inner.width.saturating_sub(2),
                    key,
                    Style::new().fg(theme.text).bg(theme.panel_bg),
                );
                widgets::put(
                    buf,
                    inner.x + 14,
                    y,
                    inner.width.saturating_sub(14),
                    text,
                    Style::new().fg(theme.overlay1).bg(theme.panel_bg),
                );
            }
            HelpLine::Blank => {}
        }
    }
    widgets::put(
        buf,
        inner.x,
        inner.bottom().saturating_sub(1),
        inner.width,
        &format!(" {}", app.t("j/k scroll · esc close")),
        Style::new().fg(theme.overlay0).bg(theme.panel_bg),
    );
    if max_scroll > 0 {
        widgets::scrollbar(
            buf,
            Rect::new(body.right().saturating_sub(1), body.y, 1, body.height),
            max_scroll.saturating_sub(scroll),
            max_scroll,
            &theme,
        );
    }
}

enum HelpLine {
    Section(&'static str),
    Item(&'static str, &'static str),
    Blank,
}

fn help_lines(lang: crate::i18n::Language) -> Vec<HelpLine> {
    use crate::i18n::t;
    use HelpLine::*;
    vec![
        Section(t(lang, "navigation")),
        Item("j/k  ↑/↓", t(lang, "move selection")),
        Item("h/l  ←/→", t(lang, "sidebar / main")),
        Item("[ / ]", t(lang, "previous / next workspace")),
        Item("g / G", t(lang, "first / last")),
        Item("tab", t(lang, "next view")),
        Item("1 / 2 / 3", t(lang, "overview / changes / activity")),
        Item("m", t(lang, "context menu")),
        Item("↵", t(lang, "open, menu, or patch")),
        Item("esc", t(lang, "back")),
        Item("z", t(lang, "show or hide the sidebar")),
        Blank,
        Section(t(lang, "mouse")),
        Item(t(lang, "click"), t(lang, "open, focus, or run")),
        Item(t(lang, "drag"), t(lang, "select and copy text")),
        Blank,
        Section(t(lang, "workspaces")),
        Item("n", t(lang, "new workspace")),
        Item("a", t(lang, "add project")),
        Item("x", t(lang, "run command in every project")),
        Item("d / D", t(lang, "changes · all / project")),
        Item("y / o", t(lang, "copy / open path")),
        Item("r", t(lang, "refresh")),
        Item("F", t(lang, "fetch remotes and refresh status")),
        Item("u", t(lang, "upgrade or check for updates")),
        Item("X", t(lang, "remove workspace from its menu")),
        Blank,
        Section(t(lang, "changes")),
        Item("w / S / b", t(lang, "working / staged / base")),
        Item("A", t(lang, "toggle all projects or one")),
        Item("enter / space", t(lang, "open directory or focus patch")),
        Item("h / l", t(lang, "fold tree / pan focused patch")),
        Item("W", t(lang, "wrap or unwrap long lines")),
        Item("0", t(lang, "reset the patch pan")),
        Item("f", t(lang, "fullscreen changes")),
        Blank,
        Section(t(lang, "git status")),
        Item(t(lang, "changes"), t(lang, "files modified in the project")),
        Item(
            t(lang, "ahead"),
            t(lang, "commits on top of the local base ref"),
        ),
        Item(
            t(lang, "sync"),
            t(lang, "yes when the local base ref has commits to bring in"),
        ),
        Item(
            t(lang, "pull"),
            t(lang, "commits behind the local base ref"),
        ),
        Item(t(lang, "push"), t(lang, "commits not pushed to the remote")),
        Item(t(lang, "conflict"), t(lang, "files with merge conflicts")),
        Item(
            t(lang, "local refs"),
            t(
                lang,
                "ahead/behind use local refs and do not fetch; press F to fetch",
            ),
        ),
        Blank,
        Section(t(lang, "everywhere")),
        Item("/", t(lang, "filter workspaces")),
        Item("^p  :", t(lang, "command palette")),
        Item("t", t(lang, "theme")),
        Item("s", t(lang, "settings")),
        Item("?", t(lang, "this help")),
        Item("q  ^c", t(lang, "quit")),
    ]
}

fn render_palette(app: &App, palette: &PaletteOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let height = ((palette.items.len() as u16) + 7)
        .clamp(14, 26)
        .min(area.height.saturating_sub(2));
    let Some(rect) = rect_for(area, 88, height) else {
        return;
    };
    let border = Style::new().fg(theme.accent).bg(theme.panel_bg);
    if let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel_bg)) {
        widgets::panel_title(
            buf,
            rect,
            app.t("command"),
            Style::new()
                .fg(theme.accent)
                .bg(theme.panel_bg)
                .add_modifier(Modifier::BOLD),
            Style::new().bg(theme.panel_bg),
        );
        widgets::put(
            buf,
            inner.x,
            inner.y,
            inner.width,
            "/",
            Style::new().fg(theme.accent).bg(theme.panel_bg),
        );
        let field = Rect::new(inner.x + 2, inner.y, inner.width.saturating_sub(2), 1);
        widgets::field(buf, field, &palette.input, true, &theme);
        if palette.input.is_empty() {
            widgets::put(
                buf,
                field.x + 1,
                field.y,
                field.width.saturating_sub(1),
                app.t("type to filter commands and workspaces"),
                Style::new().fg(theme.overlay0).bg(theme.surface1),
            );
        }
        let visible = palette.visible();
        let selected_position = palette.selected.min(visible.len().saturating_sub(1));
        widgets::put_right(
            buf,
            Rect::new(inner.x, inner.y, inner.width.saturating_sub(1), 1),
            inner.y,
            &format!("{}", visible.len()),
            Style::new().fg(theme.overlay0).bg(theme.panel_bg),
        );
        widgets::hline(
            buf,
            Rect::new(inner.x, inner.y + 1, inner.width, 1),
            inner.y + 1,
            Style::new().fg(theme.surface1).bg(theme.panel_bg),
        );
        let body = Rect::new(
            inner.x,
            inner.y + 2,
            inner.width,
            inner.height.saturating_sub(3),
        );
        hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Palette)));
        let view = body.height as usize;
        if view == 0 {
            return;
        }
        let start = selected_position.saturating_sub(view.saturating_sub(1));
        for (row, position) in visible.iter().enumerate().skip(start).take(view) {
            let Some(item) = palette.items.get(*position) else {
                continue;
            };
            let y = body.y + (row - start) as u16;
            let selected = row == selected_position;
            let bg = if selected {
                theme.accent
            } else {
                theme.panel_bg
            };
            let fg = if selected {
                theme.accent_foreground()
            } else {
                theme.text
            };
            let rect = Rect::new(body.x, y, body.width, 1);
            widgets::fill(buf, rect, Style::new().fg(fg).bg(bg));
            let hint = item.hint.clone();
            let hint_width =
                console::measure_text_width(&hint).min(body.width as usize / 3 + 6) as u16;
            widgets::put(
                buf,
                body.x + 1,
                y,
                body.width.saturating_sub(hint_width + 3),
                &item.label,
                Style::new().fg(fg).bg(bg).add_modifier(if selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
            );
            widgets::put_right(
                buf,
                Rect::new(body.x, y, body.width.saturating_sub(1), 1),
                y,
                &hint,
                Style::new()
                    .fg(if selected {
                        theme.accent_foreground()
                    } else {
                        theme.overlay1
                    })
                    .bg(bg),
            );
            hits.push(Hit::new(rect, HitAction::PaletteItem(row)));
        }
        if visible.is_empty() {
            widgets::put(
                buf,
                body.x + 2,
                body.y,
                body.width.saturating_sub(2),
                app.t("no matches"),
                Style::new().fg(theme.overlay0).bg(theme.panel_bg),
            );
        }
        let footer = Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1);
        widgets::put(
            buf,
            footer.x,
            footer.y,
            footer.width,
            &format!(" {}", app.t("enter run · esc close · type to search")),
            Style::new().fg(theme.overlay0).bg(theme.panel_bg),
        );
        if visible.len() > view {
            widgets::scrollbar(
                buf,
                Rect::new(body.right().saturating_sub(1), body.y, 1, body.height),
                visible.len().saturating_sub(selected_position + 1),
                visible.len().saturating_sub(view),
                &theme,
            );
        }
    }
}

fn render_context(
    app: &App,
    context: &crate::overlay::ContextOverlay,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
) {
    let theme = app.theme;
    let area = buf.area;
    let width = context
        .items
        .iter()
        .map(|item| {
            console::measure_text_width(&item.label) as u16
                + console::measure_text_width(&item.hint) as u16
                + 8
        })
        .max()
        .unwrap_or(20)
        .clamp(20, area.width.saturating_sub(4).max(20));
    let height = (context.items.len() as u16 + 2).min(area.height.saturating_sub(2));
    if height < 3 {
        return;
    }
    let (x, y) = match context.anchor {
        Some((anchor_x, anchor_y)) => (
            anchor_x.min(area.right().saturating_sub(width)),
            anchor_y.min(area.bottom().saturating_sub(height)),
        ),
        None => (
            area.x + (area.width.saturating_sub(width)) * 3 / 5,
            area.y + 5.min(area.height.saturating_sub(height)),
        ),
    };
    let rect = Rect::new(x, y, width, height);
    let border = Style::new().fg(theme.accent).bg(theme.panel_bg);
    if let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel_bg)) {
        widgets::panel_title(
            buf,
            rect,
            &context.title,
            Style::new().fg(theme.accent).bg(theme.panel_bg),
            Style::new().bg(theme.panel_bg),
        );
        hits.push(Hit::new(inner, HitAction::Scroll(ScrollArea::Context)));
        for (index, item) in context.items.iter().enumerate() {
            if inner.y + index as u16 >= inner.bottom() {
                break;
            }
            let y = inner.y + index as u16;
            let selected = index == context.selected;
            let bg = if selected {
                theme.accent
            } else {
                theme.panel_bg
            };
            let fg = if selected {
                theme.accent_foreground()
            } else {
                theme.text
            };
            let rect = Rect::new(inner.x, y, inner.width, 1);
            widgets::fill(buf, rect, Style::new().fg(fg).bg(bg));
            widgets::put(
                buf,
                inner.x + 1,
                y,
                inner.width.saturating_sub(1),
                &item.label,
                Style::new().fg(fg).bg(bg).add_modifier(if selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
            );
            if !item.hint.is_empty() {
                widgets::put_right(
                    buf,
                    Rect::new(inner.x, y, inner.width.saturating_sub(1), 1),
                    y,
                    &item.hint,
                    Style::new()
                        .fg(if selected {
                            theme.accent_foreground()
                        } else {
                            theme.overlay1
                        })
                        .bg(bg),
                );
            }
            hits.push(Hit::new(rect, HitAction::ContextItem(index)));
        }
    }
}
