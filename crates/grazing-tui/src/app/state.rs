use crate::i18n;
use grazing_schema::Language;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
    pub created: Instant,
}

#[derive(Clone, Copy)]
pub enum LogKind {
    Command,
    Output,
    Stderr,
    Success,
    Error,
    Dim,
}

pub struct LogLine {
    pub text: String,
    pub kind: LogKind,
}

pub struct Job {
    pub id: u64,
    pub remote_id: Option<String>,
    pub title: String,
    pub pid: Option<u32>,
    pub started: Instant,
}

#[derive(Default)]
pub struct Activity {
    pub lines: Vec<LogLine>,
    pub scroll_from_bottom: usize,
    pub job: Option<Job>,
    pub follow: bool,
}

impl Activity {
    pub fn push(&mut self, kind: LogKind, text: &str) {
        let mut added = 0usize;
        if text.is_empty() {
            self.lines.push(LogLine {
                text: String::new(),
                kind,
            });
            added = 1;
        } else {
            for line in text.lines() {
                self.lines.push(LogLine {
                    text: line.to_string(),
                    kind,
                });
                added += 1;
            }
        }
        if self.lines.len() > 20_000 {
            self.lines.drain(..1000);
        }
        if self.follow {
            self.scroll_from_bottom = 0;
        } else {
            self.scroll_from_bottom = self.scroll_from_bottom.saturating_add(added);
        }
    }

    pub fn start(&mut self, id: u64, title: &str, detail: Option<&str>) {
        self.job = Some(Job {
            id,
            remote_id: None,
            title: title.to_string(),
            pid: None,
            started: Instant::now(),
        });
        self.follow = true;
        self.push(LogKind::Command, &format!("▸ {title}"));
        if let Some(detail) = detail
            && !detail.is_empty()
        {
            self.push(LogKind::Dim, &format!("  {detail}"));
        }
    }

    pub fn finish(
        &mut self,
        lang: Language,
        ok: bool,
        code: Option<i32>,
        duration: Duration,
        error: Option<&str>,
    ) {
        let Some(job) = self.job.take() else {
            return;
        };
        let elapsed = if duration.as_secs() > 0 {
            format!("{:.1}s", duration.as_secs_f64())
        } else {
            format!("{}ms", duration.as_millis())
        };
        if ok {
            self.push(
                LogKind::Success,
                &i18n::tr(
                    lang,
                    "✓ {title} · {elapsed}",
                    &[("title", &job.title), ("elapsed", &elapsed)],
                ),
            );
        } else {
            let code = code
                .map(|code| format!("exit {code}"))
                .unwrap_or_else(|| i18n::t(lang, "Stopped").to_string());
            self.push(
                LogKind::Error,
                &i18n::tr(
                    lang,
                    "✕ {title} · {code} · {elapsed}",
                    &[
                        ("title", &job.title),
                        ("code", &code),
                        ("elapsed", &elapsed),
                    ],
                ),
            );
            if let Some(error) = error {
                self.push(LogKind::Error, error);
            }
        }
        self.push(LogKind::Dim, "");
    }

    pub fn scroll(&mut self, delta: isize) {
        if delta > 0 {
            self.scroll_from_bottom = self.scroll_from_bottom.saturating_sub(delta as usize);
            self.follow = self.scroll_from_bottom == 0;
        } else {
            self.scroll_from_bottom = self.scroll_from_bottom.saturating_add((-delta) as usize);
            self.follow = false;
        }
    }

    pub fn running(&self) -> bool {
        self.job.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{Activity, LogKind};

    #[test]
    fn scrolls_between_history_and_live_output() {
        let mut activity = Activity {
            follow: true,
            ..Activity::default()
        };
        for index in 0..10 {
            activity.push(LogKind::Output, &format!("line {index}"));
        }
        activity.scroll(-3);
        assert_eq!(activity.scroll_from_bottom, 3);
        assert!(!activity.follow);
        let before = activity.lines.len();
        activity.push(LogKind::Output, "new line");
        assert_eq!(activity.scroll_from_bottom, 4);
        assert_eq!(activity.lines.len(), before + 1);
        activity.scroll(10);
        assert_eq!(activity.scroll_from_bottom, 0);
        assert!(activity.follow);
    }
}
