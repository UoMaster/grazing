use anyhow::{Result, bail};
use console::{Key, Term, measure_text_width, truncate_str};
use dialoguer::theme::ColorfulTheme;
use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;
use std::fmt::Write as _;

const PAGE_SIZE: usize = 5;

struct Candidate {
    index: usize,
    score: i64,
    positions: Vec<usize>,
}

struct View<'a> {
    prompt: &'a str,
    filter: &'a str,
    cursor: usize,
    items: &'a [String],
    current: Option<&'a str>,
    matches: &'a [Candidate],
    selected: usize,
    offset: usize,
    page: usize,
}

pub fn select(
    prompt: &str,
    items: &[String],
    current: Option<&str>,
    default: usize,
    theme: &ColorfulTheme,
) -> Result<Option<usize>> {
    if items.is_empty() {
        return Ok(None);
    }
    let term = Term::stderr();
    if !term.is_term() {
        bail!("cannot run an interactive branch selector without a terminal; pass --base");
    }
    term.hide_cursor()?;
    let result = interact(&term, prompt, items, current, default, theme);
    let _ = term.show_cursor();
    result
}

fn interact(
    term: &Term,
    prompt: &str,
    items: &[String],
    current: Option<&str>,
    default: usize,
    theme: &ColorfulTheme,
) -> Result<Option<usize>> {
    let matcher = SkimMatcherV2::default();
    let mut filter = String::new();
    let mut cursor = 0usize;
    let mut selected = default.min(items.len() - 1);
    let mut offset = 0usize;
    let mut previous = 0usize;

    loop {
        let matches = candidates(items, &filter, &matcher);
        let page = page_size(term);
        if matches.is_empty() {
            selected = 0;
            offset = 0;
        } else {
            selected = selected.min(matches.len() - 1);
            offset = visible_offset(selected, offset, matches.len(), page);
        }

        if previous > 0 {
            term.clear_last_lines(previous)?;
        }
        previous = render(
            term,
            theme,
            &View {
                prompt,
                filter: &filter,
                cursor,
                items,
                current,
                matches: &matches,
                selected,
                offset,
                page,
            },
        )?;
        term.flush()?;

        match term.read_key()? {
            Key::Enter if !matches.is_empty() => {
                term.clear_last_lines(previous)?;
                write_selection(term, theme, prompt, &items[matches[selected].index])?;
                return Ok(Some(matches[selected].index));
            }
            Key::Escape | Key::CtrlC => {
                term.clear_last_lines(previous)?;
                return Ok(None);
            }
            Key::ArrowUp | Key::BackTab if !matches.is_empty() => {
                selected = if selected == 0 {
                    matches.len() - 1
                } else {
                    selected - 1
                };
            }
            Key::ArrowDown | Key::Tab if !matches.is_empty() => {
                selected = (selected + 1) % matches.len();
            }
            Key::PageUp if !matches.is_empty() => {
                selected = selected.saturating_sub(page);
            }
            Key::PageDown if !matches.is_empty() => {
                selected = (selected + page).min(matches.len() - 1);
            }
            Key::Home if !matches.is_empty() => {
                selected = 0;
            }
            Key::End if !matches.is_empty() => {
                selected = matches.len() - 1;
            }
            Key::ArrowLeft if cursor > 0 => {
                cursor -= 1;
            }
            Key::ArrowRight if cursor < filter.chars().count() => {
                cursor += 1;
            }
            Key::Backspace if cursor > 0 => {
                filter.remove(byte_index(&filter, cursor - 1));
                cursor -= 1;
                selected = 0;
                offset = 0;
            }
            Key::Del if cursor < filter.chars().count() => {
                filter.remove(byte_index(&filter, cursor));
                selected = 0;
                offset = 0;
            }
            Key::Char(ch) if !ch.is_ascii_control() => {
                filter.insert(byte_index(&filter, cursor), ch);
                cursor += 1;
                selected = 0;
                offset = 0;
            }
            _ => {}
        }
    }
}

