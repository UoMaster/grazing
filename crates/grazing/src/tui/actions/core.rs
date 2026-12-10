use crate::tui::app::{App, Focus, ToastKind, View};
use crate::tui::build::{BuildState, BuildStep};
use crate::tui::input::TextInput;
use crate::tui::overlay::{Overlay, PaletteOverlay};
use crate::tui::task::{self, JobSpec};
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
        task::scan_projects(self.tx.clone(), token, dir);
        self.overlays.push(Overlay::Build(state));
        self.dirty = true;
    }

    pub fn open_build_add(&mut self) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, "select a workspace first");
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
        task::scan_projects(self.tx.clone(), token, dir);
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
            if needs && let Some((token, projects)) = state.begin_branches() {
                task::load_branches(self.tx.clone(), token, projects);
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
        self.activity.start(spec.id, &spec.title);
        self.view = View::Activity;
        self.focus = Focus::Main;
        self.overlays.clear();
        self.dirty = true;
        task::run_job(self.tx.clone(), spec);
    }

    pub fn cancel_job(&mut self) {
        if let Some(pid) = self.activity.job.as_ref().and_then(|job| job.pid) {
            task::cancel(pid);
            self.toast(ToastKind::Info, "stopping job");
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
            self.toast(ToastKind::Success, format!("copied {label}"));
        } else {
            self.toast(ToastKind::Error, "clipboard unavailable");
        }
    }

    pub fn open_path(&mut self, path: &Path, label: &str) {
        if path.as_os_str().is_empty() {
            self.toast(ToastKind::Error, format!("{label} path is missing"));
            return;
        }
        match task::open_path(path) {
            Ok(()) => self.toast(ToastKind::Info, format!("opened {label}")),
            Err(error) => self.toast(ToastKind::Error, format!("{error:#}")),
        }
    }

    pub fn status_summary(&self) -> String {
        let Some(snapshot) = self.selected_snapshot() else {
            return "inspecting…".to_string();
        };
        let summary = &snapshot.summary;
        let mut parts = Vec::new();
        if summary.dirty > 0 {
            parts.push(format!("{} dirty", summary.dirty));
        }
        if summary.conflicts > 0 {
            parts.push(format!("{} conflict", summary.conflicts));
        }
        if summary.ahead > 0 {
            parts.push(format!("↑{}", summary.ahead));
        }
        if summary.behind > 0 {
            parts.push(format!("↓{}", summary.behind));
        }
        if summary.unpushed > 0 {
            parts.push(format!("{} unpushed", summary.unpushed));
        }
        if summary.missing > 0 {
            parts.push(format!("{} missing", summary.missing));
        }
        if parts.is_empty() {
            parts.join("")
        } else {
            parts.join(" · ")
        }
    }
}
