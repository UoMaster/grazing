use super::*;
use crate::overlay::{InputOverlay, PickerOverlay};

pub(super) fn render_input(
    app: &App,
    input: &InputOverlay,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    let area = buf.area;
    let extra = input.detail.len() as u16;
    let Some(rect) = rect_for(area, 68, 9 + extra) else {
        return;
    };
    let border = Style::new().fg(theme.accent).bg(theme.panel_bg);
    if let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel_bg)) {
        widgets::panel_title(
            buf,
            rect,
            &input.title,
            Style::new()
                .fg(theme.accent)
                .bg(theme.panel_bg)
                .add_modifier(Modifier::BOLD),
            Style::new().bg(theme.panel_bg),
        );
        widgets::put(
            buf,
            inner.x + 1,
            inner.y + 1,
            inner.width.saturating_sub(1),
            &input.label,
            Style::new().fg(theme.overlay1).bg(theme.panel_bg),
        );
        widgets::field(
            buf,
            Rect::new(inner.x + 1, inner.y + 2, inner.width.saturating_sub(2), 1),
            &input.input,
            true,
            theme,
        );
        for (index, detail) in input.detail.iter().enumerate() {
            widgets::put(
                buf,
                inner.x + 1,
                inner.y + 4 + index as u16,
                inner.width.saturating_sub(1),
                detail,
                Style::new().fg(theme.overlay1).bg(theme.panel_bg),
            );
        }
        let message_y = inner.y + 4 + extra;
        let message = input.error.as_deref().unwrap_or(&input.hint);
        widgets::put(
            buf,
            inner.x + 1,
            message_y,
            inner.width.saturating_sub(1),
            message,
            Style::new()
                .fg(if input.error.is_some() {
                    theme.red
                } else {
                    theme.overlay0
                })
                .bg(theme.panel_bg),
        );
        let primary_label = format!(
            " {} ",
            app.tr("↵ {action}", &[("action", app.t(input.action.primary()))])
        );
        let cancel_label = format!(
            " {} ",
            app.tr("esc {action}", &[("action", app.t("cancel"))])
        );
        let primary_width = console::measure_text_width(&primary_label) as u16 + 1;
        let cancel_width = console::measure_text_width(&cancel_label) as u16 + 1;
        let primary = Rect::new(inner.x, inner.bottom().saturating_sub(1), primary_width, 1);
        let cancel = Rect::new(
            inner.x + primary_width + 2,
            inner.bottom().saturating_sub(1),
            cancel_width,
            1,
        );
        widgets::button(
            buf,
            primary,
            &primary_label,
            Style::new()
                .fg(theme.accent_foreground())
                .bg(theme.accent)
                .add_modifier(Modifier::BOLD),
        );
        widgets::button(
            buf,
            cancel,
            &cancel_label,
            Style::new().fg(theme.text).bg(theme.surface0),
        );
        hits.push(Hit::new(primary, HitAction::InputSubmit));
        hits.push(Hit::new(cancel, HitAction::OverlayClose));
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
    let height = ((picker.items.len() as u16) + 7)
        .clamp(12, 26)
        .min(area.height.saturating_sub(2));
    let Some(rect) = rect_for(area, 72, height) else {
        return;
    };
    let border = Style::new().fg(theme.accent).bg(theme.panel_bg);
    if let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel_bg)) {
        widgets::panel_title(
            buf,
            rect,
            &picker.title,
            Style::new()
                .fg(theme.accent)
                .bg(theme.panel_bg)
                .add_modifier(Modifier::BOLD),
            Style::new().bg(theme.panel_bg),
        );
        let field = Rect::new(inner.x, inner.y, inner.width, 1);
        widgets::field(buf, field, &picker.input, true, theme);
        if picker.input.is_empty() {
            widgets::put(
                buf,
                field.x + 1,
                field.y,
                field.width.saturating_sub(1),
                app.t("type to filter"),
                Style::new().fg(theme.overlay0).bg(theme.surface1),
            );
        }
        let visible = picker.visible();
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
            inner.height.saturating_sub(4),
        );
        hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Picker)));
        let view = body.height as usize;
        let selected = picker.selected.min(visible.len().saturating_sub(1));
        let start = selected.saturating_sub(view.saturating_sub(1));
        for (row, position) in visible.iter().enumerate().skip(start).take(view) {
            let Some(item) = picker.items.get(*position) else {
                continue;
            };
            let y = body.y + (row - start) as u16;
            let is_selected = row == selected;
            let bg = if is_selected {
                theme.active_row_bg
            } else {
                theme.panel_bg
            };
            let rect = Rect::new(body.x, y, body.width, 1);
            widgets::fill(buf, rect, Style::new().bg(bg));
            let current = picker.current.as_deref() == Some(item.as_str());
            widgets::put(
                buf,
                body.x + 1,
                y,
                body.width.saturating_sub(1),
                if current { "●" } else { " " },
                Style::new()
                    .fg(if current {
                        theme.accent
                    } else {
                        theme.overlay0
                    })
                    .bg(bg),
            );
            widgets::put(
                buf,
                body.x + 3,
                y,
                body.width.saturating_sub(3),
                item,
                Style::new()
                    .fg(if is_selected {
                        theme.text
                    } else {
                        theme.subtext0
                    })
                    .bg(bg)
                    .add_modifier(if is_selected {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            );
            hits.push(Hit::new(rect, HitAction::PickerItem(row)));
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
        widgets::put(
            buf,
            inner.x,
            inner.bottom().saturating_sub(1),
            inner.width,
            &format!(" {}", picker.hint),
            Style::new().fg(theme.overlay0).bg(theme.panel_bg),
        );
        if visible.len() > view {
            widgets::scrollbar(
                buf,
                Rect::new(body.right().saturating_sub(1), body.y, 1, body.height),
                visible.len().saturating_sub(selected + 1),
                visible.len().saturating_sub(view),
                theme,
            );
        }
        hits.push(Hit::new(
            Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1),
            HitAction::OverlayClose,
        ));
    }
}