fn render(term: &Term, theme: &ColorfulTheme, view: &View<'_>) -> Result<usize> {
    let width = term.size().1 as usize;
    render_prompt(term, theme, view.prompt, view.filter, view.cursor)?;

    for row in 0..view.page {
        match view.matches.get(view.offset + row) {
            Some(candidate) => {
                let item = &view.items[candidate.index];
                render_item(
                    term,
                    theme,
                    item,
                    candidate,
                    view.offset + row == view.selected,
                    view.current == Some(item.as_str()),
                    width,
                )?;
            }
            None => term.write_line("")?,
        }
    }

    let text = footer_text(view.matches.len(), view.offset, view.page);
    let text = truncate_str(&text, width.saturating_sub(2), "…");
    term.write_line(&format!("  {}", theme.hint_style.apply_to(text)))?;

    Ok(view.page + 2)
}

fn render_prompt(
    term: &Term,
    theme: &ColorfulTheme,
    prompt: &str,
    filter: &str,
    cursor: usize,
) -> Result<()> {
    let width = term.size().1 as usize;
    let prefix_plain = format!("? {prompt} › ");
    let budget = width
        .saturating_sub(measure_text_width(&prefix_plain) + 1)
        .max(1);
    let (shown, cursor) = filter_window(filter, cursor, budget);
    let mut chars = shown.chars();
    let mut head = String::new();
    for _ in 0..cursor {
        if let Some(ch) = chars.next() {
            head.push(ch);
        }
    }
    let cursor_char = chars.next().unwrap_or(' ');
    let tail: String = chars.collect();

    term.write_line(&format!(
        "{} {} {} {}{}{}",
        theme.prompt_prefix,
        theme.prompt_style.apply_to(prompt),
        theme.prompt_suffix,
        head,
        theme.fuzzy_cursor_style.apply_to(cursor_char),
        tail
    ))?;
    Ok(())
}

fn render_item(
    term: &Term,
    theme: &ColorfulTheme,
    item: &str,
    candidate: &Candidate,
    active: bool,
    current: bool,
    width: usize,
) -> Result<()> {
    let marker_width = if current { 2 } else { 0 };
    let budget = width.saturating_sub(2 + marker_width).max(1);
    let label = truncate_str(item, budget, "…");
    let style = if active {
        &theme.active_item_style
    } else {
        &theme.inactive_item_style
    };
    let prefix = if active {
        &theme.active_item_prefix
    } else {
        &theme.inactive_item_prefix
    };
    let mut text = String::new();
    for (index, ch) in label.chars().enumerate() {
        if candidate.positions.contains(&index) {
            write!(
                text,
                "{}",
                style.apply_to(theme.fuzzy_match_highlight_style.apply_to(ch))
            )?;
        } else {
            write!(text, "{}", style.apply_to(ch))?;
        }
    }
    let marker = if current {
        format!(" {}", theme.hint_style.apply_to("*"))
    } else {
        String::new()
    };
    term.write_line(&format!("{prefix} {text}{marker}"))?;
    Ok(())
}

fn write_selection(term: &Term, theme: &ColorfulTheme, prompt: &str, value: &str) -> Result<()> {
    term.write_line(&format!(
        "{} {} {} {}",
        theme.success_prefix,
        theme.prompt_style.apply_to(prompt),
        theme.success_suffix,
        theme.values_style.apply_to(value)
    ))?;
    Ok(())
}

fn candidates(items: &[String], filter: &str, matcher: &SkimMatcherV2) -> Vec<Candidate> {
    if filter.is_empty() {
        return items
            .iter()
            .enumerate()
            .map(|(index, _)| Candidate {
                index,
                score: 0,
                positions: Vec::new(),
            })
            .collect();
    }

    let mut matches: Vec<Candidate> = items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            matcher
                .fuzzy_indices(item, filter)
                .map(|(score, positions)| Candidate {
                    index,
                    score,
                    positions,
                })
        })
        .collect();
    matches.sort_by_key(|right| std::cmp::Reverse(right.score));
    matches
}

fn visible_offset(selected: usize, offset: usize, total: usize, page: usize) -> usize {
    if total <= page {
        return 0;
    }
    let offset = offset.min(total - page);
    if selected < offset {
        selected
    } else if selected >= offset + page {
        selected + 1 - page
    } else {
        offset
    }
}

fn page_size(term: &Term) -> usize {
    let rows = term.size().0 as usize;
    PAGE_SIZE.min(rows.saturating_sub(2).max(1))
}

