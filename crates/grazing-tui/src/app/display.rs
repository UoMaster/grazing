use super::*;
use crate::ui::design;

impl App {
    pub fn updated_ago(&self) -> String {
        match self.selected_snapshot() {
            Some(snapshot) => self.age_label(snapshot.loaded_at.elapsed().as_secs()),
            None => self.t("Loading").to_string(),
        }
    }

    pub fn age_label(&self, seconds: u64) -> String {
        if seconds < 2 {
            self.t("Just now").to_string()
        } else if seconds < 60 {
            let value = seconds.to_string();
            self.tr("{seconds}s ago", &[("seconds", &value)])
        } else {
            let minutes = (seconds / 60).to_string();
            self.tr("{minutes}m ago", &[("minutes", &minutes)])
        }
    }

    pub fn diff_updated_ago(&self) -> String {
        if self.changes.loading {
            return match &self.changes.snapshot {
                Some(snapshot) => format!(
                    "{} · {} {}",
                    self.age_label(snapshot.loaded_at.elapsed().as_secs()),
                    self.spinner(),
                    self.t("Refreshing")
                ),
                None => format!("{} {}", self.spinner(), self.t("Refreshing")),
            };
        }
        match &self.changes.snapshot {
            Some(snapshot) => self.age_label(snapshot.loaded_at.elapsed().as_secs()),
            None => self.t("Loading").to_string(),
        }
    }

    pub fn list_updated_ago(&self) -> String {
        self.age_label(self.last_list.elapsed().as_secs())
    }

    pub fn sidebar_width(&self, total: u16) -> u16 {
        let visible = match self.sidebar_override {
            Some(show) => show && total >= design::SIDEBAR_TOGGLE_WIDTH,
            None => total >= design::SIDEBAR_AUTO_WIDTH,
        };
        if !visible {
            return 0;
        }
        let longest = self
            .workspaces
            .iter()
            .map(|workspace| console::measure_text_width(&workspace.name))
            .max()
            .unwrap_or(6);
        let width = (longest + design::SIDEBAR_WIDTH_EXTRA).clamp(
            design::SIDEBAR_WIDTH_MIN as usize,
            design::SIDEBAR_WIDTH_MAX as usize,
        ) as u16;
        width.min(total.saturating_sub(design::SIDEBAR_MAIN_MIN_WIDTH))
    }

    pub fn sidebar_active(&self) -> bool {
        match self.sidebar_override {
            Some(show) => show && self.screen.0 >= design::SIDEBAR_TOGGLE_WIDTH,
            None => self.screen.0 >= design::SIDEBAR_AUTO_WIDTH,
        }
    }

    pub fn toggle_sidebar(&mut self) {
        if self.screen.0 < design::SIDEBAR_TOGGLE_WIDTH {
            self.toast(
                ToastKind::Error,
                self.t("Terminal too narrow for the sidebar"),
            );
            return;
        }
        let show = !self.sidebar_active();
        self.sidebar_override = Some(show);
        self.sidebar_visible = show;
        if show {
            self.focus = Focus::Sidebar;
        } else {
            self.focus = Focus::Main;
        }
        self.dirty = true;
    }
}
