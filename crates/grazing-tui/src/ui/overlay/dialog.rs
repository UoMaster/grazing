use super::*;
use crate::overlay::{InputOverlay, PickerOverlay};
use crate::ui::design::ModalWidth;

pub(super) fn render_input(
    app: &App,
    input: &InputOverlay,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    let area = buf.area;
    let height = design::input_height(area, input.detail.len());
    let Some(modal) = Modal::render(
        buf,
        area,
        ModalWidth::Narrow,
        height,
        &input.title,
        Tone::Normal,
        theme,
    ) else {
        return;
    };
    let body = modal.body;
    put_row(
        buf,
        body,
        0,
        &input.label,
        Style::new().fg(theme.text_muted()).bg(theme.panel()),
    );
    if body.height > 1 {
        let field = Rect::new(body.x, body.y + 1, body.width, 1);
        widgets::field(buf, field, &input.input, true, theme);
    }
    for (index, detail) in input.detail.iter().enumerate() {
        put_row(
            buf,
            body,
            3 + index as u16,
            detail,
            Style::new().fg(theme.text_muted()).bg(theme.panel()),
        );
    }
    let message_row = 4 + input.detail.len() as u16;
    if input.error.is_some() {
        let text = format!("! {}", input.error.as_deref().unwrap_or_default());
        put_row(
            buf,
            body,
            message_row,
            &text,
            Style::new().fg(theme.danger()).bg(theme.panel()),
        );
    } else {
        put_row(
            buf,
            body,
            message_row,
            &input.hint,
            Style::new().fg(theme.text_faint()).bg(theme.panel()),
        );
    }
    let primary_label = format!("↵ {}", app.t(input.action.primary()));
    let cancel_label = format!("esc {}", app.t("Cancel"));
    let rects = modal::button_row(
        buf,
        modal.footer.x,
        modal.footer.y,
        modal.footer.right(),
        &[
            (&primary_label, ButtonKind::Primary),
            (&cancel_label, ButtonKind::Secondary),
        ],
        theme,
    );
    if let Some(rect) = rects.first() {
        hits.push(Hit::new(*rect, HitAction::InputSubmit));
    }
    if let Some(rect) = rects.get(1) {
        hits.push(Hit::new(*rect, HitAction::OverlayClose));
    }
}

pub(super) fn render_picker(
    app: &App,
    picker: &PickerOverlay,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    let area = buf.area;
    let height = design::list_modal_height(area, picker.items.len());
    let Some(modal) = Modal::render(
        buf,
        area,
        ModalWidth::Regular,
        height,
        &picker.title,
        Tone::Normal,
        theme,
    ) else {
        return;
    };
    let body = modal.body;
    if body.height < design::LIST_HEADER_ROWS {
        modal::hints(
            buf,
            modal.footer,
            &[
                ("type", app.t("Filter")),
                ("↵", app.t("Choose")),
                ("esc", app.t("Back")),
            ],
            theme,
        );
        return;
    }
    let visible = picker.visible();
    let count = visible.len().to_string();
    let count_width = console::measure_text_width(&count).min(4) as u16;
    widgets::put(
        buf,
        body.x,
        body.y,
        1,
        "/",
        Style::new().fg(theme.accent_color()).bg(theme.panel()),
    );
    let field = Rect::new(
        body.x + 2,
        body.y,
        body.width.saturating_sub(2 + count_width + 2).max(1),
        1,
    );
    widgets::field(buf, field, &picker.input, true, theme);
    if picker.input.is_empty() {
        widgets::put(
            buf,
            field.x + 1,
            field.y,
            field.width.saturating_sub(1),
            app.t("Type to filter"),
            Style::new()
                .fg(theme.text_faint())
                .bg(theme.control_active()),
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
        Rect::new(body.x, body.y + 2, body.width, 1),
        body.y + 2,
        Style::new().fg(theme.divider()).bg(theme.panel()),
    );
    let list = Rect::new(
        body.x,
        body.y + design::LIST_HEADER_ROWS,
        body.width,
        body.height.saturating_sub(design::LIST_HEADER_ROWS),
    );
    hits.push(Hit::new(list, HitAction::Scroll(ScrollArea::Picker)));
    let view = list.height as usize;
    let selected = picker.selected.min(visible.len().saturating_sub(1));
    let start = selected.saturating_sub(view.saturating_sub(1));
    for (row, position) in visible.iter().enumerate().skip(start).take(view) {
        let Some(item) = picker.items.get(*position) else {
            continue;
        };
        let y = list.y + (row - start) as u16;
        let is_selected = row == selected;
        let bg = if is_selected {
            theme.selection()
        } else {
            theme.panel()
        };
        let fg = if is_selected {
            theme.selection_fg()
        } else {
            theme.text_secondary()
        };
        let rect = Rect::new(list.x, y, list.width, 1);
        widgets::fill(buf, rect, Style::new().fg(fg).bg(bg));
        let current = picker.current.as_deref() == Some(item.as_str());
        widgets::put(
            buf,
            list.x,
            y,
            2,
            if is_selected { "▸" } else { " " },
            Style::new().fg(fg).bg(bg),
        );
        widgets::put(
            buf,
            list.x + 2,
            y,
            2,
            if current { "●" } else { " " },
            Style::new()
                .fg(if is_selected {
                    theme.selection_fg()
                } else {
                    theme.accent_color()
                })
                .bg(bg),
        );
        widgets::put(
            buf,
            list.x + 4,
            y,
            list.width.saturating_sub(4),
            item,
            Style::new().fg(fg).bg(bg).add_modifier(if is_selected {
                Modifier::BOLD
            } else {
                Modifier::empty()
            }),
        );
        hits.push(Hit::new(rect, HitAction::PickerItem(row)));
    }
    if visible.is_empty() {
        widgets::center_lines(
            buf,
            list,
            &[(
                app.t("No matches"),
                Style::new().fg(theme.text_faint()).bg(theme.panel()),
            )],
        );
    }
    modal::hints(
        buf,
        modal.footer,
        &[
            ("type", app.t("Filter")),
            ("↵", app.t("Choose")),
            ("esc", app.t("Back")),
        ],
        theme,
    );
    if visible.len() > view {
        widgets::scrollbar(
            buf,
            Rect::new(list.right(), list.y, 1, list.height),
            visible.len().saturating_sub(selected + 1),
            visible.len().saturating_sub(view),
            theme,
        );
    }
    hits.push(Hit::new(modal.footer, HitAction::OverlayClose));
}

fn put_row(buf: &mut Buffer, body: Rect, row: u16, text: &str, style: Style) {
    let y = body.y.saturating_add(row);
    if y < body.bottom() {
        widgets::put(buf, body.x, y, body.width, text, style);
    }
}
