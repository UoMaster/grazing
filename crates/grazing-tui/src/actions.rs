mod agents;
mod build;
mod confirm;
mod core;
mod run;
mod theme;

use crate::app::{App, Command, Focus, ToastKind, View};
use crate::build::{BuildMode, BuildStep};
use crate::input::{self, TextInput};
use crate::overlay::{
    ConfirmAction, ConfirmLine, ConfirmLineKind, ConfirmOverlay, ContextItem, ContextOverlay,
    HelpOverlay, InputAction, InputOverlay, Overlay, PaletteItem, PickerKind, PickerOverlay,
};
use crate::task;

impl App {
    pub fn execute(&mut self, command: Command) {
        match command {
            Command::NewWorkspace => self.open_build_create(),
            Command::AddProject => self.open_build_add(),
            Command::AgentTools => self.attach_selected_workspace(),
            Command::RemoveWorkspace => self.confirm_remove_workspace(),
            Command::RemoveProject(project) => self.confirm_remove_project(&project),
            Command::SyncWorkspace => self.confirm_sync(None),
            Command::SyncProject(project) => self.confirm_sync(Some(project)),
            Command::SyncContinue => self.sync_continue(),
            Command::SyncAbort => self.confirm_sync_abort(),
            Command::ShipWorkspace => self.open_ship(),
            Command::CheckWorkspace => self.check_workspace(),
            Command::LandWorkspace => self.confirm_land(),
            Command::Run => self.open_run(None),
            Command::RunInProject(project) => self.open_run(Some(project)),
            Command::OpenChanges(project) => self.open_changes(project),
            Command::OpenOverview => self.switch_view(View::Overview),
            Command::OpenActivity => self.switch_view(View::Activity),
            Command::Refresh => self.refresh(),
            Command::Upgrade => self.open_upgrade(),
            Command::CopyWorkspacePath => self.copy_workspace(),
            Command::CopyProjectPath(project) => self.copy_project(&project),
            Command::OpenWorkspacePath => self.open_workspace(),
            Command::OpenProjectPath(project) => self.open_project(&project),
            Command::Help => self.open_help(),
            Command::Palette => self.open_palette(),
            Command::Theme => self.open_theme(),
            Command::Quit => self.quit(),
            Command::SelectWorkspace(id) => {
                self.view = View::Overview;
                self.set_workspace(&id);
                self.focus = Focus::Main;
                self.dirty = true;
            }
            Command::SelectProject { workspace, project } => {
                self.view = View::Overview;
                self.set_workspace(&workspace);
                self.select_project(&project);
                self.dirty = true;
            }
            Command::SetDiffMode(mode) => {
                self.changes.mode = mode;
                self.view = View::Changes;
                self.focus = Focus::Main;
                self.request_diff(true);
                self.dirty = true;
            }
            Command::CancelJob => self.confirm_cancel_job(),
        }
    }

    pub fn launch(&mut self, title: String, args: Vec<String>, select_ref: Option<String>) -> bool {
        if self.activity.running() {
            self.toast(ToastKind::Error, "a job is already running");
            return false;
        }
        self.job_seq += 1;
        let id = self.job_seq;
        let workspace = if args.first().map(String::as_str) == Some("upgrade") {
            None
        } else {
            self.selected.clone()
        };
        self.start_job(task::JobSpec {
            id,
            workspace,
            title,
            args,
            select_ref,
        });
        true
    }

    pub(crate) fn palette_items(&self) -> Vec<PaletteItem> {
        let mut items = vec![
            item("new workspace", "n", Command::NewWorkspace),
            item("add project", "a", Command::AddProject),
            item("attach to agent tool", "", Command::AgentTools),
            item("sync workspace", "s", Command::SyncWorkspace),
            item("continue sync", "", Command::SyncContinue),
            item("abort sync", "", Command::SyncAbort),
            item("ship workspace", "S", Command::ShipWorkspace),
            item("check pull requests", "C", Command::CheckWorkspace),
            item("land pull requests", "L", Command::LandWorkspace),
            item("run command", "x", Command::Run),
            item("changes", "d", Command::OpenChanges(None)),
            item("overview", "1", Command::OpenOverview),
            item("activity", "3", Command::OpenActivity),
            item("refresh", "r", Command::Refresh),
            item("upgrade", "u", Command::Upgrade),
            item("copy workspace path", "y", Command::CopyWorkspacePath),
            item("open workspace path", "o", Command::OpenWorkspacePath),
            item("remove workspace", "X", Command::RemoveWorkspace),
            item("keys", "?", Command::Help),
            item("theme", "t", Command::Theme),
            item("quit", "q", Command::Quit),
        ];
        for workspace in &self.workspaces {
            items.push(PaletteItem {
                label: format!("space  {}", workspace.reference),
                hint: format!(
                    "{} project{}",
                    workspace.projects.len(),
                    if workspace.projects.len() == 1 {
                        ""
                    } else {
                        "s"
                    }
                ),
                command: Command::SelectWorkspace(workspace.id.clone()),
            });
        }
        for workspace in &self.workspaces {
            for project in &workspace.projects {
                items.push(PaletteItem {
                    label: format!("project  {} · {}", project.name, workspace.reference),
                    hint: project
                        .branch
                        .clone()
                        .unwrap_or_else(|| workspace.branch.clone()),
                    command: Command::SelectProject {
                        workspace: workspace.id.clone(),
                        project: project.name.clone(),
                    },
                });
            }
        }
        items
    }

