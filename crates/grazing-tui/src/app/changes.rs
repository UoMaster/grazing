use crate::data::{DiffMode, DiffSnapshot, FileEntry, PatchData, PatchKey};
use crate::tree::{self, DirRow, TreeRow};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

pub const MIN_LIST_WIDTH: u16 = 24;
pub const MIN_PATCH_WIDTH: u16 = 40;

mod patch_layout;
use patch_layout::build_line_numbers;
pub use patch_layout::{PatchRow, build_patch_rows, patch_lines, patch_width};

pub struct Changes {
    pub mode: DiffMode,
    pub snapshot: Option<DiffSnapshot>,
    pub loading: bool,
    pub request: u64,
    pub cursor: usize,
    pub scroll: usize,
    pub collapsed: HashSet<String>,
    pub rows: Vec<TreeRow>,
    pub reveal: bool,
    pub view_rows: usize,
    pub split_width: u16,
    pub body_x: u16,
    pub body_width: u16,
    pub project: Option<String>,
    pub patch_focus: bool,
    pub fullscreen: bool,
    pub patch_key: Option<PatchKey>,
    pub patch_text: Option<String>,
    pub patch_truncated: bool,
    pub patch_escaped: bool,
    pub patch_bytes: usize,
    pub patch_limit: usize,
    pub patch_error: Option<String>,
    pub patch_loading: bool,
    pub patch_due: Option<(PatchKey, Instant)>,
    pub patch_request: u64,
    pub patch_scroll: usize,
    pub patch_x: usize,
    pub patch_width: usize,
    pub wrap: bool,
    pub patch_rows: Vec<PatchRow>,
    pub patch_rows_width: usize,
    pub patch_rows_wrap: bool,
    pub patch_code_width: usize,
    pub patch_gutter_width: usize,
    pub patch_number_width: usize,
    pub patch_anchor: Option<usize>,
    pub cache: HashMap<PatchKey, PatchData>,
    pub error: Option<String>,
}

