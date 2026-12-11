use super::*;

impl App {
    pub fn confirm_sync(&mut self, project: Option<String>) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        if self.activity.running() {
            self.toast(ToastKind::Error, "a job is already running");
            return;
        }
        let scope = project
            .as_ref()
            .map(|project| format!("project {project}"))
            .unwrap_or_else(|| "every project".to_string());
        let mut lines = vec![
            line(details.reference.clone(), ConfirmLineKind::Text),
            line(
                format!("fetch remotes, then rebase {scope} onto its recorded base"),
                ConfirmLineKind::Muted,
            ),
        ];
        if let Some(snapshot) = self.selected_snapshot() {
            lines.push(line(
                format!(
                    "{} projects · {} behind · {} dirty · {} unpushed",
                    snapshot.summary.projects,
                    snapshot.summary.behind,
                    snapshot.summary.dirty,
                    snapshot.summary.unpushed
                ),
                ConfirmLineKind::Muted,
            ));
            if snapshot.summary.dirty > 0 {
                lines.push(line(
                    "dirty projects are blocked unless autostash is on",
                    ConfirmLineKind::Warning,
                ));
            }
        }
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: project
                .as_ref()
                .map(|project| format!("sync {project}"))
                .unwrap_or_else(|| "sync workspace".to_string()),
            lines,
            action: ConfirmAction::Sync {
                workspace: details.id,
                project,
            },
            danger: false,
            force: false,
            keep_branches: false,
            autostash: false,
            toggles: false,
            sync_toggle: true,
        }));
        self.dirty = true;
    }

    pub fn sync_continue(&mut self) {
        let Some(record) = self.selected_record().cloned() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        self.launch(
            format!("continue sync {}", record.reference()),
            vec![
                "sync".to_string(),
                "--workspace".to_string(),
                record.reference(),
                "--continue".to_string(),
            ],
            Some(record.reference()),
        );
    }

    pub fn confirm_sync_abort(&mut self) {
        let Some(record) = self.selected_record().cloned() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: "abort sync".to_string(),
            lines: vec![
                line(record.reference(), ConfirmLineKind::Text),
                line(
                    "discard every paused rebase or merge in this workspace",
                    ConfirmLineKind::Warning,
                ),
            ],
            action: ConfirmAction::SyncAbort {
                workspace: record.id.clone(),
            },
            danger: true,
            force: false,
            keep_branches: false,
            autostash: false,
            toggles: false,
            sync_toggle: false,
        }));
        self.dirty = true;
    }

    pub fn confirm_land(&mut self) {
        let Some(record) = self.selected_record().cloned() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        if self.activity.running() {
            self.toast(ToastKind::Error, "a job is already running");
            return;
        }
        let mut lines = vec![
            line(record.reference(), ConfirmLineKind::Text),
            line(
                "wait for checks, then merge every ready pull request",
                ConfirmLineKind::Muted,
            ),
        ];
        if let Some(intent) = &record.intent {
            lines.push(line(intent.clone(), ConfirmLineKind::Muted));
        }
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: "land pull requests".to_string(),
            lines,
            action: ConfirmAction::Land {
                workspace: record.id.clone(),
            },
            danger: false,
            force: false,
            keep_branches: false,
            autostash: false,
            toggles: false,
            sync_toggle: false,
        }));
        self.dirty = true;
    }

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
            autostash: false,
            toggles: true,
            sync_toggle: false,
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
            autostash: false,
            toggles: true,
            sync_toggle: false,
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
            autostash: false,
            toggles: false,
            sync_toggle: false,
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
                    "the running job will be stopped when grazing exits",
                    ConfirmLineKind::Warning,
                ),
            ],
            action: ConfirmAction::Quit,
            danger: true,
            force: false,
            keep_branches: false,
            autostash: false,
            toggles: false,
            sync_toggle: false,
        }));
        self.dirty = true;
    }

    pub fn apply_confirm(&mut self) {
        let Some(Overlay::Confirm(confirm)) = self.overlays.pop() else {
            return;
        };
        match confirm.action {
            ConfirmAction::Sync { workspace, project } => {
                let Some(record) = self
                    .registry
                    .workspaces
                    .iter()
                    .find(|record| record.id == workspace)
                    .cloned()
                else {
                    self.toast(ToastKind::Error, "workspace is missing");
                    return;
                };
                let mut args = vec![
                    "sync".to_string(),
                    "--workspace".to_string(),
                    record.reference(),
                ];
                if let Some(project) = &project {
                    args.extend(["--project".to_string(), project.clone()]);
                }
                if confirm.autostash {
                    args.push("--autostash".to_string());
                }
                let scope = project
                    .map(|project| format!(" {project}"))
                    .unwrap_or_default();
                self.launch(format!("sync {}{scope}", record.reference()), args, None);
            }
            ConfirmAction::SyncAbort { workspace } => {
                let Some(record) = self
                    .registry
                    .workspaces
                    .iter()
                    .find(|record| record.id == workspace)
                    .cloned()
                else {
                    self.toast(ToastKind::Error, "workspace is missing");
                    return;
                };
                self.launch(
                    format!("abort sync {}", record.reference()),
                    vec![
                        "sync".to_string(),
                        "--workspace".to_string(),
                        record.reference(),
                        "--abort".to_string(),
                    ],
                    None,
                );
            }
            ConfirmAction::Land { workspace } => {
                let Some(record) = self
                    .registry
                    .workspaces
                    .iter()
                    .find(|record| record.id == workspace)
                    .cloned()
                else {
                    self.toast(ToastKind::Error, "workspace is missing");
                    return;
                };
                self.launch(
                    format!("land {}", record.reference()),
                    vec![
                        "land".to_string(),
                        "--workspace".to_string(),
                        record.reference(),
                        "--wait".to_string(),
                        "--yes".to_string(),
                    ],
                    Some(record.reference()),
                );
            }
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
            ConfirmAction::CancelJob => self.cancel_job(),
            ConfirmAction::Quit => {
                self.cancel_job();
                self.quit = true;
            }
        }
    }
}
