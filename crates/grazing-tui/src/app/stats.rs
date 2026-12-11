use super::*;

impl App {
    pub fn request_stats(&mut self, force: bool) {
        if self.stats_loading {
            return;
        }
        if !force && self.last_stats.elapsed() < Duration::from_secs(5) {
            return;
        }
        self.stats_loading = true;
        self.last_stats = Instant::now();
        self.dirty = true;
        task::load_stats(self.tx.clone(), self.client.clone());
    }

    pub fn request_disk(&mut self, force: bool) {
        if self.disk_loading {
            return;
        }
        if !force && self.last_disk.elapsed() < Duration::from_secs(180) {
            return;
        }
        self.disk_loading = true;
        self.last_disk = Instant::now();
        self.dirty = true;
        task::load_disk(self.tx.clone(), self.client.clone());
    }
}
