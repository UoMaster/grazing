use super::*;
use crate::overlay::Overlay;
use crate::task;
use std::time::{Duration, Instant};

impl App {
    pub fn request_list(&mut self) {
        if self.list_loading {
            return;
        }
        self.list_loading = true;
        self.last_list = Instant::now();
        task::load_list(self.tx.clone(), self.client.clone());
        self.dirty = true;
    }

    pub fn request_snapshot(&mut self, force: bool) {
        let Some(details) = self.selected_details().cloned() else {
            return;
        };
        if self.snapshot_loading.contains(&details.id) {
            if force {
                self.snapshot_pending.insert(details.id);
            }
            return;
        }
        if !force
            && self
                .snapshots
                .get(&details.id)
                .is_some_and(|snapshot| snapshot.loaded_at.elapsed() < Duration::from_secs(6))
        {
            return;
        }
        self.snapshot_loading.insert(details.id.clone());
        self.last_snapshot_try = Instant::now();
        self.dirty = true;
        task::load_snapshot(self.tx.clone(), self.client.clone(), details, false);
    }

    pub fn request_diff(&mut self, reset: bool) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, self.t("Select a workspace first"));
            return;
        };
        if !reset && self.changes.loading {
            return;
        }
        if !reset
            && self
                .changes
                .snapshot
                .as_ref()
                .is_some_and(|snapshot| snapshot.loaded_at.elapsed() < Duration::from_secs(15))
        {
            return;
        }
        if reset {
            self.changes.reset();
        }
        self.changes.request += 1;
        self.changes.loading = true;
        self.changes.error = None;
        self.dirty = true;
        task::load_diff(
            self.tx.clone(),
            self.client.clone(),
            self.changes.request,
            details,
            self.changes.mode,
        );
    }

    pub fn refresh_diff(&mut self) {
        let Some(details) = self.selected_details().cloned() else {
            return;
        };
        if self.changes.loading {
            return;
        }
        self.changes.request += 1;
        self.changes.loading = true;
        self.changes.error = None;
        self.dirty = true;
        task::load_diff(
            self.tx.clone(),
            self.client.clone(),
            self.changes.request,
            details,
            self.changes.mode,
        );
    }

    pub fn focus_refresh(&mut self) {
        self.request_snapshot(true);
        self.request_list();
        self.request_runtime(true);
        if self.view == View::Changes {
            self.refresh_diff();
        }
        self.dirty = true;
    }

    pub fn refresh(&mut self) {
        self.request_list();
        self.request_snapshot(true);
        self.request_stats(true);
        self.request_disk(true);
        self.request_runtime(true);
        if self.view == View::Changes {
            self.request_diff(true);
        }
        self.toast(ToastKind::Info, self.t("Refreshing"));
    }

    pub fn tick(&mut self) {
        self.spinner = self.spinner.wrapping_add(1);
        let mut dirty = false;
        if self.toast.as_ref().is_some_and(|toast| {
            toast.created.elapsed() > Duration::from_millis(crate::ui::design::TOAST_TTL_MS)
        }) {
            self.toast = None;
            dirty = true;
        }
        if self.overlays.is_empty() && !self.activity.running() {
            if self.last_snapshot_try.elapsed() > Duration::from_secs(10)
                && self
                    .selected_snapshot()
                    .is_none_or(|snapshot| snapshot.loaded_at.elapsed() > Duration::from_secs(10))
            {
                self.request_snapshot(false);
            }
            if self.last_list.elapsed() > Duration::from_secs(120) {
                self.request_list();
            }
            if self.last_disk.elapsed() > Duration::from_secs(180) {
                self.request_disk(false);
            }
        }
        if self.last_stats.elapsed() > Duration::from_secs(5) {
            self.request_stats(false);
        }
        if self.last_runtime.elapsed() > Duration::from_millis(900)
            && self.runtime.iter().any(|runtime| {
                matches!(
                    runtime.phase,
                    crate::data::RuntimePhase::Switching | crate::data::RuntimePhase::Stopping
                )
            })
        {
            self.request_runtime(true);
        }
        if let Some((key, due)) = self.changes.patch_due.clone()
            && Instant::now() >= due
        {
            self.changes.patch_due = None;
            if self.changes.patch_key.as_ref() == Some(&key)
                && let Some(details) = self.selected_details().cloned()
            {
                self.changes.patch_request += 1;
                self.changes.patch_loading = true;
                task::load_patch(
                    self.tx.clone(),
                    self.client.clone(),
                    self.changes.patch_request,
                    details,
                    self.changes.mode,
                    key.project.clone(),
                    key.path.clone(),
                );
            }
            dirty = true;
        }
        let build_active = self.overlays.iter().any(|overlay| {
            matches!(
                overlay,
                Overlay::Build(state)
                    if state.scan_loading || state.branches_loading || state.name.loading
            )
        });
        let active = self.activity.running()
            || self.list_loading
            || !self.snapshot_loading.is_empty()
            || self.changes.loading
            || self.changes.patch_loading
            || build_active
            || self.toast.is_some();
        self.dirty |= dirty || active;
    }
}
