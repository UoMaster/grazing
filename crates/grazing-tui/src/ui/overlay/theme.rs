use super::*;
use crate::overlay::ThemeOverlay;
use crate::theme::{THEME_NAMES, canonical_theme_name, resolve_manual};

pub(super) fn render(app: &App, overlay: &ThemeOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let area = buf.area;
    let height = (THEME_NAMES.len() as u16 + 7)
        .clamp(14, 30)
        .min(area.height.saturating_sub(2));
    let Some(rect) = rect_for(area, 64, height) else {
        return;
    };
    let theme = app.theme;
    let border = Style::new().fg(theme.accent).bg(theme.panel_bg);
    let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel_bg)) else {
        return;
    };
    widgets::panel_title(
        buf,
        rect,
        app.t("theme"),
        Style::new()
            .fg(theme.accent)
            .bg(theme.panel_bg)
            .add_modifier(Modifier::BOLD),
        Style::new().bg(theme.panel_bg),
    );
    widgets::put(
        buf,
        inner.x + 1,
        inner.y,
        inner.width.saturating_sub(2),
        app.t("j/k preview · ↵ apply · esc cancel"),
        Style::new().fg(theme.overlay1).bg(theme.panel_bg),
    );
    widgets::hline(
        buf,
        Rect::new(inner.x, inner.y + 1, inner.width, 1),
        inner.y + 1,
        Style::new().fg(theme.surface1).bg(theme.panel_bg),
    );
    let footer = inner.bottom().saturating_sub(1);
    let list = Rect::new(
        inner.x,
        inner.y + 2,
        inner.width,
        footer.saturating_sub(inner.y + 2),
    );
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
            theme.active_row_bg
        } else {
            theme.panel_bg
        };
        let fg = if selected_row {
            theme.text
        } else {
            theme.subtext0
        };
        let row = Rect::new(list.x, y, list.width, 1);
        widgets::fill(buf, row, Style::new().fg(fg).bg(bg));
        widgets::put(
            buf,
            row.x,
            y,
            2,
            if active { "●" } else { " " },
            Style::new().fg(theme.accent).bg(bg),
        );
        widgets::put(
            buf,
            row.x + 2,
            y,
            24,
            name,
            Style::new()
                .fg(if active { theme.text } else { fg })
                .bg(bg)
                .add_modifier(if active {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        );
        let (preview, _) = resolve_manual(&app.theme_config, name);
        for (slot, color) in [preview.accent, preview.green, preview.mauve]
            .into_iter()
            .enumerate()
        {
            widgets::put(
                buf,
                row.x + 28 + slot as u16 * 3,
                y,
                2,
                "██",
                Style::new().fg(color).bg(bg),
            );
        }
        widgets::put(
            buf,
            row.x + 38,
            y,
            row.width.saturating_sub(38),
            if active { app.t("current") } else { "" },
            Style::new().fg(theme.overlay1).bg(bg),
        );
        hits.push(Hit::new(row, HitAction::ThemeSelect(index)));
    }
    let apply_label = format!(" {} ", app.tr("↵ {action}", &[("action", app.t("apply"))]));
    let cancel_label = format!(
        " {} ",
        app.tr("esc {action}", &[("action", app.t("cancel"))])
    );
    let apply_width = console::measure_text_width(&apply_label) as u16 + 1;
    let cancel_width = console::measure_text_width(&cancel_label) as u16 + 1;
    let apply = Rect::new(inner.x, footer, apply_width, 1);
    let cancel = Rect::new(inner.x + apply_width + 2, footer, cancel_width, 1);
    widgets::button(
        buf,
        apply,
        &apply_label,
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
    let count = THEME_NAMES.len().to_string();
    let fallback = app.tr("{count} built-in themes", &[("count", &count)]);
    let message_x = inner.x + apply_width + cancel_width + 4;
    widgets::put(
        buf,
        message_x,
        footer,
        inner
            .width
            .saturating_sub(message_x.saturating_sub(inner.x)),
        overlay.error.as_deref().unwrap_or(&fallback),
        Style::new()
            .fg(if overlay.error.is_some() {
                theme.red
            } else {
                theme.overlay0
            })
            .bg(theme.panel_bg),
    );
    hits.push(Hit::new(apply, HitAction::ThemeApply));
    hits.push(Hit::new(cancel, HitAction::ThemeCancel));
}
