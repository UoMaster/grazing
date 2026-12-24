use super::inspect::record_open;
use super::{UntrackedEntry, UntrackedPatch};
use crate::git::decode_output;
use anyhow::{Context, Result};
use std::fs;
use std::io::{self, BufRead, BufReader, Cursor};
use std::path::Path;

pub(super) fn render_patch(
    dir: &Path,
    entry: &UntrackedEntry,
    limit: usize,
) -> Result<Option<UntrackedPatch>> {
    if entry.directory {
        return Ok(None);
    }
    let full = dir.join(&entry.path);
    let (mut text, escaped, truncated) = if entry.binary {
        (render_header(entry), false, false)
    } else {
        let mut text = render_header(entry);
        let header_len = text.len();
        let mut escaped = false;
        let mut truncated = false;
        if entry.additions > 0 && entry.mode != 0o120000 {
            record_open();
            let file = match fs::File::open(&full) {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(error) => {
                    return Err(error).with_context(|| format!("cannot read {}", full.display()));
                }
            };
            let mut reader = BufReader::new(file);
            append_lines(&mut text, &mut reader, limit, &mut escaped, &mut truncated)?;
        } else if entry.additions > 0 {
            let target = match fs::read_link(&full) {
                Ok(target) => target,
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(error) => {
                    return Err(error).with_context(|| format!("cannot read {}", full.display()));
                }
            };
            let bytes = target.to_string_lossy().into_owned().into_bytes();
            let mut reader = Cursor::new(bytes);
            append_lines(&mut text, &mut reader, limit, &mut escaped, &mut truncated)?;
        }
        if text.len() == header_len && entry.additions > 0 && limit < header_len {
            truncated = true;
        }
        (text, escaped, truncated)
    };
    text.shrink_to_fit();
    Ok(Some(UntrackedPatch {
        text,
        escaped,
        truncated,
    }))
}

fn append_lines<R: BufRead>(
    text: &mut String,
    reader: &mut R,
    limit: usize,
    escaped: &mut bool,
    truncated: &mut bool,
) -> Result<()> {
    let mut line = Vec::new();
    loop {
        let remaining = limit.saturating_sub(text.len());
        if remaining == 0 {
            *truncated = true;
            break;
        }
        let max_raw = remaining.saturating_sub(2);
        line.clear();
        match read_line_bounded(reader, &mut line, max_raw)? {
            LineRead::Eof => break,
            LineRead::Overflow => {
                *truncated = true;
                break;
            }
            LineRead::Line { had_newline } => {
                let (decoded, line_escaped) = decode_output(&line);
                *escaped |= line_escaped;
                let needed = 1 + decoded.len() + 1;
                if text.len() + needed > limit {
                    *truncated = true;
                    break;
                }
                text.push('+');
                text.push_str(&decoded);
                text.push('\n');
                if !had_newline {
                    let marker = "\\ No newline at end of file\n";
                    if text.len() + marker.len() <= limit {
                        text.push_str(marker);
                    } else {
                        *truncated = true;
                    }
                    break;
                }
            }
        }
    }
    Ok(())
}

enum LineRead {
    Eof,
    Overflow,
    Line { had_newline: bool },
}

fn read_line_bounded<R: BufRead>(
    reader: &mut R,
    line: &mut Vec<u8>,
    max_raw: usize,
) -> io::Result<LineRead> {
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            return Ok(if line.is_empty() {
                LineRead::Eof
            } else {
                LineRead::Line { had_newline: false }
            });
        }
        if let Some(position) = available.iter().position(|byte| *byte == b'\n') {
            if line.len().saturating_add(position) > max_raw {
                return Ok(LineRead::Overflow);
            }
            line.extend_from_slice(&available[..position]);
            reader.consume(position + 1);
            return Ok(LineRead::Line { had_newline: true });
        }
        let length = available.len();
        if line.len().saturating_add(length) > max_raw {
            return Ok(LineRead::Overflow);
        }
        line.extend_from_slice(available);
        reader.consume(length);
    }
}

fn render_header(entry: &UntrackedEntry) -> String {
    let left = quote_path("a/", &entry.path);
    let right = quote_path("b/", &entry.path);
    let mut out = format!(
        "diff --git {left} {right}\nnew file mode {:06o}\n",
        entry.mode
    );
    if entry.binary {
        out.push_str(&format!("Binary files /dev/null and {right} differ\n"));
        return out;
    }
    out.push_str("--- /dev/null\n");
    out.push_str(&format!("+++ {right}\n"));
    if entry.additions > 0 {
        out.push_str(&format!("@@ -0,0 +1,{} @@\n", entry.additions));
    }
    out
}

fn quote_path(prefix: &str, path: &str) -> String {
    let needs_quote = path
        .bytes()
        .any(|byte| byte < 0x20 || byte == 0x7f || byte == b'"' || byte == b'\\');
    if !needs_quote {
        return format!("{prefix}{path}");
    }
    let mut out = String::from("\"");
    out.push_str(prefix);
    for ch in path.chars() {
        match ch {
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ch if ch.is_control() => out.push_str(&format!("\\{:03o}", ch as u8)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}
