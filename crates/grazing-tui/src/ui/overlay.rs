use crate::app::App;
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::overlay::{Overlay, PaletteOverlay};
use crate::theme::Theme;
use crate::ui::{build, design, modal, widgets};
use crate::ui::modal::{ButtonKind, Modal, Tone};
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
    let Some(modal) = Modal::render(
        buf,
        area,
        design::ModalWidth::Regular,
        design::HELP_HEIGHT,
        app.t("keys"),
        Tone::Normal,
        &theme,
    ) else {
        return;
    };
    let body = modal.body;
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Help)));
    let lines = help_lines(app.lang);
    let view = body.height as usize;
    let max_scroll = lines.len().saturating_sub(view);
    let scroll = scroll.min(max_scroll);
    for (y, line) in (body.y..).zip(lines.iter().skip(scroll).take(view)) {
        match line {
            HelpLine::Section(title) => {
                widgets::put(
                    buf,
                    body.x,
                    y,
                    body.width,
                    title,
                    Style::new()
                        .fg(theme.accent_color())
                        .bg(theme.panel())
                        .add_modifier(Modifier::BOLD),
                );
            }
            HelpLine::Item(key, text) => {
                widgets::put(
                    buf,
                    body.x + 2,
                    y,
                    design::HELP_KEY_COLUMN.saturating_sub(2),
                    key,
                    Style::new().fg(theme.text_primary()).bg(theme.panel()),
                );
                widgets::put(
                    buf,
                    body.x + design::HELP_KEY_COLUMN,
                    y,
                    body.width.saturating_sub(design::HELP_KEY_COLUMN),
                    text,
                    Style::new().fg(theme.text_muted()).bg(theme.panel()),
                );
            }
            HelpLine::Blank => {}
        }
    }
    let close_label = format!("esc {}", app.t("close"));
    let rects = modal::button_row(
        buf,
        modal.footer.x,
        modal.footer.y,
        modal.footer.right(),
        &[(&close_label, ButtonKind::Secondary)],
        &theme,
    );
    if let Some(rect) = rects.first() {
        hits.push(Hit::new(*rect, HitAction::HelpClose));
    }
    modal::footer_note(buf, modal.footer, "j/k", false, &theme);
    if max_scroll > 0 {
        widgets::scrollbar(
            buf,
            Rect::new(body.right(), body.y, 1, body.height),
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
    let height = design::list_modal_height(area, palette.items.len(), design::LIST_MIN_HEIGHT);
    let Some(modal) = Modal::render(
        buf,
        area,
        design::ModalWidth::Wide,
        height,
        app.t("command"),
        Tone::Normal,
        &theme,
    ) else {
        return;
    };
    let body = modal.body;
    if body.height < 3 {
        modal::footer_hint(buf, modal.footer, &app.t("type to filter"), &theme);
        return;
    }
    let visible = palette.visible();
    let count = visible.len().to_string();
    let count_width = console::measure_text_width(&count).min(4) as u16 + 1;
    let prefix_x = body.x;
    let field_x = prefix_x + 2;
    let field_width = body.width.saturating_sub(2 + count_width + 1);
    widgets::put(
        buf,
        prefix_x,
        body.y,
        1,
        "/",
        Style::new().fg(theme.accent_color()).bg(theme.panel()),
    );
    let field = Rect::new(field_x, body.y, field_width, 1);
    widgets::field(buf, field, &palette.input, true, &theme);
    if palette.input.is_empty() {
        widgets::put(
            buf,
            field.x + 1,
            field.y,
            field.width.saturating_sub(1),
            app.t("type to filter commands and workspaces"),
            Style::new().fg(theme.text_faint()).bg(theme.control_active()),
        );
    }
    widgets::put_right(
        buf,
        Rect::new(body.x, body.y, body.width, 1),
        body.y,
        &count,
        Style::new().fg(theme.text_faint()).bg(theme.panel()),
    );
    widgets::hline(
        buf,
        Rect::new(body.x, body.y + 1, body.width, 1),
        body.y + 1,
        Style::new().fg(theme.divider()).bg(theme.panel()),
    );
    let list = Rect::new(
        body.x,
        body.y + 2,
        body.width,
        body.height.saturating_sub(2),
    );
    hits.push(Hit::new(list, HitAction::Scroll(ScrollArea::Palette)));
    let view = list.height as usize;
    if view == 0 {
        return;
    }
    let selected_position = palette.selected.min(visible.len().saturating_sub(1));
    let start = selected_position.saturating_sub(view.saturating_sub(1));
    for (row, position) in visible.iter().enumerate().skip(start).take(view) {
        let Some(item) = palette.items.get(*position) else {
            continue;
        };
        let y = list.y + (row - start) as u16;
        let selected = row == selected_position;
        let bg = if selected {
            theme.selection()
        } else {
            theme.panel()
        };
        let fg = if selected {
            theme.selection_fg()
        } else {
            theme.text_primary()
        };
        let rect = Rect::new(list.x, y, list.width, 1);
        widgets::fill(buf, rect, Style::new().fg(fg).bg(bg));
        widgets::put(
            buf,
            list.x,
            y,
            2,
            if selected { "▸" } else { " " },
            Style::new().fg(fg).bg(bg),
        );
        let hint = item.hint.clone();
        let hint_width =
            console::measure_text_width(&hint).min(list.width as usize / 3 + 6) as u16;
        widgets::put(
            buf,
            list.x + 2,
            y,
            list.width.saturating_sub(hint_width + 4),
            &item.label,
            Style::new()
                .fg(fg)
                .bg(bg)
                .add_modifier(if selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        );
        widgets::put_right(
            buf,
            Rect::new(list.x, y, list.width.saturating_sub(1), 1),
            y,
            &hint,
            Style::new()
                .fg(if selected {
                    theme.selection_fg()
                } else {
                    theme.text_muted()
                })
                .bg(bg),
        );
        hits.push(Hit::new(rect, HitAction::PaletteItem(row)));
    }
    if visible.is_empty() {
        widgets::center_lines(
            buf,
            list,
            &[(
                app.t("no matches"),
                Style::new().fg(theme.text_faint()).bg(theme.panel()),
            )],
        );
    }
    let footer_text = format!(
        "{} · {} · {}",
        app.t("enter run"),
        app.t("esc close"),
        app.t("type to search")
    );
    modal::footer_hint(buf, modal.footer, &footer_text, &theme);
    if visible.len() > view {
        widgets::scrollbar(
            buf,
            Rect::new(list.right(), list.y, 1, list.height),
            visible.len().saturating_sub(selected_position + 1),
            visible.len().saturating_sub(view),
            &theme,
        );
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
    let content_width = context
        .items
        .iter()
        .map(|item| {
            console::measure_text_width(&item.label) as u16
                + console::measure_text_width(&item.hint) as u16
                + 8
        })
        .max()
        .unwrap_or(20);
    let max_width = area
        .width
        .saturating_sub(design::MODAL_MARGIN_X)
        .min(design::CONTEXT_MAX_WIDTH);
    let width = content_width.clamp(24.min(max_width.max(1)), max_width.max(1));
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
    let border = Style::new().fg(theme.accent_color()).bg(theme.panel());
    if let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel())) {
        widgets::panel_title(
            buf,
            rect,
            &context.title,
            Style::new()
                .fg(theme.accent_color())
                .bg(theme.panel())
                .add_modifier(Modifier::BOLD),
            Style::new().bg(theme.panel()),
        );
        let content_x = inner.x + design::MODAL_PAD_X;
        let content_width = inner.width.saturating_sub(design::MODAL_PAD_X * 2);
        hits.push(Hit::new(inner, HitAction::Scroll(ScrollArea::Context)));
        for (index, item) in context.items.iter().enumerate() {
            if inner.y + index as u16 >= inner.bottom() {
                break;
            }
            let y = inner.y + index as u16;
            let selected = index == context.selected;
            let bg = if selected {
                theme.selection()
            } else {
                theme.panel()
            };
            let fg = if selected {
                theme.selection_fg()
            } else {
                theme.text_primary()
            };
            let rect = Rect::new(content_x, y, content_width, 1);
            widgets::fill(buf, rect, Style::new().fg(fg).bg(bg));
            widgets::put(
                buf,
                content_x,
                y,
                2,
                if selected { "▸" } else { " " },
                Style::new().fg(fg).bg(bg),
            );
            widgets::put(
                buf,
                content_x + 2,
                y,
                content_width.saturating_sub(2),
                &item.label,
                Style::new()
                    .fg(fg)
                    .bg(bg)
                    .add_modifier(if selected {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            );
            if !item.hint.is_empty() {
                widgets::put_right(
                    buf,
                    Rect::new(content_x, y, content_width.saturating_sub(1), 1),
                    y,
                    &item.hint,
                    Style::new()
                        .fg(if selected {
                            theme.selection_fg()
                        } else {
                            theme.text_muted()
                        })
                        .bg(bg),
                );
            }
            hits.push(Hit::new(rect, HitAction::ContextItem(index)));
        }
    }
}
