use crate::input::{TextInput, fit};
use crate::select::Selection;
use crate::theme::Theme;
use crate::ui::design;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub fn fill(buf: &mut Buffer, area: Rect, style: Style) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    buf.set_style(area, style);
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            buf[(x, y)].set_symbol(" ");
        }
    }
}

pub fn put(buf: &mut Buffer, x: u16, y: u16, max: u16, text: &str, style: Style) {
    if max == 0 {
        return;
    }
    let text = fit(text, max as usize);
    buf.set_stringn(x, y, &text, max as usize, style);
}

pub fn slice(text: &str, offset: usize, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let mut column = 0usize;
    let mut out = String::new();
    for ch in text.chars() {
        let char_width = ch.width().unwrap_or(0);
        if column + char_width <= offset {
            column += char_width;
            continue;
        }
        if column < offset {
            column += char_width;
            continue;
        }
        if column - offset + char_width > width {
            break;
        }
        out.push(ch);
        column += char_width;
    }
    out
}

pub fn put_right(buf: &mut Buffer, area: Rect, y: u16, text: &str, style: Style) {
    let width = console::measure_text_width(text).min(area.width as usize) as u16;
    put(
        buf,
        area.right().saturating_sub(width),
        y,
        width,
        text,
        style,
    );
}

pub fn hline(buf: &mut Buffer, area: Rect, y: u16, style: Style) {
    for x in area.x..area.right() {
        buf[(x, y)].set_symbol("─").set_style(style);
    }
}

pub fn panel(buf: &mut Buffer, rect: Rect, border: Style, background: Style) -> Option<Rect> {
    if rect.width < 2 || rect.height < 2 {
        return None;
    }
    fill(buf, rect, background);
    for x in rect.x..rect.right() {
        buf[(x, rect.y)].set_symbol("─").set_style(border);
        buf[(x, rect.bottom() - 1)]
            .set_symbol("─")
            .set_style(border);
    }
    for y in rect.y..rect.bottom() {
        buf[(rect.x, y)].set_symbol("│").set_style(border);
        buf[(rect.right() - 1, y)].set_symbol("│").set_style(border);
    }
    buf[(rect.x, rect.y)].set_symbol("┌").set_style(border);
    buf[(rect.right() - 1, rect.y)]
        .set_symbol("┐")
        .set_style(border);
    buf[(rect.x, rect.bottom() - 1)]
        .set_symbol("└")
        .set_style(border);
    buf[(rect.right() - 1, rect.bottom() - 1)]
        .set_symbol("┘")
        .set_style(border);
    Some(Rect::new(
        rect.x + 1,
        rect.y + 1,
        rect.width.saturating_sub(2),
        rect.height.saturating_sub(2),
    ))
}

pub fn panel_title(buf: &mut Buffer, rect: Rect, title: &str, style: Style, bg_style: Style) {
    if rect.width < 6 || rect.height < 2 {
        return;
    }
    let text = format!(" {title} ");
    let width =
        console::measure_text_width(&text).min(rect.width.saturating_sub(4) as usize) as u16;
    let x = rect.x + 2;
    for offset in 0..width {
        buf[(x + offset, rect.y)]
            .set_symbol(" ")
            .set_style(bg_style);
    }
    put(buf, x, rect.y, width, &text, style.patch(bg_style));
}

pub fn centered(area: Rect, width: u16, height: u16) -> Option<Rect> {
    let (width, height) = design::fit_modal_size(area, width, height)?;
    Some(Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    ))
}

pub fn field(buf: &mut Buffer, rect: Rect, input: &TextInput, active: bool, theme: &Theme) {
    let bg = if active {
        theme.control_active()
    } else {
        theme.control()
    };
    let style = Style::new().fg(theme.text_primary()).bg(bg);
    fill(buf, rect, style);
    if rect.width < 3 {
        return;
    }
    let (value, cursor) = input.view(rect.width.saturating_sub(2) as usize);
    put(
        buf,
        rect.x + 1,
        rect.y,
        rect.width.saturating_sub(1),
        &value,
        style,
    );
    if active {
        let x = rect.x + 1 + cursor as u16;
        if x < rect.right() {
            let cell = &mut buf[(x, rect.y)];
            let symbol = cell.symbol().to_string();
            cell.set_symbol(if symbol.trim().is_empty() {
                " "
            } else {
                &symbol
            })
            .set_style(
                Style::new()
                    .fg(theme.accent_foreground())
                    .bg(theme.accent_color()),
            );
        }
    }
}

pub fn button_width(label: &str) -> u16 {
    ((console::measure_text_width(label) as u16) + design::BUTTON_PAD * 2)
        .max(design::BUTTON_MIN_WIDTH)
}

