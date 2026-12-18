use super::*;

impl App {
    pub fn confirm_remove_workspace(&mut self) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        let mut lines = vec![
            line(details.reference.clone(), ConfirmLineKind::Text),
            line(
                format!(
                    "remove {} project worktree{}",
                    details.projects.len(),
                    if details.projects.len() == 1 { "" } else { "s" }
                ),
                ConfirmLineKind::Warning,
            ),
            line(
                format!("branch {} is kept unless b is turned off", details.branch),
                ConfirmLineKind::Muted,
            ),
        ];
        let mut dirty = false;
        for project in details.projects.iter().take(6) {
            if project.changes > 0 {
                dirty = true;
                lines.push(line(
                    format!("{} · {} changes", project.name, project.changes),
                    ConfirmLineKind::Warning,
                ));
            } else {
                lines.push(line(
                    format!("{} · clean", project.name),
                    ConfirmLineKind::Muted,
                ));
            }
        }
        if details.projects.len() > 6 {
            lines.push(line(
                format!("and {} more", details.projects.len() - 6),
                ConfirmLineKind::Muted,
            ));
        }
        if dirty {
            lines.push(line(
                "dirty worktrees block removal unless force is on",
                ConfirmLineKind::Warning,
            ));
        }
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: "remove workspace".to_string(),
            lines,
            action: ConfirmAction::RemoveWorkspace {
                reference: details.reference,
            },
            danger: true,
            force: false,
            keep_branches: true,
            toggles: true,
        }));
        self.dirty = true;
    }

    pub fn confirm_remove_project(&mut self, project: &str) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        if details.projects.len() <= 1 {
            self.toast(
                ToastKind::Error,
                "cannot remove the last project; remove the workspace instead",
            );
            return;
        }
        let Some(entry) = details.projects.iter().find(|entry| entry.name == project) else {
            self.toast(ToastKind::Error, format!("project {project} is missing"));
            return;
        };
        let mut lines = vec![
            line(details.reference.clone(), ConfirmLineKind::Text),
            line(format!("remove {}", entry.name), ConfirmLineKind::Warning),
            line(
                format!("branch {} is kept unless b is turned off", details.branch),
                ConfirmLineKind::Muted,
            ),
        ];
        if entry.changes > 0 {
            lines.push(line(
                format!("{} changes block removal unless force is on", entry.changes),
                ConfirmLineKind::Warning,
            ));
        }
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: format!("remove {project}"),
            lines,
            action: ConfirmAction::RemoveProject {
                reference: details.reference,
                project: project.to_string(),
            },
            danger: true,
            force: false,
            keep_branches: true,
            toggles: true,
        }));
        self.dirty = true;
    }

    pub fn confirm_cancel_job(&mut self) {
        if !self.activity.running() {
            return;
        }
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: "stop job".to_string(),
            lines: vec![
                line(
                    self.activity
                        .job
                        .as_ref()
                        .map(|job| job.title.clone())
                        .unwrap_or_default(),
                    ConfirmLineKind::Text,
                ),
                line(
                    "stop this job and every process it started",
                    ConfirmLineKind::Warning,
                ),
            ],
            action: ConfirmAction::CancelJob,
            danger: true,
            force: false,
            keep_branches: false,
            toggles: false,
        }));
        self.dirty = true;
    }

    pub fn open_quit_confirm(&mut self) {
        if !self.activity.running() {
            self.quit = true;
            return;
        }
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: "quit grazing".to_string(),
            lines: vec![
                line(
                    self.activity
                        .job
                        .as_ref()
                        .map(|job| job.title.clone())
                        .unwrap_or_default(),
                    ConfirmLineKind::Text,
                ),
                line(
                    "the job will continue in the background after grazing exits",
                    ConfirmLineKind::Warning,
                ),
            ],
            action: ConfirmAction::Quit,
            danger: true,
            force: false,
            keep_branches: false,
            toggles: false,
        }));
        self.dirty = true;
    }

    pub fn apply_confirm(&mut self) {
        let Some(Overlay::Confirm(confirm)) = self.overlays.pop() else {
            return;
        };
        match confirm.action {
            ConfirmAction::RemoveWorkspace { reference } => {
                let mut args = vec![
                    "ws".to_string(),
                    "rm".to_string(),
                    reference.clone(),
                    "--yes".to_string(),
                ];
                if confirm.keep_branches {
                    args.push("--keep-branches".to_string());
                }
                if confirm.force {
                    args.push("--force".to_string());
                }
                self.launch(format!("remove {reference}"), args, None);
            }
            ConfirmAction::RemoveProject { reference, project } => {
                let mut args = vec![
                    "remove".to_string(),
                    "--workspace".to_string(),
                    reference.clone(),
                    "--project".to_string(),
                    project.clone(),
                    "--yes".to_string(),
                ];
                if confirm.keep_branches {
                    args.push("--keep-branches".to_string());
                }
                if confirm.force {
                    args.push("--force".to_string());
                }
                self.launch(format!("remove {project} from {reference}"), args, None);
            }
            ConfirmAction::Upgrade { version } => self.start_upgrade(version),
            ConfirmAction::CancelJob => self.cancel_job(),
            ConfirmAction::Quit => {
                self.quit = true;
            }
        }
    }
}
