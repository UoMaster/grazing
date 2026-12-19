use crate::app::{App, ToastKind, View};
use crate::overlay::Overlay;
use grazing_schema::{AgentPreview, BuildPreview, RemovalPlan, SettingsPayload};

impl App {
    pub(crate) fn on_settings_saved(&mut self, request: u64, payload: SettingsPayload) {
        if request != self.settings_request {
            return;
        }
        self.settings_saving = false;
        self.apply_settings(payload);
        if let Some(Overlay::Settings(overlay)) = self.overlays.last_mut() {
            overlay.error = None;
        }
        let text = self.tr("Language · {language}", &[("language", self.lang.label())]);
        self.toast(ToastKind::Success, text);
        self.dirty = true;
    }

    pub(crate) fn on_settings_failed(&mut self, request: u64, error: &str) {
        if request != self.settings_request {
            return;
        }
        self.settings_saving = false;
        self.lang = self.effective_language;
        self.relocalize_overlays();
        if let Some(Overlay::Settings(overlay)) = self.overlays.last_mut() {
            overlay.error = Some(error.to_string());
        }
        let text = self.tr("Cannot save settings: {error}", &[("error", error)]);
        self.toast(ToastKind::Error, text);
        self.dirty = true;
    }

    pub(crate) fn on_removal_plan_loaded(&mut self, token: u64, plan: RemovalPlan) {
        self.removal_plan_loaded(token, plan);
    }

    pub(crate) fn on_removal_plan_failed(&mut self, token: u64, error: &str) {
        self.removal_plan_failed(token, error);
    }

    pub(crate) fn on_build_preview_loaded(&mut self, token: u64, preview: BuildPreview) {
        if let Some(state) = last_build(&mut self.overlays) {
            state.apply_preview(token, preview);
        }
        self.dirty = true;
    }

    pub(crate) fn on_build_preview_failed(&mut self, token: u64, error: &str) {
        if let Some(state) = last_build(&mut self.overlays) {
            state.apply_preview_error(token, error.to_string());
        }
        self.dirty = true;
    }

    pub(crate) fn on_agent_preview_loaded(&mut self, token: u64, preview: AgentPreview) {
        if let Some(Overlay::AgentTools(state)) = self.overlays.last_mut()
            && state.preview_token == token
        {
            state.preview = Some(preview);
            state.preview_loading = false;
            state.preview_error = None;
        }
        self.dirty = true;
    }

    pub(crate) fn on_workspace_updated(&mut self, id: &str) {
        if self.selected.as_deref() == Some(id) {
            self.request_snapshot(true);
        }
        if self.view == View::Changes {
            self.request_diff(true);
        }
        self.dirty = true;
    }

    pub(crate) fn on_agent_preview_failed(&mut self, token: u64, error: &str) {
        if let Some(Overlay::AgentTools(state)) = self.overlays.last_mut()
            && state.preview_token == token
        {
            state.preview_loading = false;
            state.preview_error = Some(error.to_string());
        }
        self.dirty = true;
    }
}

pub(crate) fn last_build(overlays: &mut [Overlay]) -> Option<&mut crate::build::BuildState> {
    overlays.iter_mut().rev().find_map(|overlay| match overlay {
        Overlay::Build(state) => Some(state),
        _ => None,
    })
}
