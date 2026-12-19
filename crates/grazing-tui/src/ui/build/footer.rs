use super::*;

pub(super) fn render_buttons(
    app: &App,
    state: &BuildState,
    modal: &Modal,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    let footer = modal.footer;
    let back_action = if state.step == BuildStep::Projects {
        app.t("Close")
    } else {
        app.t("Back")
    };
    let back_label = format!("esc {back_action}");
    let back_width = widgets::button_width(&back_label);
    let next_label = match state.step {
        BuildStep::Projects if state.dir_focus => {
            format!("↵ {}", app.t("Scan"))
        }
        BuildStep::Bases => format!("c {}", app.t("Preview")),
        BuildStep::Preview => format!("↵ {}", app.t("Confirm")),
        _ => format!("↵ {}", app.t("Next")),
    };
    let next_width = widgets::button_width(&next_label);
    let next_rect = Rect::new(
        footer.right().saturating_sub(next_width),
        footer.y,
        next_width.min(footer.width),
        1,
    );
    let mut x = footer.x;
    if back_width <= next_rect.x.saturating_sub(x) {
        let rect = Rect::new(x, footer.y, back_width, 1);
        widgets::button(buf, rect, &back_label, theme.button_secondary());
        hits.push(Hit::new(rect, HitAction::BuildBack));
        x = rect.right().saturating_add(design::BUTTON_GAP);
    }
    if state.step == BuildStep::Projects {
        let all_label = format!("a {}", app.t("All"));
        let all_width = widgets::button_width(&all_label);
        if x + all_width + design::BUTTON_GAP <= next_rect.x {
            let rect = Rect::new(x, footer.y, all_width, 1);
            widgets::button(buf, rect, &all_label, theme.button_secondary());
            hits.push(Hit::new(rect, HitAction::BuildToggleAll));
        }
    }
    widgets::button(buf, next_rect, &next_label, theme.button_primary());
    let action = if state.step == BuildStep::Bases {
        HitAction::BuildPreview
    } else {
        HitAction::BuildNext
    };
    hits.push(Hit::new(next_rect, action));
}