pub fn button(buf: &mut Buffer, rect: Rect, label: &str, style: Style) {
    if rect.width == 0 || rect.height == 0 {
        return;
    }
    fill(buf, rect, style);
    let width = console::measure_text_width(label) as u16;
    let x = rect.x + rect.width.saturating_sub(width) / 2;
    put(
        buf,
        x,
        rect.y,
        rect.width.saturating_sub(x.saturating_sub(rect.x)),
        label,
        style,
    );
}

pub fn draw_button(
    buf: &mut Buffer,
    x: u16,
    y: u16,
    right: u16,
    label: &str,
    style: Style,
) -> Rect {
    let width = button_width(label).min(right.saturating_sub(x));
    let rect = Rect::new(x, y, width, 1);
    button(buf, rect, label, style);
    rect
}

pub fn elide_start(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    if console::measure_text_width(text) <= width {
        return text.to_string();
    }
    if width == 1 {
        return "…".to_string();
    }
    let budget = width - 1;
    let mut chars = Vec::new();
    let mut used = 0usize;
    for ch in text.chars().rev() {
        let char_width = ch.width().unwrap_or(0);
        if used + char_width > budget {
            break;
        }
        chars.push(ch);
        used += char_width;
    }
    let tail = chars.into_iter().rev().collect::<String>();
    format!("…{tail}")
}

pub fn hover(buf: &mut Buffer, rect: Rect, theme: &Theme) {
    let area = buf.area.intersection(rect);
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            let cell = &mut buf[(x, y)];
            if theme.is_monochrome() {
                cell.set_style(cell.style().add_modifier(Modifier::UNDERLINED));
            } else {
                let bg = theme.hover_bg(cell.bg);
                cell.set_style(cell.style().bg(bg));
            }
        }
    }
}

pub fn selection(buf: &mut Buffer, selection: &Selection, color: Color) {
    let area = buf.area;
    for y in area.y..area.bottom() {
        let Some((from, to)) = selection.columns(y, area) else {
            continue;
        };
        let mut x = area.x;
        while x < area.right() {
            let width = buf[(x, y)].symbol().width().max(1) as u16;
            let next = x.saturating_add(width).min(area.right());
            if x <= to && next > from {
                for cell_x in x..next {
                    let cell = &mut buf[(cell_x, y)];
                    if color == Color::Reset {
                        cell.set_style(cell.style().add_modifier(Modifier::REVERSED));
                    } else {
                        cell.set_style(cell.style().bg(color));
                    }
                }
            }
            x = next;
        }
    }
}

pub fn scrollbar(
    buf: &mut Buffer,
    track: Rect,
    offset_from_bottom: usize,
    max_offset: usize,
    theme: &Theme,
) {
    if track.height == 0 || max_offset == 0 {
        return;
    }
    let track_height = track.height as usize;
    let total = max_offset + track_height;
    let viewport = track_height;
    let thumb_len = ((viewport * track_height) / total).max(1).min(track_height);
    let scroll = max_offset.saturating_sub(offset_from_bottom);
    let thumb_top = if total > viewport {
        (scroll * (track_height.saturating_sub(thumb_len))) / total.saturating_sub(viewport)
    } else {
        0
    };
    for row in 0..track.height {
        let in_thumb = (row as usize) >= thumb_top && (row as usize) < thumb_top + thumb_len;
        let bg = buf[(track.x, track.y + row)].bg;
        let style = if in_thumb {
            Style::new().fg(theme.text_muted()).bg(bg)
        } else {
            Style::new().fg(theme.text_faint()).bg(bg)
        };
        buf[(track.x, track.y + row)]
            .set_symbol("▐")
            .set_style(style);
    }
}

pub fn center_lines(buf: &mut Buffer, area: Rect, lines: &[(&str, Style)]) {
    if area.height == 0 || area.width == 0 || lines.is_empty() {
        return;
    }
    let height = lines.len() as u16;
    let top = area.y + area.height.saturating_sub(height) / 2;
    for (row, (text, style)) in lines.iter().enumerate() {
        let y = top + row as u16;
        if y >= area.bottom() {
            break;
        }
        let width = (console::measure_text_width(text) as u16).min(area.width);
        let x = area.x + area.width.saturating_sub(width) / 2;
        put(buf, x, y, width, text, *style);
    }
}

pub fn dim(buf: &mut Buffer, area: Rect) {
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            let cell = &mut buf[(x, y)];
            cell.set_style(cell.style().add_modifier(Modifier::DIM));
        }
    }
}
