use crate::overlay::ThemeOverlay;
use crate::theme::{THEME_NAMES, canonical_theme_name, resolve_manual};
use crate::ui::design;
use crate::ui::design::ModalWidth;
use crate::ui::modal::{self, ButtonKind, Modal, Tone};
use crate::ui::overlay::*;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub(super) fn render(app: &App, overlay: &ThemeOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let area = buf.area;
    let theme = app.theme;
    let max = area.height.saturating_sub(design::MODAL_MARGIN_Y);
    let requested = (THEME_NAMES.len() as u16 + 4)
        .clamp(12, design::LIST_MAX_HEIGHT)
        .max(12);
    let height = requested.min(max).max(3);
    let Some(modal) = Modal::render(
        buf,
        area,
        ModalWidth::Narrow,
        height,
        app.t("Theme"),
        Tone::Normal,
        &theme,
    ) else {
        return;
    };
    let list = modal.body;
    let view = list.height as usize;
    let selected = overlay.selected.min(THEME_NAMES.len().saturating_sub(1));
    let scroll = selected.saturating_sub(view.saturating_sub(1));
    let current = canonical_theme_name(&overlay.original_name);
    for (offset, index) in (scroll..THEME_NAMES.len()).enumerate() {
        if offset >= view {
            break;
        }
        let name = THEME_NAMES[index];
        let y = list.y + offset as u16;
        let active = Some(name) == current;
        let selected_row = index == selected;
        let bg = if selected_row {
            theme.selection()
        } else {
            theme.panel()
        };
        let fg = if selected_row {
            theme.selection_fg()
        } else {
            theme.text_secondary()
        };
        let row = Rect::new(list.x, y, list.width, 1);
        widgets::fill(buf, row, Style::new().fg(fg).bg(bg));
        widgets::put(
            buf,
            row.x,
            y,
            2,
            if selected_row { "▸" } else { " " },
            Style::new().fg(fg).bg(bg),
        );
        widgets::put(
            buf,
            row.x + 2,
            y,
            2,
            if active { "●" } else { " " },
            Style::new()
                .fg(if selected_row {
                    theme.selection_fg()
                } else {
                    theme.accent_color()
                })
                .bg(bg),
        );
        let show_swatches = row.width >= 36;
        let show_current = row.width >= 46;
        widgets::put(
            buf,
            row.x + 4,
            y,
            if show_swatches {
                22
            } else {
                row.width.saturating_sub(4)
            },
            name,
            Style::new()
                .fg(if active { theme.selection_fg() } else { fg })
                .bg(bg)
                .add_modifier(if active {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        );
        if show_swatches {
            let (preview, _) = resolve_manual(&app.theme_config, name);
            let preview = if app.theme.is_monochrome() {
                preview.monochrome()
            } else {
                preview
            };
            for (slot, color) in [preview.accent_color(), preview.success(), preview.special()]
                .into_iter()
                .enumerate()
            {
                widgets::put(
                    buf,
                    row.x + 27 + slot as u16 * 3,
                    y,
                    2,
                    "██",
                    Style::new().fg(color).bg(bg),
                );
            }
        }
        if show_current && active {
            widgets::put(
                buf,
                row.x + 38,
                y,
                row.width.saturating_sub(38),
                app.t("Current"),
                Style::new().fg(fg).bg(bg),
            );
        }
        hits.push(Hit::new(row, HitAction::ThemeSelect(index)));
    }
    if view > 0 && THEME_NAMES.len() > view {
        widgets::scrollbar(
            buf,
            Rect::new(list.right(), list.y, 1, list.height),
            THEME_NAMES.len().saturating_sub(selected + 1),
            THEME_NAMES.len().saturating_sub(view),
            &theme,
        );
    }
    let apply_label = format!("↵ {}", app.t("Apply"));
    let cancel_label = format!("esc {}", app.t("Cancel"));
    let rects = modal::button_row(
        buf,
        modal.footer.x,
        modal.footer.y,
        modal.footer.right(),
        &[
            (&apply_label, ButtonKind::Primary),
            (&cancel_label, ButtonKind::Secondary),
        ],
        &theme,
    );
    if let Some(rect) = rects.first() {
        hits.push(Hit::new(*rect, HitAction::ThemeApply));
    }
    if let Some(rect) = rects.get(1) {
        hits.push(Hit::new(*rect, HitAction::ThemeCancel));
    }
    let count = THEME_NAMES.len().to_string();
    let fallback = app.tr("{count} built-in themes", &[("count", &count)]);
    let message = overlay.error.as_deref().unwrap_or(&fallback);
    let used = rects
        .last()
        .map(|rect| rect.right().saturating_add(design::INLINE_GAP))
        .unwrap_or(modal.footer.x);
    let room = modal.footer.right().saturating_sub(used);
    if room >= 8 {
        widgets::put(
            buf,
            used,
            modal.footer.y,
            room,
            message,
            Style::new()
                .fg(if overlay.error.is_some() {
                    theme.danger()
                } else {
                    theme.text_faint()
                })
                .bg(theme.panel()),
        );
    }
}
