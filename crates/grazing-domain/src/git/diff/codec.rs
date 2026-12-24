pub const PATCH_LIMIT_BYTES: usize = 2 * 1024 * 1024;

pub struct LimitedText {
    pub text: String,
    pub truncated: bool,
    pub escaped: bool,
    pub bytes: usize,
    pub limit: usize,
}

pub fn decode_output(bytes: &[u8]) -> (String, bool) {
    match std::str::from_utf8(bytes) {
        Ok(text) => (text.to_string(), false),
        Err(_) => (escape_utf8(bytes), true),
    }
}

pub fn escape_utf8(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut rest = bytes;
    loop {
        match std::str::from_utf8(rest) {
            Ok(valid) => {
                out.push_str(valid);
                break;
            }
            Err(error) => {
                let valid_len = error.valid_up_to();
                if valid_len > 0 {
                    out.push_str(std::str::from_utf8(&rest[..valid_len]).unwrap_or(""));
                }
                let bad_len = error.error_len().unwrap_or(rest.len() - valid_len);
                for byte in &rest[valid_len..valid_len + bad_len] {
                    out.push_str(&format!("\\x{byte:02x}"));
                }
                rest = &rest[valid_len + bad_len..];
                if rest.is_empty() {
                    break;
                }
            }
        }
    }
    out
}

pub fn truncate_at_line(text: &str, limit: usize) -> (String, bool) {
    if text.len() <= limit {
        return (text.to_string(), false);
    }
    let mut cut = limit.min(text.len());
    while cut > 0 && !text.is_char_boundary(cut) {
        cut -= 1;
    }
    if let Some(position) = text[..cut].rfind('\n') {
        cut = position + 1;
    }
    (text[..cut].to_string(), true)
}

pub fn limit_text(text: String, escaped: bool, limit: usize) -> LimitedText {
    let (text, truncated) = if text.len() > limit {
        let (cut, _) = truncate_at_line(&text, limit);
        (cut, true)
    } else {
        (text, false)
    };
    let bytes = text.len();
    LimitedText {
        text,
        truncated,
        escaped,
        bytes,
        limit,
    }
}
