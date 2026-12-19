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
    pub inner: Rect,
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
        let content_x = inner.x.saturating_add(design::MODAL_PAD_X);
        let content_width = inner.width.saturating_sub(design::MODAL_PAD_X * 2);
        let footer_y = inner.bottom().saturating_sub(1).max(inner.y);
        let footer = Rect::new(content_x, footer_y, content_width, 1);
        let body = Rect::new(
            content_x,
            inner.y,
            content_width,
            footer_y.saturating_sub(inner.y),
        );
        Some(Modal {
            rect,
            inner,
            body,
            footer,
        })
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

pub fn footer_hint(buf: &mut Buffer, footer: Rect, text: &str, theme: &Theme) {
    widgets::put(
        buf,
        footer.x,
        footer.y,
        footer.width,
        text,
        Style::new().fg(theme.text_faint()).bg(theme.panel()),
    );
}

pub fn footer_note(buf: &mut Buffer, footer: Rect, text: &str, error: bool, theme: &Theme) {
    let color = if error {
        theme.danger()
    } else {
        theme.text_faint()
    };
    widgets::put_right(
        buf,
        footer,
        footer.y,
        text,
        Style::new().fg(color).bg(theme.panel()),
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

pub fn rule(buf: &mut Buffer, area: Rect, y: u16, theme: &Theme) {
    widgets::hline(
        buf,
        Rect::new(area.x, y, area.width, 1),
        y,
        Style::new().fg(theme.divider()).bg(theme.panel()),
    );
}
