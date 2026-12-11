use crate::registry;

#[derive(Default)]
pub struct Porcelain {
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub ahead: Option<usize>,
    pub behind: Option<usize>,
    pub dirty: usize,
    pub staged: usize,
    pub unstaged: usize,
    pub untracked: usize,
    pub conflicts: usize,
}

pub fn parse_porcelain(text: &str) -> Porcelain {
    let mut porcelain = Porcelain::default();
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("# branch.head ") {
            let value = value.trim();
            if !value.is_empty() && value != "(detached)" {
                porcelain.branch = Some(value.to_string());
            }
        } else if let Some(value) = line.strip_prefix("# branch.upstream ") {
            let value = value.trim();
            if !value.is_empty() {
                porcelain.upstream = Some(value.to_string());
            }
        } else if let Some(value) = line.strip_prefix("# branch.ab ") {
            let mut parts = value.split_whitespace();
            porcelain.ahead = parts
                .next()
                .and_then(|value| value.strip_prefix('+'))
                .and_then(|value| value.parse().ok());
            porcelain.behind = parts
                .next()
                .and_then(|value| value.strip_prefix('-'))
                .and_then(|value| value.parse().ok());
        } else if let Some(value) = line.strip_prefix("1 ") {
            porcelain.dirty += 1;
            count_xy(value, &mut porcelain);
        } else if let Some(value) = line.strip_prefix("2 ") {
            porcelain.dirty += 1;
            count_xy(value, &mut porcelain);
        } else if line.starts_with("u ") {
            porcelain.dirty += 1;
            porcelain.conflicts += 1;
        } else if line.starts_with("? ") {
            porcelain.dirty += 1;
            porcelain.untracked += 1;
        }
    }
    porcelain
}

fn count_xy(value: &str, porcelain: &mut Porcelain) {
    let bytes = value.as_bytes();
    if bytes.len() < 2 {
        return;
    }
    if bytes[0] != b'.' {
        porcelain.staged += 1;
    }
    if bytes[1] != b'.' {
        porcelain.unstaged += 1;
    }
}

pub fn relative_time(timestamp: u64) -> String {
    relative_time_at(timestamp, registry::now())
}

fn relative_time_at(timestamp: u64, now: u64) -> String {
    if timestamp == 0 {
        return "-".to_string();
    }
    let seconds = now.saturating_sub(timestamp);
    match seconds {
        0..=59 => "just now".to_string(),
        60..=3_599 => format!("{}m ago", seconds / 60),
        3_600..=86_399 => format!("{}h ago", seconds / 3_600),
        86_400..=604_799 => format!("{}d ago", seconds / 86_400),
        604_800..=2_591_999 => format!("{}w ago", seconds / 604_800),
        2_592_000..=31_535_999 => format!("{}mo ago", seconds / 2_592_000),
        _ => format!("{}y ago", seconds / 31_536_000),
    }
}

#[cfg(test)]
mod tests {
    use super::{Porcelain, parse_porcelain, relative_time_at};

    #[test]
    fn parses_porcelain_v2() {
        let text = "# branch.oid abc\n# branch.head feat-passkey\n# branch.upstream origin/feat-passkey\n# branch.ab +3 -1\n1 .M N... 100644 100644 100644 abc abc src/auth.ts\n2 R. N... 100644 100644 100644 abc abc R100 src/new.ts\tsrc/old.ts\nu UU N... 100644 100644 100644 100644 abc abc abc src/conflict.ts\n? src/new-file.ts\n";
        let porcelain = parse_porcelain(text);
        assert_eq!(porcelain.branch.as_deref(), Some("feat-passkey"));
        assert_eq!(porcelain.upstream.as_deref(), Some("origin/feat-passkey"));
        assert_eq!(porcelain.ahead, Some(3));
        assert_eq!(porcelain.behind, Some(1));
        assert_eq!(porcelain.dirty, 4);
        assert_eq!(porcelain.staged, 1);
        assert_eq!(porcelain.unstaged, 1);
        assert_eq!(porcelain.untracked, 1);
        assert_eq!(porcelain.conflicts, 1);
    }

    #[test]
    fn detects_a_detached_head() {
        let porcelain = parse_porcelain("# branch.head (detached)\n");
        assert!(porcelain.branch.is_none());
    }

    #[test]
    fn formats_relative_times() {
        assert_eq!(relative_time_at(100, 100), "just now");
        assert_eq!(relative_time_at(100, 160), "1m ago");
        assert_eq!(relative_time_at(100, 3_700), "1h ago");
        assert_eq!(relative_time_at(100, 86_500), "1d ago");
        assert_eq!(relative_time_at(100, 604_900), "1w ago");
        assert_eq!(relative_time_at(100, 2_592_100), "1mo ago");
        assert_eq!(relative_time_at(100, 31_536_100), "1y ago");
    }

    #[test]
    fn default_porcelain_is_empty() {
        let porcelain = Porcelain::default();
        assert_eq!(porcelain.dirty, 0);
        assert!(porcelain.branch.is_none());
    }
}
