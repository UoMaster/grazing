mod agents;
mod build;
mod confirm;
mod core;
mod run;
mod settings;
mod theme;

use crate::app::{App, Command, Focus, ToastKind, View};
use crate::build::{BuildMode, BuildStep};
use crate::input::{self, TextInput};
use crate::overlay::{
    ContextItem, ContextOverlay, HelpOverlay, InputAction, InputOverlay, Overlay, PaletteItem,
    PickerKind, PickerOverlay,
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
            Command::Settings => self.open_settings(),
            Command::Fetch => self.fetch_workspace(),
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

    pub fn launch(
        &mut self,
        title: String,
        detail: Option<String>,
        args: Vec<String>,
        select_ref: Option<String>,
    ) -> bool {
        if self.activity.running() {
            self.toast(ToastKind::Error, self.t("a job is already running"));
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
            detail,
            args,
            select_ref,
        });
        true
    }

    pub(crate) fn palette_items(&self) -> Vec<PaletteItem> {
        let mut items = vec![
            item(self.t("new workspace"), "n", Command::NewWorkspace),
            item(self.t("add project"), "a", Command::AddProject),
            item(self.t("attach to agent tool"), "", Command::AgentTools),
            item(self.t("run command"), "x", Command::Run),
            item(self.t("changes"), "d", Command::OpenChanges(None)),
            item(self.t("overview"), "1", Command::OpenOverview),
            item(self.t("activity"), "3", Command::OpenActivity),
            item(self.t("refresh"), "r", Command::Refresh),
            item(self.t("fetch remotes"), "F", Command::Fetch),
            item(self.t("upgrade"), "u", Command::Upgrade),
            item(
                self.t("copy workspace path"),
                "y",
                Command::CopyWorkspacePath,
            ),
            item(
                self.t("open workspace path"),
                "o",
                Command::OpenWorkspacePath,
            ),
            item(self.t("remove workspace"), "X", Command::RemoveWorkspace),
            item(self.t("keys"), "?", Command::Help),
            item(self.t("theme"), "t", Command::Theme),
            item(self.t("settings"), "s", Command::Settings),
            item(self.t("quit"), "q", Command::Quit),
        ];
        for workspace in &self.workspaces {
            let count = workspace.projects.len().to_string();
            items.push(PaletteItem {
                label: self.tr("space  {reference}", &[("reference", &workspace.reference)]),
                hint: if workspace.projects.len() == 1 {
                    self.tr("1 project", &[("count", &count)])
                } else {
                    self.tr("{count} projects", &[("count", &count)])
                },
                command: Command::SelectWorkspace(workspace.id.clone()),
            });
        }
        for workspace in &self.workspaces {
            for project in &workspace.projects {
                items.push(PaletteItem {
                    label: self.tr(
                        "project  {project} · {workspace}",
                        &[
                            ("project", &project.name),
                            ("workspace", &workspace.reference),
                        ],
                    ),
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
            self.toast(ToastKind::Error, self.t("select a workspace first"));
            return;
        };
        let items = vec![
            context(self.t("overview"), "1", Command::OpenOverview),
            context(self.t("changes"), "d", Command::OpenChanges(None)),
            context(self.t("activity"), "3", Command::OpenActivity),
            context(self.t("run command"), "x", Command::Run),
            context(self.t("add project"), "a", Command::AddProject),
            context(self.t("attach to agent tool"), "", Command::AgentTools),
            context(self.t("copy path"), "y", Command::CopyWorkspacePath),
            context(self.t("open path"), "o", Command::OpenWorkspacePath),
            context(self.t("remove workspace"), "X", Command::RemoveWorkspace),
            context(self.t("refresh"), "r", Command::Refresh),
            context(self.t("fetch remotes"), "F", Command::Fetch),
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
            let text = self.tr("project {project} is missing", &[("project", &project)]);
            self.toast(ToastKind::Error, text);
            return;
        }
        let title = format!("{} · {project}", details.reference);
        let items = vec![
            context(
                self.t("open overview"),
                "↵",
                Command::SelectProject {
                    workspace: details.id.clone(),
                    project: project.clone(),
                },
            ),
            context(
                self.t("diff this project"),
                "d",
                Command::OpenChanges(Some(project.clone())),
            ),
            context(
                self.t("run in this project"),
                "x",
                Command::RunInProject(project.clone()),
            ),
            context(
                self.t("copy project path"),
                "y",
                Command::CopyProjectPath(project.clone()),
            ),
            context(
                self.t("open project path"),
                "o",
                Command::OpenProjectPath(project.clone()),
            ),
            context(
                self.t("remove project"),
                "X",
                Command::RemoveProject(project.clone()),
            ),
            context(self.t("add project"), "a", Command::AddProject),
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
            self.toast(ToastKind::Error, self.t("select a workspace first"));
            return;
        };
        if details.projects.is_empty() {
            self.toast(ToastKind::Error, self.t("this workspace has no projects"));
            return;
        }
        if let Some(project) = &project
            && !details.projects.iter().any(|entry| &entry.name == project)
        {
            let text = self.tr("project {project} is missing", &[("project", project)]);
            self.toast(ToastKind::Error, text);
            return;
        }
        if self.changes.project != project {
            self.changes.cursor = 0;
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
            self.changes.rebuild();
            self.changes.prepare_patch();
            self.refresh_diff();
        }
        self.dirty = true;
    }
}

fn item(label: impl Into<String>, hint: impl Into<String>, command: Command) -> PaletteItem {
    PaletteItem {
        label: label.into(),
        hint: hint.into(),
        command,
    }
}

fn context(label: impl Into<String>, hint: impl Into<String>, command: Command) -> ContextItem {
    ContextItem {
        label: label.into(),
        hint: hint.into(),
        command,
    }
}
