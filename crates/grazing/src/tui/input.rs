use crate::picker::{byte_index, text_window};
use crossterm::event::{KeyCode, KeyModifiers};
use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;
use std::sync::LazyLock;

static MATCHER: LazyLock<SkimMatcherV2> = LazyLock::new(|| SkimMatcherV2::default().ignore_case());

#[derive(Clone, Default)]
pub struct TextInput {
    pub value: String,
    pub cursor: usize,
}

impl TextInput {
    pub fn new(value: impl Into<String>) -> Self {
        let value = value.into();
        let cursor = value.chars().count();
        TextInput { value, cursor }
    }

    pub fn clear(&mut self) {
        self.value.clear();
        self.cursor = 0;
    }

    pub fn set(&mut self, value: impl Into<String>) {
        self.value = value.into();
        self.cursor = self.value.chars().count();
    }

    pub fn is_empty(&self) -> bool {
        self.value.trim().is_empty()
    }

    pub fn insert(&mut self, ch: char) {
        if ch.is_control() {
            return;
        }
        let index = byte_index(&self.value, self.cursor);
        self.value.insert(index, ch);
        self.cursor += 1;
    }

    pub fn insert_str(&mut self, text: &str) {
        let text: String = text
            .chars()
            .filter(|ch| !ch.is_control() || *ch == '\n')
            .collect();
        for ch in text.chars() {
            if ch == '\n' {
                self.insert(' ');
            } else {
                self.insert(ch);
            }
        }
    }

    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let index = byte_index(&self.value, self.cursor - 1);
        self.value.remove(index);
        self.cursor -= 1;
    }

    pub fn delete(&mut self) {
        if self.cursor >= self.value.chars().count() {
            return;
        }
        let index = byte_index(&self.value, self.cursor);
        self.value.remove(index);
    }

    pub fn delete_word(&mut self) {
        let chars: Vec<char> = self.value.chars().collect();
        let mut cursor = self.cursor;
        while cursor > 0 && chars[cursor - 1].is_whitespace() {
            cursor -= 1;
        }
        while cursor > 0 && !chars[cursor - 1].is_whitespace() {
            cursor -= 1;
        }
        let start = byte_index(&self.value, cursor);
        let end = byte_index(&self.value, self.cursor);
        self.value.replace_range(start..end, "");
        self.cursor = cursor;
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.value.chars().count());
    }

    pub fn view(&self, width: usize) -> (String, usize) {
        text_window(&self.value, self.cursor, width.max(1))
    }
}

pub fn edit(input: &mut TextInput, code: KeyCode, modifiers: KeyModifiers) -> bool {
    let control = modifiers.contains(KeyModifiers::CONTROL);
    match code {
        KeyCode::Char('a') if control => input.cursor = 0,
        KeyCode::Char('e') if control => input.cursor = input.value.chars().count(),
        KeyCode::Char('u') if control => {
            let end = byte_index(&input.value, input.cursor);
            input.value.replace_range(..end, "");
            input.cursor = 0;
        }
        KeyCode::Char('k') if control => {
            let start = byte_index(&input.value, input.cursor);
            input.value.truncate(start);
        }
        KeyCode::Char('w') if control => input.delete_word(),
        KeyCode::Char('h') if control => input.backspace(),
        KeyCode::Char(ch) if !control => input.insert(ch),
        KeyCode::Backspace => input.backspace(),
        KeyCode::Delete => input.delete(),
        KeyCode::Left => input.left(),
        KeyCode::Right => input.right(),
        KeyCode::Home => input.cursor = 0,
        KeyCode::End => input.cursor = input.value.chars().count(),
        _ => return false,
    }
    true
}

pub fn fuzzy(query: &str, candidate: &str) -> Option<i64> {
    let query = query.trim();
    if query.is_empty() {
        return Some(0);
    }
    MATCHER.fuzzy_match(candidate, query)
}

pub fn fit(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    console::truncate_str(text, width, "…").to_string()
}

#[cfg(test)]
mod tests {
    use super::TextInput;
    use crossterm::event::{KeyCode, KeyModifiers};

    #[test]
    fn edits_at_the_cursor() {
        let mut input = TextInput::new("abc");
        input.left();
        super::edit(&mut input, KeyCode::Char('x'), KeyModifiers::NONE);
        assert_eq!(input.value, "abxc");
        assert_eq!(input.cursor, 3);
        super::edit(&mut input, KeyCode::Backspace, KeyModifiers::NONE);
        assert_eq!(input.value, "abc");
    }

    #[test]
    fn handles_unicode() {
        let mut input = TextInput::new("技能");
        input.left();
        input.insert('新');
        assert_eq!(input.value, "技新能");
        assert_eq!(input.cursor, 2);
    }

    #[test]
    fn deletes_words_and_lines() {
        let mut input = TextInput::new("add passkey login");
        super::edit(&mut input, KeyCode::Char('w'), KeyModifiers::CONTROL);
        assert_eq!(input.value, "add passkey ");
        super::edit(&mut input, KeyCode::Char('u'), KeyModifiers::CONTROL);
        assert_eq!(input.value, "");
        assert_eq!(input.cursor, 0);
    }

    #[test]
    fn clamps_the_view_cursor() {
        let input = TextInput::new("a very long value that does not fit");
        let (shown, cursor) = input.view(10);
        assert!(console::measure_text_width(&shown) <= 10);
        assert!(cursor <= shown.chars().count());
    }
}
