use super::*;
use crate::input;
use crate::overlay::{
    ConfirmAction, ConfirmLine, ConfirmLineKind, ConfirmOverlay, Overlay, RuntimeOverlay,
    RuntimeParamField, RuntimeParamsOverlay,
};
use crate::task;
use crossterm::event::KeyEvent;
use grazing_schema::{RuntimeLogEvent, RuntimePhase, RuntimeProjectStatus, RuntimeWorkspaceParams};
use std::collections::BTreeMap;

impl App {
    pub fn request_runtime(&mut self, force: bool) {
        if self.runtime_loading {
            return;
        }
        if !force && self.runtime_loaded && self.runtime_error.is_none() {
            return;
        }
        self.runtime_loading = true;
        self.last_runtime = Instant::now();
        self.dirty = true;
        task::load_runtime(self.tx.clone(), self.client.clone());
    }

    pub fn runtime_for_workspace(&self, workspace_id: &str) -> Option<&RuntimeProjectStatus> {
        self.runtime
            .iter()
            .find(|runtime| runtime.workspace_ids.iter().any(|id| id == workspace_id))
    }

    pub fn selected_runtime(&self) -> Option<&RuntimeProjectStatus> {
        let id = self.selected.as_deref()?;
        self.runtime_for_workspace(id)
    }

    pub fn runtime_active_for(&self, workspace_id: &str) -> bool {
        self.runtime.iter().any(|runtime| {
            runtime
                .active
                .as_ref()
                .is_some_and(|active| active.workspace_id == workspace_id)
        })
    }

    pub fn runtime_source_for(&self, workspace_id: &str) -> Option<String> {
        self.runtime_for_workspace(workspace_id)
            .map(|runtime| runtime.source.clone())
    }

    pub fn request_runtime_logs(&mut self, force: bool) {
        let Some(workspace_id) = self.selected.clone() else {
            return;
        };
        let Some(source) = self.runtime_source_for(&workspace_id) else {
            return;
        };
        if !force && self.runtime_log_loading.contains(&source) {
            return;
        }
        if !force && self.runtime_logs.contains_key(&source) {
            return;
        }
        if self.runtime_log_loading.contains(&source) {
            return;
        }
        self.runtime_log_loading.insert(source.clone());
        self.dirty = true;
        task::load_runtime_logs(self.tx.clone(), self.client.clone(), workspace_id, source);
    }

    pub fn open_runtime_overlay(&mut self) {
        self.overlays
            .push(Overlay::Runtime(RuntimeOverlay::default()));
        if !self.runtime_loaded {
            self.request_runtime(false);
        }
        self.request_runtime_logs(true);
        self.dirty = true;
    }

