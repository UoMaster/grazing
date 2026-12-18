use crate::app::App;
use crate::input;
use crate::overlay::{AgentStep, AgentToolsOverlay, Overlay};
use crate::task;
use crossterm::event::{KeyCode, KeyEvent};
use grazing_schema::WorkspaceDetails;

impl App {
    pub fn attach_selected_workspace(&mut self) {
        let Some(details) = self.selected_details().cloned() else {
            self.toast(
                crate::app::ToastKind::Error,
                self.t("select a workspace first"),
            );
            return;
        };
        self.open_agents(&details);
    }

    pub fn open_agents(&mut self, details: &WorkspaceDetails) {
        self.overlays
            .push(Overlay::AgentTools(AgentToolsOverlay::new(
                details.reference.clone(),
                details.path.clone(),
                details.intent.clone(),
                details.name.clone(),
            )));
        task::load_agent_tools(self.tx.clone(), self.client.clone());
        self.dirty = true;
    }

    pub fn agent_key(&mut self, key: KeyEvent) {
        let Some(Overlay::AgentTools(state)) = self.overlays.last() else {
            return;
        };
        match (state.step, key.code) {
            (AgentStep::Tools, KeyCode::Esc) => {
                self.overlays.pop();
            }
            (AgentStep::Tools, KeyCode::Enter) => self.agent_choose(),
            (AgentStep::Tools, KeyCode::Down) | (AgentStep::Tools, KeyCode::Char('j')) => {
                self.agent_move(1)
            }
            (AgentStep::Tools, KeyCode::Up) | (AgentStep::Tools, KeyCode::Char('k')) => {
                self.agent_move(-1)
            }
            (AgentStep::Name, KeyCode::Esc) => self.agent_back(),
            (AgentStep::Name, KeyCode::Enter) => self.agent_submit(),
            (AgentStep::Name, _) => self.agent_edit(key),
            _ => {}
        }
        self.dirty = true;
    }

    fn agent_move(&mut self, delta: isize) {
        if let Some(Overlay::AgentTools(state)) = self.overlays.last_mut() {
            state.move_selection(delta);
        }
    }

    pub fn agent_pick(&mut self, index: usize) {
        if let Some(Overlay::AgentTools(state)) = self.overlays.last_mut()
            && state.step == AgentStep::Tools
        {
            state.selected = index;
        }
        self.agent_choose();
    }

    pub fn agent_choose(&mut self) {
        let Some(Overlay::AgentTools(state)) = self.overlays.last() else {
            return;
        };
        if state.selected == 0 {
            self.overlays.pop();
            return;
        }
        let Some(tool) = state.current_tool() else {
            return;
        };
        if !tool.available {
            let reason = tool
                .reason
                .clone()
                .unwrap_or_else(|| self.t("not available").to_string());
            self.agent_error(reason);
            return;
        }
        let tool_id = tool.id.clone();
        let path = state.path.clone();
        let name = state.input.value.trim().to_string();
        let token = {
            let Some(Overlay::AgentTools(state)) = self.overlays.last_mut() else {
                return;
            };
            state.step = AgentStep::Name;
            state.error = None;
            state.preview = None;
            state.preview_loading = true;
            state.preview_error = None;
            state.preview_token += 1;
            state.preview_token
        };
        task::load_agent_preview(
            self.tx.clone(),
            self.client.clone(),
            token,
            tool_id,
            path,
            name,
        );
        self.dirty = true;
    }

    pub fn agent_back(&mut self) {
        if let Some(Overlay::AgentTools(state)) = self.overlays.last_mut() {
            state.step = AgentStep::Tools;
            state.error = None;
            state.preview_loading = false;
        }
    }

    pub fn agent_submit(&mut self) {
        let Some(Overlay::AgentTools(state)) = self.overlays.last() else {
            return;
        };
        if state.attaching {
            return;
        }
        let Some(tool) = state.current_tool() else {
            return;
        };
        let tool_id = tool.id.clone();
        let path = state.path.clone();
        let name = state.input.value.trim().to_string();
        if name.is_empty() {
            self.agent_error(self.t("type a project name").to_string());
            return;
        }
        if let Some(Overlay::AgentTools(state)) = self.overlays.last_mut() {
            state.attaching = true;
            state.error = None;
        }
        task::attach_agent(self.tx.clone(), self.client.clone(), tool_id, path, name);
        self.dirty = true;
    }

    fn agent_edit(&mut self, key: KeyEvent) {
        if let Some(Overlay::AgentTools(state)) = self.overlays.last_mut() {
            input::edit(&mut state.input, key.code, key.modifiers);
            state.error = None;
        }
    }

    fn agent_error(&mut self, error: String) {
        if let Some(Overlay::AgentTools(state)) = self.overlays.last_mut() {
            state.error = Some(error);
        }
        self.dirty = true;
    }
}
