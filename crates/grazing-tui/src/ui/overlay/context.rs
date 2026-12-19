use super::*;
use crate::overlay::ContextOverlay;
use crate::ui::design;

pub(super) fn render(app: &App, context: &ContextOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let content_width = context
        .items
        .iter()
        .map(|item| {
            2 + console::measure_text_width(&item.label) as u16
                + design::INLINE_GAP
                + console::measure_text_width(&item.hint) as u16
        })
        .max()
        .unwrap_or(20);
    let max_width = area
        .width
        .saturating_sub(design::MODAL_MARGIN_X)
        .min(design::CONTEXT_MAX_WIDTH);
    let min_width = design::CONTEXT_MIN_WIDTH.min(max_width.max(1));
    let width = (content_width + 2 + design::MODAL_PAD_X * 2).clamp(min_width, max_width.max(1));
    let height = design::context_height(context.items.len() as u16)
        .min(area.height.saturating_sub(design::MODAL_MARGIN_Y))
        .max(3);
    let (x, y) = match context.anchor {
        Some((anchor_x, anchor_y)) => (
            anchor_x.min(area.right().saturating_sub(width)),
            anchor_y.min(area.bottom().saturating_sub(height)),
        ),
        None => (
            area.x + (area.width.saturating_sub(width)) * 3 / 5,
            area.y + 5.min(area.height.saturating_sub(height)),
        ),
    };
    let rect = Rect::new(x, y, width, height);
    let border = Style::new().fg(theme.accent_color()).bg(theme.panel());
    if let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel())) {
        widgets::panel_title(
            buf,
            rect,
            &context.title,
            Style::new()
                .fg(theme.accent_color())
                .bg(theme.panel())
                .add_modifier(Modifier::BOLD),
            Style::new().bg(theme.panel()),
        );
        let content_x = inner.x + design::MODAL_PAD_X;
        let content_width = inner.width.saturating_sub(design::MODAL_PAD_X * 2);
        let top = inner.y + design::MODAL_PAD_Y;
        hits.push(Hit::new(inner, HitAction::Scroll(ScrollArea::Context)));
        for (index, item) in context.items.iter().enumerate() {
            let y = top + index as u16;
            if y >= inner.bottom().saturating_sub(design::MODAL_PAD_Y) {
                break;
            }
            let selected = index == context.selected;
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
            let rect = Rect::new(content_x, y, content_width, 1);
            widgets::fill(buf, rect, Style::new().fg(fg).bg(bg));
            widgets::put(
                buf,
                content_x,
                y,
                2,
                if selected { "▸" } else { " " },
                Style::new().fg(fg).bg(bg),
            );
            widgets::put(
                buf,
                content_x + 2,
                y,
                content_width.saturating_sub(2),
                &item.label,
                Style::new().fg(fg).bg(bg).add_modifier(if selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
            );
            if !item.hint.is_empty() {
                widgets::put_right(
                    buf,
                    Rect::new(content_x, y, content_width, 1),
                    y,
                    &item.hint,
                    Style::new()
                        .fg(if selected {
                            theme.selection_fg()
                        } else {
                            theme.text_muted()
                        })
                        .bg(bg),
                );
            }
            hits.push(Hit::new(rect, HitAction::ContextItem(index)));
        }
    }
}
