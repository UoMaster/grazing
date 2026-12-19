use super::*;
use std::path::Path;

impl App {
    pub fn open_run(&mut self, project: Option<String>) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, self.t("Select a workspace first"));
            return;
        };
        if self.activity.running() {
            self.toast(ToastKind::Error, self.t("A job is already running"));
            return;
        }
        if let Some(project) = &project
            && !details.projects.iter().any(|entry| &entry.name == project)
        {
            let text = self.tr("Project {project} is missing", &[("project", project)]);
            self.toast(ToastKind::Error, text);
            return;
        }
        let title = match &project {
            Some(project) => self.tr("Run in {project}", &[("project", project)]),
            None => self.t("Run in all projects").to_string(),
        };
        let mut detail = Vec::new();
        match &project {
            Some(project) => {
                detail.push(self.tr("Runs in project: {project}", &[("project", project)]))
            }
            None => {
                let names = details
                    .projects
                    .iter()
                    .map(|entry| entry.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                let count = details.projects.len().to_string();
                if names.is_empty() {
                    detail.push(self.t("Runs in all projects").to_string());
                } else {
                    detail.push(self.tr(
                        "Runs in all {count} projects: {projects}",
                        &[("count", &count), ("projects", &names)],
                    ));
                }
            }
        }
        detail.push(self.tr(
            "Workspace: {reference}",
            &[("reference", &details.reference)],
        ));
        let input = TextInput::new(self.last_command.clone().unwrap_or_default());
        self.overlays.push(Overlay::Input(InputOverlay {
            title,
            label: self.t("Command").to_string(),
            hint: if cfg!(windows) {
                self.t("Runs through cmd /C · enter Run · esc Cancel")
                    .to_string()
            } else {
                self.t("Runs through sh -c · enter Run · esc Cancel")
                    .to_string()
            },
            detail,
            input,
            action: InputAction::Run { project },
            error: None,
            history_index: None,
        }));
        self.dirty = true;
    }

    pub fn submit_input(&mut self) {
        let Some(Overlay::Input(mut input)) = self.overlays.pop() else {
            return;
        };
        let command = input.input.value.trim().to_string();
        if command.is_empty() {
            input.error = Some(self.t("Enter a command").to_string());
            self.overlays.push(Overlay::Input(input));
            return;
        }
        let InputAction::Run { project } = input.action;
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, self.t("Select a workspace first"));
            return;
        };
        self.push_command(&command);
        let mut args = vec![
            "exec".to_string(),
            "--workspace".to_string(),
            details.id.clone(),
            "--shell".to_string(),
        ];
        if let Some(project) = &project {
            args.extend(["--project".to_string(), project.clone()]);
        }
        args.push("--".to_string());
        args.push(command.clone());
        let fitted = input::fit(&command, 60);
        let title = self.tr("Exec {command}", &[("command", &fitted)]);
        let detail = if input.detail.is_empty() {
            None
        } else {
            Some(input.detail.join(" · "))
        };
        self.launch(title, detail, args, None);
    }

    pub fn fetch_workspace(&mut self) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, self.t("Select a workspace first"));
            return;
        };
        let title = self.tr("Fetch {reference}", &[("reference", &details.reference)]);
        let detail = self.tr(
            "Fetch remotes for {reference} and refresh status",
            &[("reference", &details.reference)],
        );
        let args = vec![
            "status".to_string(),
            details.id.clone(),
            "--fetch".to_string(),
        ];
        self.launch(title, Some(detail), args, None);
    }

    pub fn copy_workspace(&mut self) {
        let Some(details) = self.selected_details() else {
            self.toast(ToastKind::Error, self.t("Select a workspace first"));
            return;
        };
        let path = details.path.clone();
        let label = self.t("Workspace path").to_string();
        self.copy_text(path, &label);
    }

    pub fn copy_project(&mut self, project: &str) {
        let Some(details) = self.selected_details() else {
            self.toast(ToastKind::Error, self.t("Select a workspace first"));
            return;
        };
        let Some(entry) = details.projects.iter().find(|entry| entry.name == project) else {
            let text = self.tr("Project {project} is missing", &[("project", project)]);
            self.toast(ToastKind::Error, text);
            return;
        };
        let path = entry.worktree.clone();
        let label = self.t("Project path").to_string();
        self.copy_text(path, &label);
    }

    pub fn open_workspace(&mut self) {
        let Some(details) = self.selected_details() else {
            self.toast(ToastKind::Error, self.t("Select a workspace first"));
            return;
        };
        let path = details.path.clone();
        let label = self.t("Workspace").to_string();
        self.open_path(Path::new(&path), &label);
    }

    pub fn open_project(&mut self, project: &str) {
        let Some(details) = self.selected_details() else {
            self.toast(ToastKind::Error, self.t("Select a workspace first"));
            return;
        };
        let Some(entry) = details.projects.iter().find(|entry| entry.name == project) else {
            let text = self.tr("Project {project} is missing", &[("project", project)]);
            self.toast(ToastKind::Error, text);
            return;
        };
        let path = entry.worktree.clone();
        let label = self.t("Project").to_string();
        self.open_path(Path::new(&path), &label);
    }
}
