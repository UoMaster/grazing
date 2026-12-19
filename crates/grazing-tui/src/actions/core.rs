use crate::app::{App, Focus, ToastKind, View};
use crate::build::{BuildState, BuildStep};
use crate::input::TextInput;
use crate::overlay::{Overlay, PaletteOverlay};
use crate::task::{self, JobSpec};
use std::collections::HashSet;
use std::path::Path;

impl App {
    pub fn open_build_create(&mut self) {
        let dir = self
            .selected_details()
            .map(|workspace| std::path::PathBuf::from(&workspace.source))
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default();
        let mut state = BuildState::new_create(&dir);
        let (token, dir) = state.begin_scan();
        task::scan_projects(self.tx.clone(), self.client.clone(), token, dir);
        self.overlays.push(Overlay::Build(state));
        self.dirty = true;
    }

    pub fn open_build_add(&mut self) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, self.t("Select a workspace first"));
            return;
        };
        let existing = details
            .projects
            .iter()
            .map(|project| project.name.clone())
            .collect::<HashSet<_>>();
        let dir = std::path::PathBuf::from(&details.source);
        let mut state = BuildState::new_add(&dir, details.reference.clone(), existing);
        let (token, dir) = state.begin_scan();
        task::scan_projects(self.tx.clone(), self.client.clone(), token, dir);
        self.overlays.push(Overlay::Build(state));
        self.dirty = true;
    }

    pub fn open_palette(&mut self) {
        let items = self.palette_items();
        self.overlays.push(Overlay::Palette(PaletteOverlay {
            input: TextInput::default(),
            items,
            selected: 0,
            scroll: 0,
        }));
        self.dirty = true;
    }

    pub fn goto_step(&mut self, step: BuildStep) {
        let Some(Overlay::Build(state)) = self.overlays.last_mut() else {
            return;
        };
        state.step = step;
        state.error = None;
        if step == BuildStep::Bases {
            let needs = state.selected_projects().into_iter().any(|project| {
                !state.branches.contains_key(&project.name)
                    || !state.bases.contains_key(&project.name)
            });
            let directory = state.scanned_dir.clone().unwrap_or_default();
            if needs && let Some((token, projects)) = state.begin_branches(self.lang) {
                let names = projects
                    .iter()
                    .map(|project| project.name.clone())
                    .collect::<Vec<_>>();
                task::load_branches(
                    self.tx.clone(),
                    self.client.clone(),
                    token,
                    directory,
                    names,
                );
            }
        }
        self.dirty = true;
    }

    pub fn push_command(&mut self, command: &str) {
        if command.trim().is_empty() {
            return;
        }
        if self.command_history.last().map(String::as_str) != Some(command) {
            self.command_history.push(command.to_string());
            if self.command_history.len() > 50 {
                self.command_history.remove(0);
            }
        }
        self.last_command = Some(command.to_string());
    }

    pub fn start_job(&mut self, spec: JobSpec) {
        self.job_seq = self.job_seq.max(spec.id);
        self.activity
            .start(spec.id, &spec.title, spec.detail.as_deref());
        self.job_select.insert(spec.id, spec.select_ref.clone());
        self.view = View::Activity;
        self.focus = Focus::Main;
        self.overlays.clear();
        self.dirty = true;
        task::run_job(self.tx.clone(), self.client.clone(), spec);
    }

    pub fn cancel_job(&mut self) {
        let Some(job) = self.activity.job.as_ref() else {
            return;
        };
        let Some(remote) = job.remote_id.clone() else {
            self.toast(ToastKind::Info, self.t("Job is still starting"));
            return;
        };
        match task::cancel(&self.client, &remote) {
            Ok(()) => self.toast(ToastKind::Info, self.t("Stopping job")),
            Err(error) => self.toast(ToastKind::Error, format!("{error:#}")),
        }
    }

    pub fn quit(&mut self) {
        if self.activity.running() {
            self.open_quit_confirm();
        } else {
            self.quit = true;
        }
    }

    pub fn copy_text(&mut self, text: String, label: &str) {
        if crate::clipboard::copy(&text) {
            let message = self.tr("Copied {label}", &[("label", &lower_first(label))]);
            self.toast(ToastKind::Success, message);
        } else {
            self.toast(ToastKind::Error, self.t("Clipboard unavailable"));
        }
    }

    pub fn open_path(&mut self, path: &Path, label: &str) {
        if path.as_os_str().is_empty() {
            let message = self.tr("{label} path is missing", &[("label", label)]);
            self.toast(ToastKind::Error, message);
            return;
        }
        match task::open_path(path) {
            Ok(()) => {
                let message = self.tr("Opened {label}", &[("label", &lower_first(label))]);
                self.toast(ToastKind::Info, message);
            }
            Err(error) => {
                let detail = format!("{error:#}");
                let message = self.tr(
                    "Cannot open {label}: {error}",
                    &[("label", &lower_first(label)), ("error", &detail)],
                );
                self.toast(ToastKind::Error, message);
            }
        }
    }

    pub fn status_summary(&self) -> String {
        let Some(snapshot) = self.selected_snapshot() else {
            return self.t("Inspecting…").to_string();
        };
        let summary = &snapshot.summary;
        let mut parts = Vec::new();
        if summary.conflicts > 0 {
            let count = summary.conflicts.to_string();
            if summary.conflicts == 1 {
                parts.push(self.tr("1 conflict", &[("count", &count)]));
            } else {
                parts.push(self.tr("{count} conflicts", &[("count", &count)]));
            }
        } else if summary.behind > 0 {
            parts.push(self.t("Sync").to_string());
        }
        if summary.dirty > 0 {
            let count = summary.dirty.to_string();
            parts.push(self.tr("{count} changes", &[("count", &count)]));
        }
        if summary.missing > 0 {
            let count = summary.missing.to_string();
            parts.push(self.tr("{count} missing", &[("count", &count)]));
        }
        parts.join(" · ")
    }
}

fn lower_first(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}
