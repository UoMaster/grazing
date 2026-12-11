use console::measure_text_width;

pub fn text_window(filter: &str, cursor: usize, width: usize) -> (String, usize) {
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
        return (String::new(), 0);
    }

    let shown = chars[start..end].iter().collect::<String>();
    (shown, cursor - start)
}

pub fn byte_index(value: &str, position: usize) -> usize {
    value
        .char_indices()
        .nth(position)
        .map(|(index, _)| index)
        .unwrap_or(value.len())
}
