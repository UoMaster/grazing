use crate::picker;
use anyhow::Result;
use console::{Key, Term, measure_text_width, truncate_str};
use dialoguer::theme::ColorfulTheme;

pub enum TextEvent {
    Submit(String),
    Toggle,
    Cancel,
}

pub fn text_input(
    term: &Term,
    theme: &ColorfulTheme,
    prompt: &str,
    initial: &str,
    hint: &str,
) -> Result<TextEvent> {
    let mut value = initial.to_string();
    let mut cursor = value.chars().count();
    let mut current = None;
    loop {
        if let Some(column) = current {
            clear(term, column)?;
        }
        let column = render(term, theme, prompt, &value, cursor, hint)?;
        current = Some(column);
        term.flush()?;
        match term.read_key()? {
            Key::Enter => {
                clear(term, column)?;
                term.show_cursor()?;
                return Ok(TextEvent::Submit(value.trim().to_string()));
            }
            Key::Tab => {
                clear(term, column)?;
                term.show_cursor()?;
                return Ok(TextEvent::Toggle);
            }
            Key::Escape | Key::CtrlC => {
                clear(term, column)?;
                term.show_cursor()?;
                return Ok(TextEvent::Cancel);
            }
            Key::ArrowLeft if cursor > 0 => cursor -= 1,
            Key::ArrowRight if cursor < value.chars().count() => cursor += 1,
            Key::Home => cursor = 0,
            Key::End => cursor = value.chars().count(),
            Key::Backspace if cursor > 0 => {
                value.remove(picker::byte_index(&value, cursor - 1));
                cursor -= 1;
            }
            Key::Del if cursor < value.chars().count() => {
                value.remove(picker::byte_index(&value, cursor));
            }
            Key::Char('\u{15}') => {
                value.clear();
                cursor = 0;
            }
            Key::Char('\u{1}') => cursor = 0,
            Key::Char('\u{5}') => cursor = value.chars().count(),
            Key::Char(ch) if !ch.is_control() => {
                value.insert(picker::byte_index(&value, cursor), ch);
                cursor += 1;
            }
            _ => {}
        }
    }
}

fn render(
    term: &Term,
    theme: &ColorfulTheme,
    prompt: &str,
    value: &str,
    cursor: usize,
    hint: &str,
) -> Result<usize> {
    let width = term.size().1 as usize;
    let prefix = format!("? {prompt} › ");
    let budget = width.saturating_sub(measure_text_width(&prefix) + 1).max(1);
    let (shown, cursor) = picker::text_window(value, cursor, budget);
    let head: String = shown.chars().take(cursor).collect();
    term.write_line(&format!(
        "{} {} {} {}",
        theme.prompt_prefix,
        theme.prompt_style.apply_to(prompt),
        theme.prompt_suffix,
        shown
    ))?;
    let hint = truncate_str(hint, width.saturating_sub(3).max(1), "…");
    term.write_line(&format!("  {}", theme.hint_style.apply_to(hint)))?;
    let column = measure_text_width(&prefix) + measure_text_width(&head);
    term.move_cursor_up(2)?;
    term.move_cursor_right(column)?;
    term.show_cursor()?;
    Ok(column)
}

fn clear(term: &Term, column: usize) -> Result<()> {
    term.hide_cursor()?;
    if column > 0 {
        term.move_cursor_left(column)?;
    }
    term.clear_line()?;
    term.move_cursor_down(1)?;
    term.clear_line()?;
    term.move_cursor_up(1)?;
    term.flush()?;
    Ok(())
}
