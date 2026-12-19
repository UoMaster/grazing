use super::*;
use crate::overlay::PaletteOverlay;
use crate::ui::design;

pub(super) fn render(app: &App, palette: &PaletteOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let height = design::list_modal_height(area, palette.items.len());
    let Some(modal) = Modal::render(
        buf,
        area,
        design::ModalWidth::Wide,
        height,
        app.t("Command"),
        Tone::Normal,
        &theme,
    ) else {
        return;
    };
    let body = modal.body;
    if body.height < design::LIST_HEADER_ROWS {
        modal::hints(
            buf,
            modal.footer,
            &[
                ("enter", app.t("Run")),
                ("esc", app.t("Close")),
                ("type", app.t("Search")),
            ],
            &theme,
        );
        return;
    }
    let visible = palette.visible();
    let count = visible.len().to_string();
    let count_width = console::measure_text_width(&count).min(4) as u16;
    let prefix_x = body.x;
    let field_x = prefix_x + 2;
    let field_width = body.width.saturating_sub(2 + count_width + 2).max(1);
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
            app.t("Type to filter commands and workspaces"),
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
        let hint_width = console::measure_text_width(&hint).min(list.width as usize / 3 + 6) as u16;
        widgets::put(
            buf,
            list.x + 2,
            y,
            list.width.saturating_sub(hint_width + 4),
            &item.label,
            Style::new().fg(fg).bg(bg).add_modifier(if selected {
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
                app.t("No matches"),
                Style::new().fg(theme.text_faint()).bg(theme.panel()),
            )],
        );
    }
    modal::hints(
        buf,
        modal.footer,
        &[
            ("enter", app.t("Run")),
            ("esc", app.t("Close")),
            ("type", app.t("Search")),
        ],
        &theme,
    );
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
