use super::*;
use crate::overlay::SettingsOverlay;

pub(super) fn render(app: &App, overlay: &SettingsOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let area = buf.area;
    let height = (12u16).min(area.height.saturating_sub(2));
    let Some(rect) = rect_for(area, 64, height) else {
        return;
    };
    let theme = app.theme;
    let border = Style::new().fg(theme.accent).bg(theme.panel_bg);
    let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel_bg)) else {
        return;
    };
    hits.push(Hit::new(inner, HitAction::Scroll(ScrollArea::Settings)));
    widgets::panel_title(
        buf,
        rect,
        app.t("settings"),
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
        inner.width.saturating_sub(1),
        app.t("general"),
        Style::new()
            .fg(theme.overlay1)
            .bg(theme.panel_bg)
            .add_modifier(Modifier::BOLD),
    );
    let row_y = inner.y + 2;
    let row = Rect::new(inner.x, row_y, inner.width, 1);
    let selected = overlay.selected == 0;
    let bg = if selected {
        theme.active_row_bg
    } else {
        theme.panel_bg
    };
    widgets::fill(buf, row, Style::new().bg(bg));
    widgets::put(
        buf,
        row.x + 1,
        row_y,
        row.width.saturating_sub(1),
        if selected { "▸" } else { " " },
        Style::new().fg(theme.accent).bg(bg),
    );
    widgets::put(
        buf,
        row.x + 3,
        row_y,
        row.width.saturating_sub(20),
        app.t("language"),
        Style::new()
            .fg(theme.text)
            .bg(bg)
            .add_modifier(if selected {
                Modifier::BOLD
            } else {
                Modifier::empty()
            }),
    );
    let value = app.lang.label();
    widgets::put_right(
        buf,
        Rect::new(row.x, row_y, row.width.saturating_sub(2), 1),
        row_y,
        value,
        Style::new().fg(theme.accent).bg(bg),
    );
    hits.push(Hit::new(row, HitAction::SettingsRow(0)));
    widgets::put(
        buf,
        inner.x + 1,
        row_y + 2,
        inner.width.saturating_sub(1),
        app.t("changes apply immediately and are saved globally"),
        Style::new().fg(theme.overlay1).bg(theme.panel_bg),
    );
    if app.settings_saving {
        widgets::put(
            buf,
            inner.x + 1,
            row_y + 3,
            inner.width.saturating_sub(1),
            &format!("{} {}", app.spinner(), app.t("saving…")),
            Style::new().fg(theme.yellow).bg(theme.panel_bg),
        );
    } else if let Some(error) = overlay.error.as_deref().or(app.core_error.as_deref()) {
        widgets::put(
            buf,
            inner.x + 1,
            row_y + 3,
            inner.width.saturating_sub(1),
            &format!("! {error}"),
            Style::new().fg(theme.red).bg(theme.panel_bg),
        );
    }
    let footer = inner.bottom().saturating_sub(1);
    widgets::put(
        buf,
        inner.x + 1,
        footer,
        inner.width.saturating_sub(2),
        app.t("j/k move · enter or space change · esc close"),
        Style::new().fg(theme.overlay0).bg(theme.panel_bg),
    );
    hits.push(Hit::new(
        Rect::new(inner.x, footer, inner.width, 1),
        HitAction::OverlayClose,
    ));
}
