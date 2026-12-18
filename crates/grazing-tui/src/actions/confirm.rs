use super::*;
use crate::overlay::{ConfirmAction, ConfirmLine, ConfirmLineKind, ConfirmOverlay};
use grazing_schema::RemovalPlan;

impl App {
    pub fn confirm_remove_workspace(&mut self) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, self.t("select a workspace first"));
            return;
        };
        self.plan_seq += 1;
        let token = self.plan_seq;
        task::load_removal_plan(
            self.tx.clone(),
            self.client.clone(),
            token,
            details.id.clone(),
            None,
        );
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: self.t("remove workspace").to_string(),
            lines: Vec::new(),
            action: ConfirmAction::RemoveWorkspace {
                reference: details.reference,
                id: details.id,
            },
            danger: true,
            force: false,
            force_branch: false,
            keep_branches: true,
            toggles: true,
            scroll: 0,
            plan: None,
            plan_loading: true,
            plan_error: None,
            plan_token: token,
            confirm_pending: false,
        }));
        self.dirty = true;
    }

    pub fn confirm_remove_project(&mut self, project: &str) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, self.t("select a workspace first"));
            return;
        };
        if details.projects.len() <= 1 {
            self.toast(
                ToastKind::Error,
                self.t("cannot remove the last project; remove the workspace instead"),
            );
            return;
        }
        if !details.projects.iter().any(|entry| entry.name == project) {
            let text = self.tr("project {project} is missing", &[("project", project)]);
            self.toast(ToastKind::Error, text);
            return;
        }
        self.plan_seq += 1;
        let token = self.plan_seq;
        task::load_removal_plan(
            self.tx.clone(),
            self.client.clone(),
            token,
            details.id.clone(),
            Some(project.to_string()),
        );
        let title = self.tr("remove {project}", &[("project", project)]);
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title,
            lines: Vec::new(),
            action: ConfirmAction::RemoveProject {
                reference: details.reference,
                id: details.id,
                project: project.to_string(),
            },
            danger: true,
            force: false,
            force_branch: false,
            keep_branches: true,
            toggles: true,
            scroll: 0,
            plan: None,
            plan_loading: true,
            plan_error: None,
            plan_token: token,
            confirm_pending: false,
        }));
        self.dirty = true;
    }

    pub fn confirm_cancel_job(&mut self) {
        if !self.activity.running() {
            return;
        }
        let title = self
            .activity
            .job
            .as_ref()
            .map(|job| job.title.clone())
            .unwrap_or_default();
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: self.t("stop job").to_string(),
            lines: vec![
                line(title, ConfirmLineKind::Text),
                line(
                    self.t("stop this job and every process it started"),
                    ConfirmLineKind::Warning,
                ),
            ],
            action: ConfirmAction::CancelJob,
            danger: true,
            force: false,
            force_branch: false,
            keep_branches: false,
            toggles: false,
            scroll: 0,
            plan: None,
            plan_loading: false,
            plan_error: None,
            plan_token: 0,
            confirm_pending: false,
        }));
        self.dirty = true;
    }

    pub fn open_quit_confirm(&mut self) {
        if !self.activity.running() {
            self.quit = true;
            return;
        }
        let title = self
            .activity
            .job
            .as_ref()
            .map(|job| job.title.clone())
            .unwrap_or_default();
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: self.t("quit grazing").to_string(),
            lines: vec![
                line(title, ConfirmLineKind::Text),
                line(
                    self.t("the job will continue in the background after grazing exits"),
                    ConfirmLineKind::Warning,
                ),
            ],
            action: ConfirmAction::Quit,
            danger: true,
            force: false,
            force_branch: false,
            keep_branches: false,
            toggles: false,
            scroll: 0,
            plan: None,
            plan_loading: false,
            plan_error: None,
            plan_token: 0,
            confirm_pending: false,
        }));
        self.dirty = true;
    }

    pub fn apply_confirm(&mut self) {
        let removal = match self.overlays.last() {
            Some(Overlay::Confirm(confirm)) => confirm.action.removal(),
            _ => return,
        };
        if removal {
            self.confirm_removal();
            return;
        }
        let Some(Overlay::Confirm(confirm)) = self.overlays.pop() else {
            return;
        };
        match confirm.action {
            ConfirmAction::Upgrade { version } => self.start_upgrade(version),
            ConfirmAction::CancelJob => self.cancel_job(),
            ConfirmAction::Quit => {
                self.quit = true;
            }
            ConfirmAction::RemoveWorkspace { .. } | ConfirmAction::RemoveProject { .. } => {}
        }
    }

    pub fn confirm_removal(&mut self) {
        let Some(Overlay::Confirm(confirm)) = self.overlays.last() else {
            return;
        };
        if confirm.plan_loading || confirm.confirm_pending {
            return;
        }
        let keep_branches = confirm.keep_branches;
        let force = confirm.force;
        let force_branch = confirm.force_branch;
        let Some(plan) = confirm.plan.clone() else {
            let message = confirm
                .plan_error
                .clone()
                .unwrap_or_else(|| self.t("removal plan is not ready").to_string());
            self.set_confirm_error(message.clone());
            self.toast(ToastKind::Error, message);
            return;
        };
        let blockers = plan.blockers(keep_branches, force, force_branch);
        if !blockers.is_empty() {
            let message = self.tr("blocked: {reason}", &[("reason", &blockers[0])]);
            self.set_confirm_error(message.clone());
            self.toast(ToastKind::Error, message);
            return;
        }
        let (id, project) = match &confirm.action {
            ConfirmAction::RemoveWorkspace { id, .. } => (id.clone(), None),
            ConfirmAction::RemoveProject { id, project, .. } => (id.clone(), Some(project.clone())),
            _ => return,
        };
        self.plan_seq += 1;
        let token = self.plan_seq;
        if let Some(Overlay::Confirm(confirm)) = self.overlays.last_mut() {
            confirm.plan_token = token;
            confirm.confirm_pending = true;
            confirm.plan_error = None;
        }
        self.dirty = true;
        task::load_removal_plan(self.tx.clone(), self.client.clone(), token, id, project);
    }

    fn set_confirm_error(&mut self, message: String) {
        if let Some(Overlay::Confirm(confirm)) = self.overlays.last_mut() {
            confirm.plan_error = Some(message);
        }
        self.dirty = true;
    }

    pub fn removal_plan_loaded(&mut self, token: u64, plan: RemovalPlan) {
        let changed_text = self.t(
            "state changed while this dialog was open; review the updated plan and confirm again",
        );
        let mut changed = false;
        let pending = match self.overlays.last_mut() {
            Some(Overlay::Confirm(confirm)) if confirm.plan_token == token => {
                let pending = confirm.confirm_pending;
                if pending && confirm.plan.as_ref() != Some(&plan) {
                    confirm.plan = Some(plan.clone());
                    confirm.plan_loading = false;
                    confirm.confirm_pending = false;
                    confirm.plan_error = Some(changed_text.to_string());
                    changed = true;
                    true
                } else if pending {
                    confirm.plan_loading = false;
                    confirm.confirm_pending = false;
                    confirm.plan_error = None;
                    true
                } else {
                    confirm.plan = Some(plan.clone());
                    confirm.plan_loading = false;
                    confirm.plan_error = None;
                    false
                }
            }
            _ => return,
        };
        if changed {
            self.toast(ToastKind::Error, changed_text);
            self.dirty = true;
            return;
        }
        if !pending {
            self.dirty = true;
            return;
        }
        let Some(Overlay::Confirm(confirm)) = self.overlays.pop() else {
            return;
        };
        let (reference, project) = match &confirm.action {
            ConfirmAction::RemoveWorkspace { reference, .. } => (reference.clone(), None),
            ConfirmAction::RemoveProject {
                reference, project, ..
            } => (reference.clone(), Some(project.clone())),
            _ => return,
        };
        let names = plan
            .projects
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let branches = if confirm.keep_branches {
            self.t("keep branches")
        } else {
            self.t("delete branches")
        };
        let mut detail = self.tr(
            "workspace {reference} · projects {projects} · {branches}",
            &[
                ("reference", &reference),
                ("projects", &names),
                ("branches", branches),
            ],
        );
        if confirm.force {
            detail.push_str(" · ");
            detail.push_str(self.t("force dirty worktrees"));
        }
        if confirm.force_branch && !confirm.keep_branches {
            detail.push_str(" · ");
            detail.push_str(self.t("force branch delete"));
        }
        let mut args = match &project {
            Some(project) => {
                let title = self.tr(
                    "remove {project} from {reference}",
                    &[("project", project), ("reference", &reference)],
                );
                let args = vec![
                    "remove".to_string(),
                    "--workspace".to_string(),
                    reference.clone(),
                    "--project".to_string(),
                    project.clone(),
                    "--yes".to_string(),
                ];
                (title, args)
            }
            None => {
                let title = self.tr("remove {reference}", &[("reference", &reference)]);
                let args = vec![
                    "ws".to_string(),
                    "rm".to_string(),
                    reference.clone(),
                    "--yes".to_string(),
                ];
                (title, args)
            }
        };
        let (title, arg_list) = &mut args;
        if confirm.keep_branches {
            arg_list.push("--keep-branches".to_string());
        }
        if confirm.force {
            arg_list.push("--force".to_string());
        }
        if confirm.force_branch {
            arg_list.push("--force-branch".to_string());
        }
        self.launch(title.clone(), Some(detail), arg_list.clone(), None);
    }

    pub fn scroll_confirm(&mut self, delta: isize) {
        let (lines, toggles, scroll) = match self.overlays.last() {
            Some(Overlay::Confirm(confirm)) => (
                crate::ui::overlay::confirm::display_lines(self, confirm).len(),
                confirm.toggles,
                confirm.scroll,
            ),
            _ => return,
        };
        let toggle_rows = if toggles { 3u16 } else { 0 };
        let area_height = self.screen.1.max(10);
        let height = (lines as u16 + toggle_rows + 6).clamp(9, area_height.saturating_sub(2));
        let inner_height = height.saturating_sub(2);
        let reserved = 1 + toggle_rows + if toggle_rows > 0 { 1 } else { 0 };
        let body_height = inner_height.saturating_sub(reserved).max(1) as usize;
        let max_scroll = lines.saturating_sub(body_height);
        let current = scroll.min(max_scroll);
        let next = if delta >= 0 {
            current.saturating_add(delta as usize)
        } else {
            current.saturating_sub((-delta) as usize)
        };
        if let Some(Overlay::Confirm(confirm)) = self.overlays.last_mut() {
            confirm.scroll = next.min(max_scroll);
        }
        self.dirty = true;
    }

    pub fn removal_plan_failed(&mut self, token: u64, error: &str) {
        let text = self.tr("cannot load removal plan: {error}", &[("error", error)]);
        let pending = match self.overlays.last_mut() {
            Some(Overlay::Confirm(confirm)) if confirm.plan_token == token => {
                let pending = confirm.confirm_pending;
                confirm.plan_loading = false;
                confirm.confirm_pending = false;
                confirm.plan_error = Some(text.clone());
                pending
            }
            _ => return,
        };
        if pending {
            self.toast(ToastKind::Error, text);
        }
        self.dirty = true;
    }
}

fn line(text: impl Into<String>, kind: ConfirmLineKind) -> ConfirmLine {
    ConfirmLine {
        text: text.into(),
        kind,
    }
}
