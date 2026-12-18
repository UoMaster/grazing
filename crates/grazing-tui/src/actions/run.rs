use super::*;
use std::path::Path;

impl App {
    pub fn open_run(&mut self, project: Option<String>) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        if self.activity.running() {
            self.toast(ToastKind::Error, "a job is already running");
            return;
        }
        if let Some(project) = &project
            && !details.projects.iter().any(|entry| &entry.name == project)
        {
            self.toast(ToastKind::Error, format!("project {project} is missing"));
            return;
        }
        let title = project
            .as_ref()
            .map(|project| format!("run in {project}"))
            .unwrap_or_else(|| "run in all projects".to_string());
        let input = TextInput::new(self.last_command.clone().unwrap_or_default());
        self.overlays.push(Overlay::Input(InputOverlay {
            title,
            label: "command".to_string(),
            hint: if cfg!(windows) {
                "runs through cmd /C · enter run · esc cancel".to_string()
            } else {
                "runs through sh -c · enter run · esc cancel".to_string()
            },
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
            input.error = Some("enter a command".to_string());
            self.overlays.push(Overlay::Input(input));
            return;
        }
        let InputAction::Run { project } = input.action;
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        self.push_command(&command);
        let mut args = vec![
            "exec".to_string(),
            "--workspace".to_string(),
            details.reference,
            "--shell".to_string(),
        ];
        if let Some(project) = &project {
            args.extend(["--project".to_string(), project.clone()]);
        }
        args.push("--".to_string());
        args.push(command.clone());
        self.launch(format!("exec {}", input::fit(&command, 60)), args, None);
    }

    pub fn copy_workspace(&mut self) {
        let Some(details) = self.selected_details() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        let path = details.path.clone();
        self.copy_text(path, "workspace path");
    }

    pub fn copy_project(&mut self, project: &str) {
        let Some(details) = self.selected_details() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        let Some(entry) = details.projects.iter().find(|entry| entry.name == project) else {
            self.toast(ToastKind::Error, format!("project {project} is missing"));
            return;
        };
        self.copy_text(entry.worktree.clone(), "project path");
    }

    pub fn open_workspace(&mut self) {
        let Some(details) = self.selected_details() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        let path = details.path.clone();
        self.open_path(Path::new(&path), "workspace");
    }

    pub fn open_project(&mut self, project: &str) {
        let Some(details) = self.selected_details() else {
            self.toast(ToastKind::Error, "select a workspace first");
            return;
        };
        let Some(entry) = details.projects.iter().find(|entry| entry.name == project) else {
            self.toast(ToastKind::Error, format!("project {project} is missing"));
            return;
        };
        let path = entry.worktree.clone();
        self.open_path(Path::new(&path), "project");
    }
}
