use crate::app::App;
use crate::hit::{Hit, HitAction};
use crate::overlay::RuntimeParamsOverlay;
use crate::ui::design::{self, ModalWidth};
use crate::ui::modal::{self, ButtonKind, Modal, Tone};
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

pub fn render_params(
    app: &App,
    state: &RuntimeParamsOverlay,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
) {
    let theme = app.theme;
    let area = buf.area;
    let height = design::runtime_params_height(area, state.fields.len());
    let title = app.tr(
        "Switch runtime here · {reference}",
        &[("reference", &state.reference)],
    );
    let Some(modal) = Modal::render(
        buf,
        area,
        ModalWidth::Narrow,
        height,
        &title,
        Tone::Normal,
        &theme,
    ) else {
        return;
    };
    let body = modal.body;
    for (index, field) in state.fields.iter().enumerate() {
        let row = body.y.saturating_add((index * 3) as u16);
        if row >= body.bottom() {
            break;
        }
        widgets::put(
            buf,
            body.x,
            row,
            body.width,
            &field.label,
            Style::new().fg(theme.text_muted()).bg(theme.panel()),
        );
        if row + 1 < body.bottom() {
            let rect = Rect::new(body.x, row + 1, body.width, 1);
            widgets::field(
                buf,
                rect,
                &field.input,
                index == state.selected && !state.submitting,
                &theme,
            );
            hits.push(Hit::new(rect, HitAction::RuntimeField(index)));
        }
    }
    let message_row = body.y.saturating_add((state.fields.len() * 3) as u16);
    if message_row < body.bottom() {
        if let Some(error) = &state.error {
            let text = format!("! {error}");
            widgets::put(
                buf,
                body.x,
                message_row,
                body.width,
                &text,
                Style::new().fg(theme.danger()).bg(theme.panel()),
            );
        } else if state.submitting {
            let text = format!("{} {}", app.spinner(), app.t("Switching…"));
            widgets::put(
                buf,
                body.x,
                message_row,
                body.width,
                &text,
                Style::new().fg(theme.accent_color()).bg(theme.panel()),
            );
        } else {
            widgets::put(
                buf,
                body.x,
                message_row,
                body.width,
                app.t("Values are passed as GRAZING_PARAM_* variables"),
                Style::new().fg(theme.text_faint()).bg(theme.panel()),
            );
        }
    }
    let primary_label = format!("↵ {}", app.t("Switch"));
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
        &theme,
    );
    if let Some(rect) = rects.first() {
        hits.push(Hit::new(*rect, HitAction::RuntimeSubmit));
    }
    if let Some(rect) = rects.get(1) {
        hits.push(Hit::new(*rect, HitAction::OverlayClose));
    }
}
