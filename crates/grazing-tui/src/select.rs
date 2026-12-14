use crate::hit::HitAction;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub struct Press {
    pub action: Option<HitAction>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Selection {
    anchor: (u16, u16),
    head: (u16, u16),
    dragged: bool,
}

impl Selection {
    pub fn new(x: u16, y: u16) -> Self {
        Selection {
            anchor: (x, y),
            head: (x, y),
            dragged: false,
        }
    }

    pub fn move_to(&mut self, x: u16, y: u16) -> bool {
        if self.head == (x, y) {
            return false;
        }
        self.head = (x, y);
        self.dragged = true;
        true
    }

    pub fn dragged(&self) -> bool {
        self.dragged
    }

    pub fn columns(&self, y: u16, area: Rect) -> Option<(u16, u16)> {
        if !self.dragged || y < self.start().1 || y > self.end().1 {
            return None;
        }
        let from = if y == self.start().1 {
            self.start().0
        } else {
            area.x
        }
        .max(area.x);
        let to = if y == self.end().1 {
            self.end().0
        } else {
            area.right().saturating_sub(1)
        }
        .min(area.right().saturating_sub(1));
        if from > to { None } else { Some((from, to)) }
    }

    pub fn text(&self, lines: &[String]) -> String {
        if !self.dragged {
            return String::new();
        }
        let mut out: Vec<String> = Vec::new();
        for y in self.start().1..=self.end().1 {
            let Some(line) = lines.get(y as usize) else {
                break;
            };
            let from = if y == self.start().1 {
                self.start().0 as usize
            } else {
                0
            };
            let to = if y == self.end().1 {
                self.end().0 as usize + 1
            } else {
                usize::MAX
            };
            out.push(slice_columns(line, from, to).trim_end().to_string());
        }
        while out.last().is_some_and(|line| line.is_empty()) {
            out.pop();
        }
        out.join("\n")
    }

    fn start(&self) -> (u16, u16) {
        if (self.anchor.1, self.anchor.0) <= (self.head.1, self.head.0) {
            self.anchor
        } else {
            self.head
        }
    }

    fn end(&self) -> (u16, u16) {
        if (self.anchor.1, self.anchor.0) <= (self.head.1, self.head.0) {
            self.head
        } else {
            self.anchor
        }
    }
}

#[derive(Default)]
pub struct MouseState {
    pub hover: Option<HitAction>,
    pub press: Option<Press>,
    pub selection: Option<Selection>,
    pub text: Vec<String>,
}

impl MouseState {
    pub fn press(&mut self, x: u16, y: u16, action: Option<HitAction>) {
        self.press = Some(Press { action });
        self.selection = Some(Selection::new(x, y));
        self.text.clear();
    }

    pub fn drag(&mut self, x: u16, y: u16) -> bool {
        self.selection
            .as_mut()
            .is_some_and(|selection| selection.move_to(x, y))
    }

    pub fn finish(&mut self) -> (Option<Press>, Option<Selection>, Vec<String>) {
        (
            self.press.take(),
            self.selection.take(),
            std::mem::take(&mut self.text),
        )
    }

    pub fn dragging(&self) -> bool {
        self.selection.is_some_and(|selection| selection.dragged())
    }

    pub fn reset(&mut self) {
        self.hover = None;
        self.press = None;
        self.selection = None;
        self.text.clear();
    }
}

pub fn capture(buf: &Buffer) -> Vec<String> {
    let area = buf.area;
    let mut lines = Vec::with_capacity(area.height as usize);
    for y in area.y..area.bottom() {
        let mut line = String::with_capacity(area.width as usize);
        let mut x = area.x;
        while x < area.right() {
            let symbol = buf[(x, y)].symbol();
            line.push_str(symbol);
            let width = symbol.width().max(1) as u16;
            x = x.saturating_add(width);
        }
        lines.push(line);
    }
    lines
}

fn slice_columns(line: &str, from: usize, to: usize) -> String {
    let mut out = String::new();
    let mut column = 0usize;
    for ch in line.chars() {
        let width = ch.width().unwrap_or(0);
        let start = column;
        column += width;
        if column <= from || start >= to {
            continue;
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Selection, capture, slice_columns};
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;

    #[test]
    fn slices_by_display_columns() {
        assert_eq!(slice_columns("abcdef", 1, 4), "bcd");
        assert_eq!(slice_columns("a技b", 1, 4), "技b");
        assert_eq!(slice_columns("a技b", 1, 3), "技");
        assert_eq!(slice_columns("a技b", 0, 1), "a");
    }

    #[test]
    fn copies_the_selected_rows() {
        let mut selection = Selection::new(2, 1);
        selection.move_to(4, 2);
        let lines = vec![
            "first row".to_string(),
            "second row".to_string(),
            "third row".to_string(),
        ];
        assert_eq!(selection.text(&lines), "cond row\nthird");
    }

    #[test]
    fn copies_backwards_selections() {
        let mut selection = Selection::new(4, 2);
        selection.move_to(2, 1);
        let lines = vec![
            "first row".to_string(),
            "second row".to_string(),
            "third row".to_string(),
        ];
        assert_eq!(selection.text(&lines), "cond row\nthird");
    }

    #[test]
    fn copies_down_left_selections() {
        let mut selection = Selection::new(4, 1);
        selection.move_to(2, 2);
        let lines = vec![
            "first row".to_string(),
            "second row".to_string(),
            "third row".to_string(),
        ];
        assert_eq!(selection.text(&lines), "nd row\nthi");
    }

    #[test]
    fn capture_skips_wide_character_placeholders() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 8, 1));
        buffer.set_stringn(0, 0, "技ab", 8, ratatui::style::Style::default());
        let lines = capture(&buffer);
        assert_eq!(lines[0].trim_end(), "技ab");
    }
}
