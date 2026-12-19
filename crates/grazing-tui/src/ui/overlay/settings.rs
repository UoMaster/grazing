use crate::overlay::SettingsOverlay;
use crate::ui::design;
use crate::ui::design::ModalWidth;
use crate::ui::modal::{self, Modal, Tone};
use crate::ui::overlay::*;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub(super) fn render(app: &App, overlay: &SettingsOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let area = buf.area;
    let theme = app.theme;
    let status = app.settings_saving || overlay.error.is_some() || app.core_error.is_some();
    let Some(modal) = Modal::render(
        buf,
        area,
        ModalWidth::Narrow,
        design::settings_height(area, status),
        app.t("Settings"),
        Tone::Normal,
        &theme,
    ) else {
        return;
    };
    let body = modal.body;
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Settings)));
    if body.height == 0 {
        return;
    }
    modal::section_title(buf, body.x, body.y, body.width, app.t("General"), &theme);
    if body.height >= 3 {
        let row_y = body.y + 2;
        let row = Rect::new(body.x, row_y, body.width, 1);
        let selected = overlay.selected == 0;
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
        widgets::fill(buf, row, Style::new().bg(bg));
        widgets::put(
            buf,
            row.x,
            row.y,
            2,
            if selected { "▸" } else { " " },
            Style::new().fg(fg).bg(bg),
        );
        widgets::put(
            buf,
            row.x + 2,
            row.y,
            row.width.saturating_sub(2),
            app.t("Language"),
            Style::new().fg(fg).bg(bg).add_modifier(if selected {
                Modifier::BOLD
            } else {
                Modifier::empty()
            }),
        );
        widgets::put_right(
            buf,
            Rect::new(row.x, row.y, row.width, 1),
            row.y,
            app.lang.label(),
            Style::new().fg(fg).bg(bg),
        );
        hits.push(Hit::new(row, HitAction::SettingsRow(0)));
    }
    if body.height >= 5 {
        widgets::put(
            buf,
            body.x,
            body.y + 4,
            body.width,
            app.t("Changes apply immediately and are saved globally"),
            Style::new().fg(theme.text_muted()).bg(theme.panel()),
        );
    }
    if status && body.height >= 7 {
        let y = body.y + 6;
        if app.settings_saving {
            let text = format!("{} {}", app.spinner(), app.t("Saving…"));
            widgets::put(
                buf,
                body.x,
                y,
                body.width,
                &text,
                Style::new().fg(theme.accent_color()).bg(theme.panel()),
            );
        } else if let Some(error) = overlay.error.as_deref().or(app.core_error.as_deref()) {
            let text = format!("! {error}");
            widgets::put(
                buf,
                body.x,
                y,
                body.width,
                &text,
                Style::new().fg(theme.danger()).bg(theme.panel()),
            );
        }
    }
    modal::hints(
        buf,
        modal.footer,
        &[
            ("j/k", app.t("Move")),
            ("↵", app.t("Change")),
            ("esc", app.t("Close")),
        ],
        &theme,
    );
    hits.push(Hit::new(modal.footer, HitAction::OverlayClose));
}
