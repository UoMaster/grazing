use super::*;

impl App {
    pub fn updated_ago(&self) -> String {
        match self.selected_snapshot() {
            Some(snapshot) => {
                let seconds = snapshot.loaded_at.elapsed().as_secs();
                if seconds < 2 {
                    "just now".to_string()
                } else if seconds < 60 {
                    format!("{seconds}s ago")
                } else {
                    format!("{}m ago", seconds / 60)
                }
            }
            None => "loading".to_string(),
        }
    }

    pub fn sidebar_width(&self, total: u16) -> u16 {
        let visible = match self.sidebar_override {
            Some(show) => show && total >= 64,
            None => total >= 90,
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
        let width = (longest + 14).clamp(22, 34) as u16;
        width.min(total.saturating_sub(44))
    }

    pub fn sidebar_active(&self) -> bool {
        match self.sidebar_override {
            Some(show) => show && self.screen.0 >= 64,
            None => self.screen.0 >= 90,
        }
    }

    pub fn toggle_sidebar(&mut self) {
        if self.screen.0 < 64 {
            self.toast(ToastKind::Error, "terminal too narrow for the sidebar");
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