impl Changes {
    pub fn new() -> Self {
        Changes {
            mode: DiffMode::Working,
            snapshot: None,
            loading: false,
            request: 0,
            cursor: 0,
            scroll: 0,
            collapsed: HashSet::new(),
            rows: Vec::new(),
            reveal: false,
            view_rows: 0,
            split_width: 0,
            body_x: 0,
            body_width: 0,
            project: None,
            patch_focus: false,
            fullscreen: false,
            patch_key: None,
            patch_text: None,
            patch_truncated: false,
            patch_escaped: false,
            patch_bytes: 0,
            patch_limit: 0,
            patch_error: None,
            patch_loading: false,
            patch_due: None,
            patch_request: 0,
            patch_scroll: 0,
            patch_x: 0,
            patch_width: 0,
            wrap: true,
            patch_rows: Vec::new(),
            patch_rows_width: usize::MAX,
            patch_rows_wrap: true,
            patch_code_width: 0,
            patch_gutter_width: 0,
            patch_number_width: 0,
            patch_anchor: None,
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

    fn file_at(&self, index: usize) -> Option<&FileEntry> {
        let snapshot = self.snapshot.as_ref()?;
        snapshot
            .files
            .iter()
            .filter(|file| {
                self.project
                    .as_ref()
                    .is_none_or(|project| &file.project == project)
            })
            .nth(index)
    }

    pub fn current_row(&self) -> Option<&TreeRow> {
        self.rows.get(self.cursor)
    }

    pub fn current_file(&self) -> Option<&FileEntry> {
        let index = self.current_row()?.file_index()?;
        self.file_at(index)
    }

    pub fn current_dir(&self) -> Option<&DirRow> {
        match self.current_row()? {
            TreeRow::Dir(dir) => Some(dir),
            TreeRow::File(_) => None,
        }
    }

    pub fn rebuild(&mut self) {
        self.rows = tree::build(
            self.snapshot.as_ref(),
            self.project.as_deref(),
            &self.collapsed,
        );
        self.clamp();
        self.reveal = true;
    }

    pub fn clamp(&mut self) {
        self.cursor = if self.rows.is_empty() {
            0
        } else {
            self.cursor.min(self.rows.len() - 1)
        };
    }

    fn set_cursor(&mut self, next: usize) {
        if next == self.cursor {
            return;
        }
        self.cursor = next;
        self.reveal = true;
        self.patch_scroll = 0;
        self.patch_x = 0;
        self.prepare_patch();
    }

    pub fn move_cursor(&mut self, delta: isize) {
        if self.rows.is_empty() {
            self.cursor = 0;
            return;
        }
        let current = self.cursor.min(self.rows.len() - 1) as isize;
        let last = self.rows.len() as isize - 1;
        let next = (current + delta).clamp(0, last) as usize;
        self.set_cursor(next);
    }

    pub fn jump_cursor(&mut self, last: bool) {
        if self.rows.is_empty() {
            return;
        }
        let next = if last { self.rows.len() - 1 } else { 0 };
        self.cursor = next;
        self.reveal = true;
        self.patch_scroll = 0;
        self.patch_x = 0;
        self.prepare_patch();
    }

    pub fn click_row(&mut self, index: usize) {
        let Some(row) = self.rows.get(index) else {
            return;
        };
        if matches!(row, TreeRow::Dir(_)) {
            self.toggle_dir_at(index);
        } else {
            self.set_cursor(index);
        }
    }

    pub fn activate(&mut self) {
        if self.patch_focus {
            return;
        }
        let index = self.cursor;
        let Some(row) = self.rows.get(index) else {
            return;
        };
        let is_dir = matches!(row, TreeRow::Dir(_));
        if is_dir {
            self.toggle_dir_at(index);
        } else {
            self.patch_focus = true;
        }
    }

    pub fn toggle_dir_at(&mut self, index: usize) {
        let Some(TreeRow::Dir(dir)) = self.rows.get(index) else {
            return;
        };
        let key = dir.key.clone();
        if !self.collapsed.remove(&key) {
            self.collapsed.insert(key.clone());
        }
        self.rows = tree::build(
            self.snapshot.as_ref(),
            self.project.as_deref(),
            &self.collapsed,
        );
        self.cursor = self
            .rows
            .iter()
            .position(|row| matches!(row, TreeRow::Dir(dir) if dir.key == key))
            .unwrap_or_else(|| index.min(self.rows.len().saturating_sub(1)));
        self.reveal = true;
        self.patch_scroll = 0;
        self.patch_x = 0;
        self.prepare_patch();
    }

    pub fn fold_left(&mut self) {
        let Some(row) = self.rows.get(self.cursor) else {
            return;
        };
        let depth = row.depth();
        let expanded = matches!(row, TreeRow::Dir(dir) if !dir.collapsed);
        if expanded {
            self.toggle_dir_at(self.cursor);
            return;
        }
        if depth == 0 {
            return;
        }
        let parent = self.rows[..self.cursor]
            .iter()
            .rposition(|row| matches!(row, TreeRow::Dir(dir) if dir.depth + 1 == depth));
        if let Some(index) = parent {
            self.set_cursor(index);
        }
    }

    pub fn fold_right(&mut self) {
        let Some(row) = self.rows.get(self.cursor) else {
            return;
        };
        let (depth, collapsed) = match row {
            TreeRow::Dir(dir) => (dir.depth, dir.collapsed),
            TreeRow::File(_) => return,
        };
        if collapsed {
            self.toggle_dir_at(self.cursor);
            return;
        }
        let next = self.cursor + 1;
        if self.rows.get(next).is_some_and(|row| row.depth() > depth) {
            self.set_cursor(next);
        }
    }

    pub fn scroll_rows(&mut self, delta: isize) {
        let view = self.view_rows.max(1);
        let max = self.rows.len().saturating_sub(view);
        let next = if delta >= 0 {
            self.scroll.saturating_add(delta as usize)
        } else {
            self.scroll.saturating_sub((-delta) as usize)
        };
        self.scroll = next.min(max);
        self.reveal = false;
    }

    pub fn list_width(&self, width: u16) -> u16 {
        let min = MIN_LIST_WIDTH.min(width);
        let max = width
            .saturating_sub(MIN_PATCH_WIDTH.saturating_add(1))
            .max(min);
        if self.split_width == 0 {
            (width * 38 / 100).clamp(28, 52).clamp(min, max)
        } else {
            self.split_width.clamp(min, max)
        }
    }

    pub fn resize_list(&mut self, column: u16) {
        if self.body_width == 0 {
            return;
        }
        let width = column.saturating_sub(self.body_x);
        let min = MIN_LIST_WIDTH.min(self.body_width);
        let max = self
            .body_width
            .saturating_sub(MIN_PATCH_WIDTH.saturating_add(1))
            .max(min);
        self.split_width = width.clamp(min, max);
    }

    pub fn clamp_scroll(&mut self, view: usize) {
        self.view_rows = view;
        let max = self.rows.len().saturating_sub(view);
        if self.scroll > max {
            self.scroll = max;
        }
        if view == 0 || !self.reveal {
            return;
        }
        if self.rows.is_empty() {
            self.reveal = false;
            return;
        }
        let cursor = self.cursor.min(self.rows.len() - 1);
        if cursor < self.scroll {
            self.scroll = cursor;
        } else if cursor >= self.scroll + view {
            self.scroll = cursor + 1 - view;
        }
        self.scroll = self.scroll.min(max);
        self.reveal = false;
    }

    pub fn invalidate_patch_rows(&mut self) {
        self.patch_rows.clear();
        self.patch_rows_width = usize::MAX;
    }

    pub fn ensure_patch_layout(&mut self, full_width: usize, wrap: bool) {
        if self.patch_rows_width == full_width && self.patch_rows_wrap == wrap {
            return;
        }
        self.patch_rows.clear();
        let Some(text) = self.patch_text.as_deref() else {
            self.patch_rows_width = full_width;
            self.patch_rows_wrap = wrap;
            self.patch_number_width = 0;
            self.patch_gutter_width = 0;
            self.patch_code_width = full_width;
            return;
        };
        let (numbers, number_width) = build_line_numbers(text);
        let gutter = number_width * 2 + 4;
        let code_width = full_width.saturating_sub(gutter).max(1);
        let wrap_width = if wrap { code_width } else { 0 };
        self.patch_rows = build_patch_rows(text, &numbers, wrap_width);
        self.patch_number_width = number_width;
        self.patch_gutter_width = gutter;
        self.patch_code_width = code_width;
        self.patch_rows_width = full_width;
        self.patch_rows_wrap = wrap;
    }

    pub fn prepare_patch(&mut self) {
        self.patch_scroll = 0;
        self.patch_x = 0;
        let Some(file) = self.current_file().cloned() else {
            self.patch_key = None;
            self.patch_text = None;
            self.clear_patch_meta();
            self.patch_error = None;
            self.patch_loading = false;
            self.patch_due = None;
            self.patch_width = 0;
            self.invalidate_patch_rows();
            return;
        };
        let key = PatchKey::new(
            self.mode,
            &file.project,
            &file.path,
            file.old_path.as_deref(),
        );
        if self.patch_key.as_ref() == Some(&key)
            && (self.patch_loading || self.patch_text.is_some())
        {
            return;
        }
        self.patch_key = Some(key.clone());
        self.patch_error = None;
        self.invalidate_patch_rows();
        if let Some(data) = self.cache.get(&key).cloned() {
            self.patch_width = patch_width(&data.text);
            self.patch_text = Some(data.text.clone());
            self.patch_truncated = data.truncated;
            self.patch_escaped = data.escaped;
            self.patch_bytes = data.bytes;
            self.patch_limit = data.limit;
            self.patch_loading = false;
            self.patch_due = None;
        } else {
            self.patch_text = None;
            self.clear_patch_meta();
            self.patch_width = 0;
            self.patch_loading = true;
            self.patch_due = Some((key, Instant::now() + Duration::from_millis(90)));
        }
    }

    pub fn reset(&mut self) {
        self.snapshot = None;
        self.loading = false;
        self.cursor = 0;
        self.scroll = 0;
        self.rows.clear();
        self.reveal = true;
        self.view_rows = 0;
        self.patch_focus = false;
        self.patch_key = None;
        self.patch_text = None;
        self.clear_patch_meta();
        self.patch_error = None;
        self.patch_loading = false;
        self.patch_due = None;
        self.patch_scroll = 0;
        self.patch_x = 0;
        self.patch_width = 0;
        self.patch_anchor = None;
        self.invalidate_patch_rows();
        self.cache.clear();
        self.error = None;
    }

    pub fn reset_workspace(&mut self) {
        self.reset();
        self.project = None;
        self.collapsed.clear();
        self.fullscreen = false;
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

    pub fn clear_patch_meta(&mut self) {
        self.patch_truncated = false;
        self.patch_escaped = false;
        self.patch_bytes = 0;
        self.patch_limit = 0;
    }
}
