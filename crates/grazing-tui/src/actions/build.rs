use super::*;

impl App {
    pub fn build_next(&mut self) {
        let step = match self.overlays.last() {
            Some(Overlay::Build(state)) => state.step,
            _ => return,
        };
        match step {
            BuildStep::Projects => {
                let dir_focus = match self.overlays.last() {
                    Some(Overlay::Build(state)) => state.dir_focus,
                    _ => false,
                };
                if dir_focus {
                    self.build_rescan();
                    return;
                }
                let advanced = match self.overlays.last_mut() {
                    Some(Overlay::Build(state)) => state.advance_projects(),
                    _ => false,
                };
                if advanced {
                    let next = match self.overlays.last() {
                        Some(Overlay::Build(state)) => state.step,
                        _ => return,
                    };
                    if next == BuildStep::Bases {
                        self.goto_step(BuildStep::Bases);
                    }
                }
            }
            BuildStep::Intent => {
                let request = match self.overlays.last_mut() {
                    Some(Overlay::Build(state)) => state.intent_request(),
                    _ => None,
                };
                if let Some((token, description, projects, avoid)) = request {
                    task::suggest_names(
                        self.tx.clone(),
                        self.client.clone(),
                        token,
                        description,
                        projects,
                        avoid,
                    );
                }
            }
            BuildStep::Name => {
                let result = match self.overlays.last_mut() {
                    Some(Overlay::Build(state)) => state.confirm_name(),
                    _ => Ok(()),
                };
                match result {
                    Ok(()) => self.goto_step(BuildStep::Bases),
                    Err(error) => {
                        if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
                            state.name.error = Some(error);
                        }
                    }
                }
            }
            BuildStep::Bases => self.build_open_base_picker(),
        }
        self.dirty = true;
    }

    pub fn build_back(&mut self) {
        let keeps_open = match self.overlays.last_mut() {
            Some(Overlay::Build(state)) => state.back(),
            _ => false,
        };
        if !keeps_open {
            self.overlays.pop();
        }
        self.dirty = true;
    }

    pub fn build_rescan(&mut self) {
        let request = match self.overlays.last_mut() {
            Some(Overlay::Build(state)) => Some(state.begin_scan()),
            _ => None,
        };
        if let Some((token, dir)) = request {
            task::scan_projects(self.tx.clone(), self.client.clone(), token, dir);
        }
        self.dirty = true;
    }

    pub fn build_regenerate(&mut self) {
        let request = match self.overlays.last_mut() {
            Some(Overlay::Build(state)) => state.regenerate(),
            _ => None,
        };
        if let Some((token, description, projects, avoid)) = request {
            task::suggest_names(
                self.tx.clone(),
                self.client.clone(),
                token,
                description,
                projects,
                avoid,
            );
        }
        self.dirty = true;
    }

    pub fn build_toggle_manual(&mut self) {
        if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
            state.toggle_manual();
        }
        self.dirty = true;
    }

    pub fn build_toggle_all(&mut self) {
        if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
            state.toggle_all();
        }
        self.dirty = true;
    }

    pub fn build_toggle_row(&mut self, visible_index: usize) {
        if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
            state.cursor = visible_index;
            state.toggle_current();
        }
        self.dirty = true;
    }

    pub fn build_open_base_picker(&mut self) {
        let Some(Overlay::Build(state)) = self.overlays.last() else {
            return;
        };
        let Some(project) = state.current_base_project().cloned() else {
            return;
        };
        if state.branches_loading {
            if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
                state.error = Some("branches are still loading".to_string());
            }
            return;
        }
        let items = state.branch_items(&project);
        if items.is_empty() {
            if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
                state.error = Some(format!("no branches found in {}", project.name));
            }
            return;
        }
        let current = state.bases.get(&project.name).cloned();
        let selected = current
            .as_ref()
            .and_then(|base| items.iter().position(|item| item == base))
            .unwrap_or(0);
        self.overlays.push(Overlay::Picker(PickerOverlay {
            title: format!("base · {}", project.name),
            input: TextInput::default(),
            selected,
            scroll: 0,
            current,
            items,
            kind: PickerKind::BaseBranch {
                project: project.name,
            },
            hint: "enter choose · type to filter · esc back".to_string(),
        }));
        self.dirty = true;
    }

    pub fn build_create(&mut self) {
        if !matches!(self.overlays.last(), Some(Overlay::Build(_))) {
            return;
        }
        if self.activity.running() {
            if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
                state.error = Some("a job is already running".to_string());
            }
            return;
        }
        let Some(Overlay::Build(mut state)) = self.overlays.pop() else {
            return;
        };
        let id = self.job_seq + 1;
        match state.job(id) {
            Ok(spec) => {
                self.job_seq = id;
                if state.mode == BuildMode::Create {
                    self.pending_handoff = spec.select_ref.clone();
                }
                self.start_job(spec);
            }
            Err(error) => {
                state.error = Some(error);
                self.overlays.push(Overlay::Build(state));
            }
        }
        self.dirty = true;
    }

    pub fn picker_choose(&mut self) {
        let Some(Overlay::Picker(picker)) = self.overlays.pop() else {
            return;
        };
        let Some(value) = picker.current_item() else {
            return;
        };
        if let PickerKind::BaseBranch { project } = picker.kind
            && let Some(Overlay::Build(state)) = self.overlays.last_mut()
        {
            state.set_base(&project, value);
            state.error = None;
        }
        self.dirty = true;
    }

    pub fn picker_cancel(&mut self) {
        if matches!(self.overlays.last(), Some(Overlay::Picker(_))) {
            self.overlays.pop();
        }
        self.dirty = true;
    }
}
