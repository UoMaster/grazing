use anyhow::{Context, Result, bail};
use std::process::Command;

const MAX_LENGTH: usize = 64;

pub fn validate_basic(name: &str) -> Result<()> {
    if name.trim().is_empty() {
        bail!("workspace name cannot be empty");
    }
    if name.trim() != name {
        bail!("workspace name cannot start or end with whitespace");
    }
    if name == "." || name == ".." {
        bail!("workspace name cannot be {name}");
    }
    if name.starts_with('-') {
        bail!("workspace name cannot start with '-'");
    }
    if name.contains('/') || name.contains('\\') {
        bail!("workspace name cannot contain path separators");
    }
    if name.chars().any(char::is_control) {
        bail!("workspace name cannot contain control characters");
    }
    if name.contains("@{") {
        bail!("workspace name cannot contain '@{{'");
    }
    if name.ends_with('.') {
        bail!("workspace name cannot end with '.'");
    }
    if name.ends_with(".lock") {
        bail!("workspace name cannot end with '.lock'");
    }
    Ok(())
}

pub fn validate(name: &str) -> Result<()> {
    validate_basic(name)?;
    let output = Command::new("git")
        .args(["check-ref-format", "--branch", name])
        .output()
        .context("failed to run git")?;
    if !output.status.success() {
        bail!("invalid workspace name {name:?}: not a valid Git branch name");
    }
    Ok(())
}

pub fn sanitize(raw: &str) -> Option<String> {
    let mut text = raw
        .trim()
        .trim_matches(|ch| matches!(ch, '`' | '"' | '\'' | '*' | '_'));
    if let Some(rest) = text.strip_prefix("refs/heads/") {
        text = rest;
    }
    for prefix in ["branch name:", "branch:", "name:"] {
        if text.len() >= prefix.len()
            && text.is_char_boundary(prefix.len())
            && text[..prefix.len()].eq_ignore_ascii_case(prefix)
        {
            text = &text[prefix.len()..];
            break;
        }
    }
    let text = text.trim_start_matches(|ch: char| ch.is_whitespace() || matches!(ch, '-' | '*'));
    let text = strip_numbering(text);
    let mut name = String::new();
    let mut separated = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            if separated && !name.is_empty() {
                name.push('-');
            }
            separated = false;
            name.push(ch.to_ascii_lowercase());
        } else {
            separated = true;
        }
    }
    let name = name.trim_matches('-');
    if name.is_empty() {
        return None;
    }
    let mut name = name.chars().take(MAX_LENGTH).collect::<String>();
    while name.ends_with('-') {
        name.pop();
    }
    if name.is_empty() || validate_basic(&name).is_err() {
        return None;
    }
    Some(name)
}

fn strip_numbering(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
    }
    if index == 0 || index >= bytes.len() {
        return text;
    }
    if !matches!(bytes[index], b'.' | b')' | b':') {
        return text;
    }
    let rest = &text[index + 1..];
    if rest.is_empty() || rest.chars().next().is_some_and(char::is_whitespace) {
        rest.trim_start()
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::{sanitize, validate_basic};

    #[test]
    fn sanitize_builds_branch_safe_names() {
        assert_eq!(
            sanitize("feat/OAuth Login"),
            Some("feat-oauth-login".to_string())
        );
        assert_eq!(
            sanitize("1. `fix: payment retry`"),
            Some("fix-payment-retry".to_string())
        );
        assert_eq!(
            sanitize("refs/heads/feat-passkey"),
            Some("feat-passkey".to_string())
        );
        assert_eq!(
            sanitize("branch name: add search"),
            Some("add-search".to_string())
        );
        assert_eq!(sanitize("新增支付回调"), None);
        assert_eq!(sanitize("---"), None);
        assert_eq!(sanitize("2.0-release"), Some("2-0-release".to_string()));
    }

    #[test]
    fn sanitize_limits_the_length() {
        let name = sanitize(&"a-".repeat(100)).unwrap();
        assert!(name.len() <= 64);
        assert!(!name.ends_with('-'));
    }

    #[test]
    fn basic_validation_rejects_unsafe_names() {
        assert!(validate_basic("feat-login").is_ok());
        assert!(validate_basic("feat/login").is_err());
        assert!(validate_basic("-feat").is_err());
        assert!(validate_basic("feat.").is_err());
        assert!(validate_basic("a@{b").is_err());
        assert!(validate_basic("").is_err());
    }
}
