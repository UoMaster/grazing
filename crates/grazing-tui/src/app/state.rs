use crate::data::{DiffMode, DiffSnapshot, FileEntry, PatchKey};
use std::collections::HashMap;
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

    pub fn start(&mut self, id: u64, title: &str) {
        self.job = Some(Job {
            id,
            remote_id: None,
            title: title.to_string(),
            pid: None,
            started: Instant::now(),
        });
        self.follow = true;
        self.push(LogKind::Command, &format!("▸ {title}"));
    }

    pub fn finish(&mut self, ok: bool, code: Option<i32>, duration: Duration, error: Option<&str>) {
        let Some(job) = self.job.take() else {
            return;
        };
        let elapsed = if duration.as_secs() > 0 {
            format!("{:.1}s", duration.as_secs_f64())
        } else {
            format!("{}ms", duration.as_millis())
        };
        if ok {
            self.push(LogKind::Success, &format!("✓ {} · {elapsed}", job.title));
        } else {
            let code = code
                .map(|code| format!("exit {code}"))
                .unwrap_or_else(|| "stopped".to_string());
            self.push(
                LogKind::Error,
                &format!("✕ {} · {code} · {elapsed}", job.title),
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

pub struct Changes {
    pub mode: DiffMode,
    pub snapshot: Option<DiffSnapshot>,
    pub loading: bool,
    pub request: u64,
    pub selected: usize,
    pub scroll: usize,
    pub project: Option<String>,
    pub patch_focus: bool,
    pub patch_key: Option<PatchKey>,
    pub patch_text: Option<String>,
    pub patch_error: Option<String>,
    pub patch_loading: bool,
    pub patch_due: Option<(PatchKey, Instant)>,
    pub patch_request: u64,
    pub patch_scroll: usize,
    pub patch_x: usize,
    pub patch_width: usize,
    pub cache: HashMap<PatchKey, String>,
    pub error: Option<String>,
}

impl Changes {
    pub fn new() -> Self {
        Changes {
            mode: DiffMode::Working,
            snapshot: None,
            loading: false,
            request: 0,
            selected: 0,
            scroll: 0,
            project: None,
            patch_focus: false,
            patch_key: None,
            patch_text: None,
            patch_error: None,
            patch_loading: false,
            patch_due: None,
            patch_request: 0,
            patch_scroll: 0,
            patch_x: 0,
            patch_width: 0,
            cache: HashMap::new(),
            error: None,
        }
    }

    pub fn files(&self) -> Vec<&FileEntry> {
        let Some(snapshot) = &self.snapshot else {
            return Vec::new();
        };
        snapshot
            .files
            .iter()
            .filter(|file| {
                self.project
                    .as_ref()
                    .is_none_or(|project| &file.project == project)
            })
            .collect()
    }

    pub fn current_file(&self) -> Option<&FileEntry> {
        self.files().get(self.selected).copied()
    }

    pub fn move_selection(&mut self, delta: isize) {
        let len = self.files().len();
        if len == 0 {
            self.selected = 0;
            return;
        }
        let current = self.selected.min(len - 1) as isize;
        self.selected = (current + delta).clamp(0, len as isize - 1) as usize;
        self.scroll = 0;
        self.patch_scroll = 0;
        self.patch_x = 0;
        self.prepare_patch();
    }

    pub fn clamp(&mut self) {
        let len = self.files().len();
        self.selected = if len == 0 {
            0
        } else {
            self.selected.min(len - 1)
        };
    }

    pub fn prepare_patch(&mut self) {
        self.patch_scroll = 0;
        self.patch_x = 0;
        let Some(file) = self.current_file().cloned() else {
            self.patch_key = None;
            self.patch_text = None;
            self.patch_loading = false;
            self.patch_due = None;
            return;
        };
        let key = PatchKey::new(self.mode, &file.project, &file.path);
        if self.patch_key.as_ref() == Some(&key)
            && (self.patch_loading || self.patch_text.is_some())
        {
            return;
        }
        self.patch_key = Some(key.clone());
        self.patch_error = None;
        if let Some(text) = self.cache.get(&key) {
            self.patch_width = patch_width(text);
            self.patch_text = Some(text.clone());
            self.patch_loading = false;
            self.patch_due = None;
        } else {
            self.patch_text = None;
            self.patch_width = 0;
            self.patch_loading = true;
            self.patch_due = Some((key, Instant::now() + Duration::from_millis(90)));
        }
    }

    pub fn reset(&mut self) {
        self.snapshot = None;
        self.loading = false;
        self.selected = 0;
        self.scroll = 0;
        self.patch_focus = false;
        self.patch_key = None;
        self.patch_text = None;
        self.patch_error = None;
        self.patch_loading = false;
        self.patch_due = None;
        self.patch_scroll = 0;
        self.patch_x = 0;
        self.patch_width = 0;
        self.cache.clear();
        self.error = None;
    }

    pub fn totals(&self) -> (usize, usize, usize) {
        let files = self.files();
        let additions = files.iter().map(|file| file.additions).sum();
        let deletions = files.iter().map(|file| file.deletions).sum();
        (files.len(), additions, deletions)
    }

    pub fn note_patch(&mut self, text: &str) {
        self.patch_width = patch_width(text);
    }
}

pub fn patch_width(text: &str) -> usize {
    text.lines()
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