    pub fn open_help(&mut self) {
        self.overlays.push(Overlay::Help(HelpOverlay::default()));
        self.dirty = true;
    }

    fn workspace_menu(&mut self, anchor: Option<(u16, u16)>) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        let items = vec![
            context("overview", "1", Command::OpenOverview),
            context("changes", "d", Command::OpenChanges(None)),
            context("activity", "3", Command::OpenActivity),
            context("sync workspace", "s", Command::SyncWorkspace),
            context("ship workspace", "S", Command::ShipWorkspace),
            context("check pull requests", "C", Command::CheckWorkspace),
            context("land pull requests", "L", Command::LandWorkspace),
            context("run command", "x", Command::Run),
            context("add project", "a", Command::AddProject),
            context("attach to agent tool", "", Command::AgentTools),
            context("copy path", "y", Command::CopyWorkspacePath),
            context("open path", "o", Command::OpenWorkspacePath),
            context("remove workspace", "X", Command::RemoveWorkspace),
            context("refresh", "r", Command::Refresh),
        ];
        self.overlays.push(Overlay::Context(ContextOverlay {
            title: details.reference,
            items,
            selected: 0,
            anchor,
        }));
        self.dirty = true;
    }

    pub fn open_context(&mut self, project: Option<String>, anchor: Option<(u16, u16)>) {
        match project {
            Some(project) => self.project_menu(project, anchor),
            None => self.workspace_menu(anchor),
        }
    }

    fn project_menu(&mut self, project: String, anchor: Option<(u16, u16)>) {
        let Some(details) = self.selected_details().cloned() else {
            return;
        };
        if !details.projects.iter().any(|entry| entry.name == project) {
            self.toast(ToastKind::Error, format!("project {project} is missing"));
            return;
        }
        let title = format!("{} · {project}", details.reference);
        let items = vec![
            context(
                "open overview",
                "↵",
                Command::SelectProject {
                    workspace: details.id.clone(),
                    project: project.clone(),
                },
            ),
            context(
                "diff this project",
                "d",
                Command::OpenChanges(Some(project.clone())),
            ),
            context(
                "sync this project",
                "s",
                Command::SyncProject(project.clone()),
            ),
            context(
                "run in this project",
                "x",
                Command::RunInProject(project.clone()),
            ),
            context(
                "copy project path",
                "y",
                Command::CopyProjectPath(project.clone()),
            ),
            context(
                "open project path",
                "o",
                Command::OpenProjectPath(project.clone()),
            ),
            context(
                "remove project",
                "X",
                Command::RemoveProject(project.clone()),
            ),
            context("add project", "a", Command::AddProject),
        ];
        self.overlays.push(Overlay::Context(ContextOverlay {
            title,
            items,
            selected: 0,
            anchor,
        }));
        self.dirty = true;
    }

    pub fn open_changes(&mut self, project: Option<String>) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        if details.projects.is_empty() {
            self.toast(ToastKind::Error, "this workspace has no projects");
            return;
        }
        if let Some(project) = &project
            && !details.projects.iter().any(|entry| &entry.name == project)
        {
            self.toast(ToastKind::Error, format!("project {project} is missing"));
            return;
        }
        if self.changes.project != project {
            self.changes.selected = 0;
            self.changes.scroll = 0;
            self.changes.patch_scroll = 0;
            self.changes.patch_focus = false;
        }
        self.changes.project = project;
        self.view = View::Changes;
        self.focus = Focus::Main;
        if self.changes.snapshot.is_none() {
            self.request_diff(false);
        } else {
            self.changes.clamp();
            self.changes.prepare_patch();
        }
        self.dirty = true;
    }
}

fn item(label: &str, hint: &str, command: Command) -> PaletteItem {
    PaletteItem {
        label: label.to_string(),
        hint: hint.to_string(),
        command,
    }
}

fn context(label: &str, hint: &str, command: Command) -> ContextItem {
    ContextItem {
        label: label.to_string(),
        hint: hint.to_string(),
        command,
    }
}

fn line(text: impl Into<String>, kind: ConfirmLineKind) -> ConfirmLine {
    ConfirmLine {
        text: text.into(),
        kind,
    }
}
