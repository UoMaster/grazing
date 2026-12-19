use crate::i18n::{self, Language};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn relative_time(lang: Language, timestamp: u64) -> String {
    if timestamp == 0 {
        return "-".to_string();
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let seconds = now.saturating_sub(timestamp);
    match seconds {
        0..=59 => i18n::t(lang, "Just now").to_string(),
        60..=3_599 => i18n::tr(
            lang,
            "{count}m ago",
            &[("count", &(seconds / 60).to_string())],
        ),
        3_600..=86_399 => i18n::tr(
            lang,
            "{count}h ago",
            &[("count", &(seconds / 3_600).to_string())],
        ),
        86_400..=604_799 => i18n::tr(
            lang,
            "{count}d ago",
            &[("count", &(seconds / 86_400).to_string())],
        ),
        604_800..=2_591_999 => i18n::tr(
            lang,
            "{count}w ago",
            &[("count", &(seconds / 604_800).to_string())],
        ),
        2_592_000..=31_535_999 => i18n::tr(
            lang,
            "{count}mo ago",
            &[("count", &(seconds / 2_592_000).to_string())],
        ),
        _ => i18n::tr(
            lang,
            "{count}y ago",
            &[("count", &(seconds / 31_536_000).to_string())],
        ),
    }
}
