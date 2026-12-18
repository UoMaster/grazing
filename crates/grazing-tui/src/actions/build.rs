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
                    Some(Overlay::Build(state)) => state.advance_projects(self.lang),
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
                    Some(Overlay::Build(state)) => state.confirm_name(self.lang),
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
            BuildStep::Preview => self.build_create(),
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

    pub fn build_open_preview(&mut self) {
        let result = match self.overlays.last_mut() {
            Some(Overlay::Build(state)) => state.begin_preview(self.lang),
            _ => return,
        };
        match result {
            Ok((token, request)) => {
                task::load_build_preview(self.tx.clone(), self.client.clone(), token, request);
            }
            Err(error) => {
                if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
                    state.error = Some(error);
                }
            }
        }
        self.dirty = true;
    }

    pub fn scroll_build_preview(&mut self, delta: isize) {
        let (lines, scroll) = match self.overlays.last() {
            Some(Overlay::Build(state)) => {
                let lines = match &state.preview {
                    Some(preview) => {
                        let conflicts = if preview.conflicts.is_empty() {
                            0
                        } else {
                            2 + preview.conflicts.len()
                        };
                        6 + preview.projects.len() + conflicts
                    }
                    None => 0,
                };
                (lines, state.preview_scroll)
            }
            _ => return,
        };
        let dialog_height = self.screen.1.saturating_sub(4).clamp(14, 30);
        let body_height = dialog_height.saturating_sub(2).saturating_sub(4).max(2) as usize;
        let max_scroll = lines.saturating_sub(body_height);
        let current = scroll.min(max_scroll);
        let next = if delta >= 0 {
            current.saturating_add(delta as usize)
        } else {
            current.saturating_sub((-delta) as usize)
        };
        if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
            state.preview_scroll = next.min(max_scroll);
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
            let text = self.t("branches are still loading").to_string();
            if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
                state.error = Some(text);
            }
            return;
        }
        let items = state.branch_items(&project);
        if items.is_empty() {
            let text = self.tr(
                "no branches found in {project}",
                &[("project", &project.name)],
            );
            if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
                state.error = Some(text);
            }
            return;
        }
        let current = state.bases.get(&project.name).cloned();
        let selected = current
            .as_ref()
            .and_then(|base| items.iter().position(|item| item == base))
            .unwrap_or(0);
        let title = self.tr("base · {project}", &[("project", &project.name)]);
        self.overlays.push(Overlay::Picker(PickerOverlay {
            title,
            input: TextInput::default(),
            selected,
            scroll: 0,
            current,
            items,
            kind: PickerKind::BaseBranch {
                project: project.name,
            },
            hint: self
                .t("enter choose · type to filter · esc back")
                .to_string(),
        }));
        self.dirty = true;
    }

    pub fn build_create(&mut self) {
        if !matches!(self.overlays.last(), Some(Overlay::Build(_))) {
            return;
        }
        if self.activity.running() {
            let text = self.t("a job is already running").to_string();
            if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
                state.error = Some(text);
            }
            return;
        }
        let not_ready = self.t("preview is not ready").to_string();
        let conflicts = match self.overlays.last() {
            Some(Overlay::Build(state)) => match &state.preview {
                Some(preview) => !preview.conflicts.is_empty(),
                None => {
                    if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
                        state.error = Some(not_ready);
                    }
                    return;
                }
            },
            _ => return,
        };
        if conflicts {
            let text = self.t("resolve conflicts before continuing").to_string();
            if let Some(Overlay::Build(state)) = self.overlays.last_mut() {
                state.error = Some(text);
            }
            return;
        }
        let Some(Overlay::Build(mut state)) = self.overlays.pop() else {
            return;
        };
        let id = self.job_seq + 1;
        let mode = state.mode;
        match state.job(id, self.lang) {
            Ok(spec) => {
                self.job_seq = id;
                if mode == BuildMode::Create {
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
