use unicode_width::UnicodeWidthChar;

pub type LineNumber = (Option<usize>, Option<usize>);

#[derive(Clone, Copy)]
pub struct PatchRow {
    pub line: usize,
    pub column: usize,
    pub width: usize,
    pub old: Option<usize>,
    pub new: Option<usize>,
}

pub fn patch_lines(text: &str) -> Vec<&str> {
    let mut lines = text.split('\n').collect::<Vec<_>>();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

pub fn patch_width(text: &str) -> usize {
    patch_lines(text)
        .into_iter()
        .map(|line| {
            if line.contains('\t') {
                console::measure_text_width(&line.replace('\t', "    "))
            } else {
                console::measure_text_width(line)
            }
        })
        .max()
        .unwrap_or(0)
}

pub fn build_patch_rows(text: &str, numbers: &[LineNumber], width: usize) -> Vec<PatchRow> {
    let mut rows = Vec::new();
    for (line_index, line) in patch_lines(text).into_iter().enumerate() {
        let (old, new) = numbers.get(line_index).copied().unwrap_or((None, None));
        if width == 0 {
            rows.push(PatchRow {
                line: line_index,
                column: 0,
                width: 0,
                old,
                new,
            });
            continue;
        }
        let mut first = true;
        for (column, segment_width) in wrap_line(line, width) {
            rows.push(PatchRow {
                line: line_index,
                column,
                width: segment_width,
                old: if first { old } else { None },
                new: if first { new } else { None },
            });
            first = false;
        }
    }
    rows
}

fn wrap_line(line: &str, width: usize) -> Vec<(usize, usize)> {
    let mut segments = Vec::new();
    let mut start = 0usize;
    let mut column = 0usize;
    let mut last_break: Option<usize> = None;
    for ch in line.chars() {
        let char_width = if ch == '\t' {
            4
        } else {
            ch.width().unwrap_or(0)
        };
        while column - start + char_width > width {
            if let Some(brk) = last_break.take()
                && brk > start
                && brk <= column
            {
                segments.push((start, brk - start));
                start = brk;
                continue;
            }
            if column > start {
                segments.push((start, column - start));
                start = column;
                last_break = None;
                continue;
            }
            break;
        }
        column += char_width;
        if ch == ' ' || ch == '\t' {
            last_break = Some(column);
        }
    }
    segments.push((start, column - start));
    segments
}

pub(super) fn build_line_numbers(text: &str) -> (Vec<LineNumber>, usize) {
    let mut numbers = Vec::new();
    let mut old_next = 0usize;
    let mut new_next = 0usize;
    let mut active = false;
    let mut combined = false;
    let mut max_number = 0usize;
    for line in patch_lines(text) {
        if line.starts_with("diff --git") || line.starts_with("diff --cc") {
            active = false;
            combined = false;
            numbers.push((None, None));
            continue;
        }
        if line.starts_with("@@@") {
            if let Some((old, new)) = parse_combined_hunk_start(line) {
                old_next = old;
                new_next = new;
                active = true;
                combined = true;
            } else {
                active = false;
            }
            numbers.push((None, None));
            continue;
        }
        if line.starts_with("@@") {
            if let Some((old, new)) = parse_hunk_start(line) {
                old_next = old;
                new_next = new;
                active = true;
                combined = false;
            } else {
                active = false;
            }
            numbers.push((None, None));
            continue;
        }
        if !active || line.starts_with('\\') {
            numbers.push((None, None));
            continue;
        }
        if combined {
            let prefix = line.chars().take(2).collect::<Vec<_>>();
            if prefix.is_empty() {
                numbers.push((None, None));
                continue;
            }
            let has_plus = prefix.contains(&'+');
            let has_minus = prefix.contains(&'-');
            if has_plus && has_minus {
                numbers.push((Some(old_next), Some(new_next)));
                max_number = max_number.max(old_next).max(new_next);
                old_next += 1;
                new_next += 1;
            } else if has_plus {
                numbers.push((None, Some(new_next)));
                max_number = max_number.max(new_next);
                new_next += 1;
            } else if has_minus {
                numbers.push((Some(old_next), None));
                max_number = max_number.max(old_next);
                old_next += 1;
            } else if prefix.iter().all(|ch| *ch == ' ') {
                numbers.push((Some(old_next), Some(new_next)));
                max_number = max_number.max(old_next).max(new_next);
                old_next += 1;
                new_next += 1;
            } else {
                numbers.push((None, None));
            }
            continue;
        }
        if line.starts_with('-') {
            numbers.push((Some(old_next), None));
            max_number = max_number.max(old_next);
            old_next += 1;
        } else if line.starts_with('+') {
            numbers.push((None, Some(new_next)));
            max_number = max_number.max(new_next);
            new_next += 1;
        } else if line.starts_with(' ') {
            numbers.push((Some(old_next), Some(new_next)));
            max_number = max_number.max(old_next).max(new_next);
            old_next += 1;
            new_next += 1;
        } else {
            numbers.push((None, None));
        }
    }
    (numbers, digits(max_number).max(1))
}

fn parse_hunk_start(line: &str) -> Option<(usize, usize)> {
    let rest = line.strip_prefix("@@ ")?;
    let mut parts = rest.split_whitespace();
    let old = parts
        .next()?
        .strip_prefix('-')?
        .split(',')
        .next()?
        .parse()
        .ok()?;
    let new = parts
        .next()?
        .strip_prefix('+')?
        .split(',')
        .next()?
        .parse()
        .ok()?;
    Some((old, new))
}

fn parse_range(token: &str) -> Option<usize> {
    token.split(',').next()?.parse().ok()
}

fn parse_combined_hunk_start(line: &str) -> Option<(usize, usize)> {
    let rest = line.trim_start_matches('@').trim();
    let mut old = None;
    let mut new = None;
    for token in rest.split_whitespace() {
        if token.starts_with("@@") {
            break;
        }
        if old.is_none()
            && let Some(value) = token.strip_prefix('-')
        {
            old = parse_range(value);
        } else if new.is_none()
            && let Some(value) = token.strip_prefix('+')
        {
            new = parse_range(value);
        }
    }
    Some((old?, new?))
}

fn digits(mut value: usize) -> usize {
    let mut count = 1;
    while value >= 10 {
        value /= 10;
        count += 1;
    }
    count
}