fn footer_text(total: usize, offset: usize, page: usize) -> String {
    if total == 0 {
        return "no matches · backspace to edit · esc to cancel".to_string();
    }

    let visible = page.min(total - offset);
    let above = offset;
    let below = total.saturating_sub(offset + visible);
    let mut parts = Vec::new();
    if above > 0 {
        parts.push(format!("↑ {above} above"));
    }
    if below > 0 {
        parts.push(format!("↓ {below} below"));
    }
    if parts.is_empty() {
        parts.push(format!(
            "{total} branch{}",
            if total == 1 { "" } else { "es" }
        ));
    } else {
        parts.push("↑↓ scroll".to_string());
    }
    parts.push("type to filter".to_string());
    parts.join(" · ")
}

fn filter_window(filter: &str, cursor: usize, width: usize) -> (String, usize) {
    let chars: Vec<char> = filter.chars().collect();
    if measure_text_width(filter) <= width {
        return (filter.to_string(), cursor);
    }

    let width = width.max(1);
    let cursor = cursor.min(chars.len());
    let halfway = width / 2;
    let mut start = cursor;
    let mut used = 0;

    while start > 0 {
        let char_width = measure_text_width(&chars[start - 1].to_string());
        if used + char_width > halfway {
            break;
        }
        used += char_width;
        start -= 1;
    }

    let mut end = cursor;
    while end < chars.len() {
        let char_width = measure_text_width(&chars[end].to_string());
        if used + char_width > width {
            break;
        }
        used += char_width;
        end += 1;
    }

    while start > 0 {
        let char_width = measure_text_width(&chars[start - 1].to_string());
        if used + char_width > width {
            break;
        }
        used += char_width;
        start -= 1;
    }

    if start == end {
        if start < chars.len() {
            end += 1;
        } else {
            start = start.saturating_sub(1);
        }
    }

    (
        chars[start..end].iter().collect(),
        cursor.saturating_sub(start),
    )
}

fn byte_index(value: &str, position: usize) -> usize {
    value
        .char_indices()
        .nth(position)
        .map(|(index, _)| index)
        .unwrap_or(value.len())
}

#[cfg(test)]
mod tests {
    use super::{candidates, filter_window, footer_text, visible_offset};
    use fuzzy_matcher::skim::SkimMatcherV2;

    #[test]
    fn visible_offset_follows_the_selection() {
        assert_eq!(visible_offset(0, 0, 100, 5), 0);
        assert_eq!(visible_offset(5, 0, 100, 5), 1);
        assert_eq!(visible_offset(4, 0, 100, 5), 0);
        assert_eq!(visible_offset(2, 10, 100, 5), 2);
        assert_eq!(visible_offset(99, 0, 100, 5), 95);
        assert_eq!(visible_offset(3, 8, 4, 5), 0);
    }

    #[test]
    fn footer_reports_the_items_outside_the_window() {
        assert_eq!(
            footer_text(120, 0, 5),
            "↓ 115 below · ↑↓ scroll · type to filter"
        );
        assert_eq!(
            footer_text(120, 115, 5),
            "↑ 115 above · ↑↓ scroll · type to filter"
        );
        assert_eq!(
            footer_text(120, 50, 5),
            "↑ 50 above · ↓ 65 below · ↑↓ scroll · type to filter"
        );
        assert_eq!(footer_text(3, 0, 5), "3 branches · type to filter");
        assert!(footer_text(0, 0, 5).contains("no matches"));
    }

    #[test]
    fn filter_window_keeps_the_cursor_visible() {
        assert_eq!(filter_window("feature", 7, 20), ("feature".to_string(), 7));
        assert_eq!(filter_window("abcdefghij", 10, 4), ("ghij".to_string(), 4));
        assert_eq!(filter_window("abcdefghij", 5, 4), ("defg".to_string(), 2));
        assert_eq!(filter_window("分支分支分支", 6, 5), ("分支".to_string(), 2));
    }

    #[test]
    fn fuzzy_candidates_keep_their_source_indices() {
        let items = vec![
            "main".to_string(),
            "feature/main".to_string(),
            "release".to_string(),
        ];
        let matcher = SkimMatcherV2::default();
        let matches = candidates(&items, "main", &matcher);
        assert_eq!(matches.len(), 2);
        assert!(matches.iter().any(|candidate| candidate.index == 0));
        assert!(matches.iter().any(|candidate| candidate.index == 1));

        let ordered = candidates(&items, "", &matcher);
        assert_eq!(
            ordered
                .iter()
                .map(|candidate| candidate.index)
                .collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
    }
}