    pub fn open_runtime_params(&mut self) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, self.t("Select a workspace first"));
            return;
        };
        if self.runtime_loading {
            self.toast(ToastKind::Info, self.t("Loading runtime…"));
            return;
        }
        if !self.runtime_loaded {
            self.request_runtime(true);
            self.toast(ToastKind::Info, self.t("Loading runtime…"));
            return;
        }
        let Some(runtime) = self.runtime_for_workspace(&details.id).cloned() else {
            self.toast(
                ToastKind::Error,
                self.t("No runtime configured · add .grazing/runtime.toml"),
            );
            return;
        };
        if !runtime.configured {
            let message = match &runtime.config_error {
                Some(error) => self.tr("Invalid runtime config · {error}", &[("error", error)]),
                None => self
                    .t("No runtime configured · add .grazing/runtime.toml")
                    .to_string(),
            };
            self.toast(ToastKind::Error, message);
            return;
        }
        if matches!(
            runtime.phase,
            RuntimePhase::Switching | RuntimePhase::Stopping
        ) {
            self.toast(ToastKind::Error, self.t("Runtime is busy"));
            return;
        }
        let values = runtime
            .workspaces
            .iter()
            .find(|workspace| workspace.workspace_id == details.id)
            .map(|workspace| workspace.params.clone())
            .unwrap_or_default();
        let fields: Vec<RuntimeParamField> = runtime
            .params
            .iter()
            .map(|param| {
                let value = values
                    .get(&param.name)
                    .cloned()
                    .unwrap_or_else(|| param.default_value().to_string());
                RuntimeParamField {
                    name: param.name.clone(),
                    label: param.display_label().to_string(),
                    input: TextInput::new(value),
                }
            })
            .collect();
        if fields.is_empty() {
            self.start_runtime_activation(details.id.clone(), BTreeMap::new());
            return;
        }
        self.overlays
            .push(Overlay::RuntimeParams(RuntimeParamsOverlay {
                workspace_id: details.id.clone(),
                reference: details.reference.clone(),
                fields,
                selected: 0,
                submitting: false,
                error: None,
            }));
        self.dirty = true;
    }

    pub fn start_runtime_activation(
        &mut self,
        workspace_id: String,
        params: BTreeMap<String, String>,
    ) {
        task::activate_runtime(self.tx.clone(), self.client.clone(), workspace_id, params);
        self.dirty = true;
    }

    pub fn submit_runtime_params(&mut self) {
        let Some(Overlay::RuntimeParams(state)) = self.overlays.last_mut() else {
            return;
        };
        if state.submitting {
            return;
        }
        state.submitting = true;
        state.error = None;
        let workspace_id = state.workspace_id.clone();
        let params = state.values();
        self.dirty = true;
        task::activate_runtime(self.tx.clone(), self.client.clone(), workspace_id, params);
    }

    pub fn runtime_params_move(&mut self, delta: isize) {
        if let Some(Overlay::RuntimeParams(state)) = self.overlays.last_mut() {
            state.move_field(delta);
        }
        self.dirty = true;
    }

    pub fn runtime_params_edit(&mut self, key: KeyEvent) {
        if let Some(Overlay::RuntimeParams(state)) = self.overlays.last_mut() {
            let index = state.selected.min(state.fields.len().saturating_sub(1));
            if let Some(field) = state.fields.get_mut(index)
                && input::edit(&mut field.input, key.code, key.modifiers)
            {
                state.error = None;
            }
        }
        self.dirty = true;
    }

    pub fn runtime_overlay_scroll(&mut self, delta: isize) {
        if let Some(Overlay::Runtime(state)) = self.overlays.last_mut() {
            state.scroll(delta);
        }
        self.dirty = true;
    }

    pub fn runtime_overlay_jump(&mut self, bottom: bool) {
        if let Some(Overlay::Runtime(state)) = self.overlays.last_mut() {
            if bottom {
                state.scroll_from_bottom = 0;
                state.follow = true;
            } else {
                state.scroll_from_bottom = usize::MAX / 2;
                state.follow = false;
            }
        }
        self.dirty = true;
    }

    pub fn confirm_stop_runtime(&mut self) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(ToastKind::Error, self.t("Select a workspace first"));
            return;
        };
        let Some(runtime) = self.runtime_for_workspace(&details.id).cloned() else {
            self.toast(
                ToastKind::Error,
                self.t("No runtime configured · add .grazing/runtime.toml"),
            );
            return;
        };
        if !runtime.configured {
            self.toast(
                ToastKind::Error,
                self.t("No runtime configured · add .grazing/runtime.toml"),
            );
            return;
        }
        if matches!(
            runtime.phase,
            RuntimePhase::Switching | RuntimePhase::Stopping
        ) {
            self.toast(ToastKind::Error, self.t("Runtime is busy"));
            return;
        }
        let Some(active) = runtime.active.clone() else {
            self.toast(ToastKind::Info, self.t("Runtime is not running"));
            return;
        };
        self.overlays.push(Overlay::Confirm(ConfirmOverlay {
            title: self.t("Stop runtime").to_string(),
            lines: vec![
                ConfirmLine {
                    text: active.reference.clone(),
                    kind: ConfirmLineKind::Text,
                },
                ConfirmLine {
                    text: self
                        .t("Stops the local runtime services for this workspace")
                        .to_string(),
                    kind: ConfirmLineKind::Warning,
                },
            ],
            action: ConfirmAction::StopRuntime {
                workspace_id: details.id,
            },
            danger: false,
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

    pub fn stop_runtime(&mut self, workspace_id: &str) {
        task::stop_runtime(
            self.tx.clone(),
            self.client.clone(),
            workspace_id.to_string(),
        );
        self.dirty = true;
    }

    pub(crate) fn on_runtime(&mut self, message: Msg) {
        match message {
            Msg::RuntimeLoaded(payload) => {
                self.runtime = payload.runtimes;
                self.runtime_loaded = true;
                self.runtime_loading = false;
                self.runtime_error = None;
                self.dirty = true;
            }
            Msg::RuntimeFailed(error) => {
                self.runtime_loading = false;
                self.runtime_error = Some(error.clone());
                if !self.runtime_loaded {
                    self.activity.push(LogKind::Error, &error);
                }
                self.dirty = true;
            }
            Msg::RuntimeLogsLoaded { source, lines } => {
                self.runtime_log_loading.remove(&source);
                self.runtime_logs.insert(source, lines);
                self.dirty = true;
            }
            Msg::RuntimeLogsFailed { source, error } => {
                self.runtime_log_loading.remove(&source);
                self.activity.push(LogKind::Error, &error);
                self.dirty = true;
            }
            Msg::RuntimeUpdated(status) => {
                self.upsert_runtime(status);
            }
            Msg::RuntimeLog(event) => {
                self.push_runtime_log(event);
            }
            Msg::RuntimeActivateAccepted { workspace, status } => {
                let reference = status
                    .pending
                    .as_ref()
                    .map(|pending| pending.reference.clone())
                    .or_else(|| {
                        self.workspace_by_id(&workspace)
                            .map(|details| details.reference.clone())
                    })
                    .unwrap_or_else(|| workspace.clone());
                let overlay_matches = matches!(
                    self.overlays.last(),
                    Some(Overlay::RuntimeParams(state)) if state.workspace_id == workspace
                );
                if overlay_matches {
                    self.overlays.pop();
                }
                self.upsert_runtime(status);
                let text = self.tr(
                    "Switching runtime to {reference}",
                    &[("reference", &reference)],
                );
                self.toast(ToastKind::Info, text);
                self.request_runtime(true);
                if matches!(self.overlays.last(), Some(Overlay::Runtime(_))) {
                    self.request_runtime_logs(true);
                }
                self.dirty = true;
            }
            Msg::RuntimeActivateFailed { workspace, error } => {
                if let Some(Overlay::RuntimeParams(state)) = self.overlays.last_mut()
                    && state.workspace_id == workspace
                {
                    state.submitting = false;
                    state.error = Some(error);
                } else {
                    let text = self.tr("Runtime switch failed: {error}", &[("error", &error)]);
                    self.toast(ToastKind::Error, text);
                }
                self.dirty = true;
            }
            Msg::RuntimeStopAccepted { status } => {
                let reference = status
                    .active
                    .as_ref()
                    .map(|active| active.reference.clone())
                    .unwrap_or_default();
                self.upsert_runtime(status);
                let text = if reference.is_empty() {
                    self.t("Runtime stopped").to_string()
                } else {
                    self.tr("Stopping runtime {reference}", &[("reference", &reference)])
                };
                self.toast(ToastKind::Info, text);
                self.request_runtime(true);
                if matches!(self.overlays.last(), Some(Overlay::Runtime(_))) {
                    self.request_runtime_logs(true);
                }
            }
            Msg::RuntimeStopFailed { error } => {
                let text = self.tr("Runtime stop failed: {error}", &[("error", &error)]);
                self.toast(ToastKind::Error, text);
            }
            _ => {}
        }
    }

    fn upsert_runtime(&mut self, status: RuntimeProjectStatus) {
        if let Some(existing) = self
            .runtime
            .iter_mut()
            .find(|runtime| runtime.source == status.source)
        {
            *existing = status;
        } else {
            self.runtime.push(status);
        }
        self.runtime_loaded = true;
        self.runtime_loading = false;
        self.dirty = true;
    }

    fn push_runtime_log(&mut self, event: RuntimeLogEvent) {
        let lines = self.runtime_logs.entry(event.source).or_default();
        if lines.last().is_some_and(|line| line.seq >= event.line.seq) {
            return;
        }
        lines.push(event.line);
        if lines.len() > 5000 {
            lines.drain(..lines.len() - 5000);
        }
        self.dirty = true;
    }

    pub fn runtime_workspace_params<'a>(
        &self,
        runtime: &'a RuntimeProjectStatus,
        workspace_id: &str,
    ) -> Option<&'a RuntimeWorkspaceParams> {
        runtime
            .workspaces
            .iter()
            .find(|workspace| workspace.workspace_id == workspace_id)
    }
}
