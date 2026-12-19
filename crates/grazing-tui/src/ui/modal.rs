use crate::theme::Theme;
use crate::ui::design::{self, ModalWidth};
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Normal,
    Danger,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

impl ButtonKind {
    pub fn style(self, theme: &Theme) -> Style {
        match self {
            ButtonKind::Primary => theme.button_primary(),
            ButtonKind::Secondary => theme.button_secondary(),
            ButtonKind::Ghost => theme.button_ghost(),
            ButtonKind::Danger => theme.button_danger(),
        }
    }
}

pub struct Modal {
    pub rect: Rect,
    pub body: Rect,
    pub footer: Rect,
}

impl Modal {
    pub fn render(
        buf: &mut Buffer,
        area: Rect,
        width: ModalWidth,
        height: u16,
        title: &str,
        tone: Tone,
        theme: &Theme,
    ) -> Option<Modal> {
        let rect = widgets::centered(area, width.width(area), height)?;
        let color = match tone {
            Tone::Normal => theme.accent_color(),
            Tone::Danger => theme.danger(),
        };
        let border = Style::new().fg(color).bg(theme.panel());
        let inner = widgets::panel(buf, rect, border, Style::new().bg(theme.panel()))?;
        if !title.is_empty() {
            widgets::panel_title(
                buf,
                rect,
                title,
                Style::new()
                    .fg(color)
                    .bg(theme.panel())
                    .add_modifier(Modifier::BOLD),
                Style::new().bg(theme.panel()),
            );
        }
        let compact = rect.height < design::modal_height(1);
        let pad_y = if compact { 0 } else { design::MODAL_PAD_Y };
        let gap = if compact { 0 } else { design::MODAL_FOOTER_GAP };
        let content_x = inner.x.saturating_add(design::MODAL_PAD_X);
        let content_width = inner.width.saturating_sub(design::MODAL_PAD_X * 2);
        let footer_y = rect.bottom().saturating_sub(2 + pad_y).max(inner.y);
        let body_top = inner.y.saturating_add(pad_y);
        let body_bottom = footer_y.saturating_sub(gap).max(body_top);
        let footer = Rect::new(content_x, footer_y, content_width, 1);
        let body = Rect::new(content_x, body_top, content_width, body_bottom - body_top);
        Some(Modal { rect, body, footer })
    }
}

pub fn button_row(
    buf: &mut Buffer,
    x: u16,
    y: u16,
    right: u16,
    items: &[(&str, ButtonKind)],
    theme: &Theme,
) -> Vec<Rect> {
    let mut rects = Vec::new();
    let mut cursor = x;
    for (label, kind) in items {
        if cursor >= right {
            break;
        }
        let rect = widgets::draw_button(buf, cursor, y, right, label, kind.style(theme));
        if rect.width == 0 {
            break;
        }
        rects.push(rect);
        cursor = rect.right().saturating_add(design::BUTTON_GAP);
    }
    rects
}

pub fn hints(buf: &mut Buffer, footer: Rect, items: &[(&str, &str)], theme: &Theme) -> u16 {
    let mut cursor = footer.x;
    let limit = footer.right();
    for (index, (key, label)) in items.iter().enumerate() {
        if index > 0 {
            cursor = cursor.saturating_add(design::INLINE_GAP);
        }
        if cursor >= limit {
            break;
        }
        let key_width = console::measure_text_width(key) as u16;
        widgets::put(
            buf,
            cursor,
            footer.y,
            limit.saturating_sub(cursor),
            key,
            Style::new()
                .fg(theme.accent_color())
                .bg(theme.panel())
                .add_modifier(Modifier::BOLD),
        );
        cursor = cursor.saturating_add(key_width + 1);
        if cursor >= limit {
            break;
        }
        widgets::put(
            buf,
            cursor,
            footer.y,
            limit.saturating_sub(cursor),
            label,
            Style::new().fg(theme.text_muted()).bg(theme.panel()),
        );
        cursor = cursor.saturating_add(console::measure_text_width(label) as u16);
    }
    cursor
}

pub fn hint_right(buf: &mut Buffer, footer: Rect, key: &str, label: &str, theme: &Theme) {
    let key_width = console::measure_text_width(key) as u16;
    let label_width = console::measure_text_width(label) as u16;
    let width = key_width + 1 + label_width;
    if width > footer.width {
        return;
    }
    let x = footer.right().saturating_sub(width);
    widgets::put(
        buf,
        x,
        footer.y,
        key_width,
        key,
        Style::new()
            .fg(theme.accent_color())
            .bg(theme.panel())
            .add_modifier(Modifier::BOLD),
    );
    widgets::put(
        buf,
        x + key_width + 1,
        footer.y,
        label_width,
        label,
        Style::new().fg(theme.text_muted()).bg(theme.panel()),
    );
}

pub fn section_title(buf: &mut Buffer, x: u16, y: u16, max: u16, text: &str, theme: &Theme) {
    widgets::put(
        buf,
        x,
        y,
        max,
        text,
        Style::new()
            .fg(theme.text_muted())
            .bg(theme.panel())
            .add_modifier(Modifier::BOLD),
    );
}
