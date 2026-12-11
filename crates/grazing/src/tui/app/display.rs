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
        if total < 76 {
            return 0;
        }
        let longest = self
            .workspaces
            .iter()
            .map(|workspace| console::measure_text_width(&workspace.reference))
            .max()
            .unwrap_or(0);
        let width = (longest + 12).clamp(26, 46) as u16;
        width.min(total.saturating_sub(40))
    }
}
