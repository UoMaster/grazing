use crate::overlay::SettingsOverlay;
use crate::ui::design;
use crate::ui::design::ModalWidth;
use crate::ui::modal::{self, Modal, Tone};
use crate::ui::widgets;
use crate::ui::overlay::*;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub(super) fn render(app: &App, overlay: &SettingsOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let area = buf.area;
    let theme = app.theme;
    let Some(modal) = Modal::render(
        buf,
        area,
        ModalWidth::Narrow,
        design::SETTINGS_HEIGHT,
        app.t("settings"),
        Tone::Normal,
        &theme,
    ) else {
        return;
    };
    hits.push(Hit::new(modal.body, HitAction::Scroll(ScrollArea::Settings)));
    if modal.body.height == 0 {
        return;
    }
    modal::section_title(
        buf,
        modal.body.x,
        modal.body.y,
        modal.body.width,
        app.t("general"),
        &theme,
    );
    if modal.body.height >= 2 {
        let row_y = modal.body.y + 1;
        let row = Rect::new(modal.body.x, row_y, modal.body.width, 1);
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
            app.t("language"),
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
            Rect::new(row.x, row.y, row.width.saturating_sub(1), 1),
            row.y,
            app.lang.label(),
            Style::new().fg(fg).bg(bg),
        );
        hits.push(Hit::new(row, HitAction::SettingsRow(0)));
    }
    if modal.body.height >= 4 {
        widgets::put(
            buf,
            modal.body.x + 2,
            modal.body.y + 3,
            modal.body.width.saturating_sub(2),
            app.t("changes apply immediately and are saved globally"),
            Style::new().fg(theme.text_muted()).bg(theme.panel()),
        );
    }
    if modal.body.height >= 5 {
        let y = modal.body.y + 4;
        if app.settings_saving {
            let text = format!("{} {}", app.spinner(), app.t("saving…"));
            widgets::put(
                buf,
                modal.body.x + 2,
                y,
                modal.body.width.saturating_sub(2),
                &text,
                Style::new().fg(theme.accent_color()).bg(theme.panel()),
            );
        } else if let Some(error) = overlay.error.as_deref().or(app.core_error.as_deref()) {
            let text = format!("! {error}");
            widgets::put(
                buf,
                modal.body.x + 2,
                y,
                modal.body.width.saturating_sub(2),
                &text,
                Style::new().fg(theme.danger()).bg(theme.panel()),
            );
        }
    }
    let hint = format!(
        "j/k {} · ↵ {} · esc {}",
        app.t("move"),
        app.t("change"),
        app.t("close")
    );
    modal::footer_hint(buf, modal.footer, &hint, &theme);
    hits.push(Hit::new(modal.footer, HitAction::OverlayClose));
}
