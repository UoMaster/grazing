use super::*;

impl App {
    pub fn ensure_project(&mut self) {
        let names = self
            .selected_snapshot()
            .map(|snapshot| {
                snapshot
                    .projects
                    .iter()
                    .map(|project| project.name.clone())
                    .collect::<Vec<_>>()
            })
            .or_else(|| {
                self.selected_details().map(|workspace| {
                    workspace
                        .projects
                        .iter()
                        .map(|project| project.name.clone())
                        .collect::<Vec<_>>()
                })
            })
            .unwrap_or_default();
        if names.is_empty() {
            self.project = None;
            return;
        }
        if self
            .project
            .as_ref()
            .is_none_or(|project| !names.contains(project))
        {
            self.project = Some(names[0].clone());
        }
    }

    pub fn set_workspace(&mut self, id: &str) {
        if self.selected.as_deref() == Some(id) {
            self.ensure_project();
            self.request_snapshot(false);
            return;
        }
        let Some(details) = self.workspace_by_id(id) else {
            return;
        };
        let project = details.projects.first().map(|project| project.name.clone());
        self.selected = Some(id.to_string());
        self.project = project;
        self.changes.reset_workspace();
        self.overview_scroll = 0;
        self.ship_scroll = 0;
        self.dirty = true;
        self.request_snapshot(false);
        if self.view == View::Changes {
            self.request_diff(true);
        }
        if self.view == View::Ship {
            self.request_ship(false);
        }
    }

    pub fn select_project(&mut self, name: &str) {
        self.project = Some(name.to_string());
        self.focus = Focus::Main;
        self.dirty = true;
    }

    pub fn sidebar_rows(&self) -> Vec<SideRow> {
        let query = self.sidebar_filter.value.as_str();
        let mut groups: Vec<(String, Vec<String>)> = Vec::new();
        for workspace in &self.workspaces {
            if !workspace_matches(workspace, query) {
                continue;
            }
            let key = workspace.group.clone().unwrap_or_default();
            if let Some((_, ids)) = groups.iter_mut().find(|(name, _)| name == &key) {
                ids.push(workspace.id.clone());
            } else {
                groups.push((key, vec![workspace.id.clone()]));
            }
        }
        let filtering = !query.trim().is_empty();
        let single_group = groups.len() == 1 && !groups[0].0.is_empty();
        let mut rows = Vec::new();
        for (key, ids) in groups {
            if single_group {
                for id in ids {
                    rows.push(SideRow::Workspace(id));
                }
                continue;
            }
            if key.is_empty() {
                for id in ids {
                    rows.push(SideRow::Workspace(id));
                }
                continue;
            }
            let collapsed = !filtering && self.sidebar_collapsed.contains(&key);
            rows.push(SideRow::Group(SideGroup {
                key: key.clone(),
                label: key,
                count: ids.len(),
                collapsed,
            }));
            if !collapsed {
                for id in ids {
                    rows.push(SideRow::Workspace(id));
                }
            }
        }
        rows
    }

    pub fn visible_workspaces(&self) -> Vec<String> {
        self.sidebar_rows()
            .into_iter()
            .filter_map(|row| match row {
                SideRow::Workspace(id) => Some(id),
                SideRow::Group(_) => None,
            })
            .collect()
    }

    pub fn move_workspace(&mut self, delta: isize) {
        let ids = self.visible_workspaces();
        if ids.is_empty() {
            return;
        }
        let current = self
            .selected
            .as_ref()
            .and_then(|selected| ids.iter().position(|id| id == selected));
        let next = match current {
            Some(current) => (current as isize + delta).rem_euclid(ids.len() as isize) as usize,
            None if delta < 0 => ids.len() - 1,
            None => 0,
        };
        self.set_workspace(&ids[next]);
        self.focus = Focus::Sidebar;
    }

    pub fn toggle_group(&mut self, key: &str) {
        if key.is_empty() {
            return;
        }
        if !self.sidebar_collapsed.remove(key) {
            self.sidebar_collapsed.insert(key.to_string());
        }
        let visible = self.visible_workspaces();
        if let Some(selected) = &self.selected
            && !visible.contains(selected)
            && let Some(first) = visible.first().cloned()
        {
            self.set_workspace(&first);
        }
        self.dirty = true;
    }

    pub fn selected_group(&self) -> Option<String> {
        self.selected_details()?.group.clone()
    }

    pub fn start_filter(&mut self) {
        if !self.sidebar_visible {
            self.open_palette();
            return;
        }
        self.filter_active = true;
        self.focus = Focus::Sidebar;
        self.clamp_selection_to_filter();
        self.dirty = true;
    }

    pub fn end_filter(&mut self, clear: bool) {
        self.filter_active = false;
        if clear {
            self.sidebar_filter.clear();
        }
        self.clamp_selection_to_filter();
        self.dirty = true;
    }

    pub fn clamp_selection_to_filter(&mut self) {
        let visible = self.visible_workspaces();
        if visible.is_empty() {
            return;
        }
        if self
            .selected
            .as_ref()
            .is_none_or(|selected| !visible.contains(selected))
        {
            self.set_workspace(&visible[0]);
        }
    }

    pub fn move_main(&mut self, delta: isize) {
        match self.view {
            View::Overview | View::Ship => {
                let names = self
                    .selected_snapshot()
                    .map(|snapshot| {
                        snapshot
                            .projects
                            .iter()
                            .map(|project| project.name.clone())
                            .collect::<Vec<_>>()
                    })
                    .or_else(|| {
                        self.selected_details().map(|workspace| {
                            workspace
                                .projects
                                .iter()
                                .map(|project| project.name.clone())
                                .collect::<Vec<_>>()
                        })
                    })
                    .unwrap_or_default();
                if names.is_empty() {
                    return;
                }
                let current = self
                    .project
                    .as_ref()
                    .and_then(|project| names.iter().position(|name| name == project))
                    .unwrap_or(0);
                let next = (current as isize + delta).clamp(0, names.len() as isize - 1) as usize;
                self.project = Some(names[next].clone());
                self.dirty = true;
            }
            View::Changes => {
                if self.changes.patch_focus {
                    self.scroll_patch(delta);
                } else {
                    self.changes.move_cursor(delta);
                }
            }
            View::Activity => self.activity.scroll(delta),
        }
    }

    pub fn first_main(&mut self) {
        match self.view {
            View::Overview | View::Ship => {
                if let Some(name) = self
                    .selected_snapshot()
                    .and_then(|snapshot| snapshot.projects.first())
                    .map(|project| project.name.clone())
                    .or_else(|| {
                        self.selected_details()
                            .and_then(|workspace| workspace.projects.first())
                            .map(|project| project.name.clone())
                    })
                {
                    self.project = Some(name);
                }
            }
            View::Changes => {
                if !self.changes.patch_focus {
                    self.changes.jump_cursor(false);
                } else {
                    self.changes.patch_scroll = 0;
                }
            }
            View::Activity => {
                self.activity.scroll_from_bottom = usize::MAX / 2;
                self.activity.follow = false;
            }
        }
        self.dirty = true;
    }

    pub fn last_main(&mut self) {
        match self.view {
            View::Overview | View::Ship => {
                if let Some(name) = self
                    .selected_snapshot()
                    .and_then(|snapshot| snapshot.projects.last())
                    .map(|project| project.name.clone())
                    .or_else(|| {
                        self.selected_details()
                            .and_then(|workspace| workspace.projects.last())
                            .map(|project| project.name.clone())
                    })
                {
                    self.project = Some(name);
                }
            }
            View::Changes => {
                if !self.changes.patch_focus {
                    self.changes.jump_cursor(true);
                } else {
                    self.changes.patch_scroll = usize::MAX / 2;
                }
            }
            View::Activity => {
                self.activity.scroll_from_bottom = 0;
                self.activity.follow = true;
            }
        }
        self.dirty = true;
    }

    pub fn scroll_patch(&mut self, delta: isize) {
        if delta > 0 {
            self.changes.patch_scroll = self.changes.patch_scroll.saturating_add(delta as usize);
        } else {
            self.changes.patch_scroll = self.changes.patch_scroll.saturating_sub((-delta) as usize);
        }
    }

    pub fn scroll_patch_x(&mut self, delta: isize) {
        let max = self.changes.patch_width.saturating_sub(8);
        if delta > 0 {
            self.changes.patch_x = (self.changes.patch_x + delta as usize).min(max);
        } else {
            self.changes.patch_x = self.changes.patch_x.saturating_sub((-delta) as usize);
        }
    }

    pub fn switch_view(&mut self, view: View) {
        if self.view == view {
            return;
        }
        self.view = view;
        self.focus = Focus::Main;
        self.changes.patch_focus = false;
        self.changes.fullscreen = false;
        if view == View::Changes {
            self.load_changes_scope();
        }
        if view == View::Ship {
            self.request_ship(false);
        }
        self.dirty = true;
    }

    pub fn load_changes_scope(&mut self) {
        if self.changes.snapshot.is_none() {
            self.request_diff(false);
        } else {
            self.changes.rebuild();
            self.changes.prepare_patch();
        }
    }

    pub fn toggle_fullscreen(&mut self) {
        if self.view != View::Changes {
            return;
        }
        self.changes.fullscreen = !self.changes.fullscreen;
        if self.changes.fullscreen {
            self.focus = Focus::Main;
        }
        self.dirty = true;
    }

    pub fn toggle_wrap(&mut self) {
        if self.view != View::Changes {
            return;
        }
        self.changes.patch_x = 0;
        self.changes.patch_anchor = self
            .changes
            .patch_rows
            .get(self.changes.patch_scroll)
            .map(|row| row.line);
        self.changes.wrap = !self.changes.wrap;
        self.changes.invalidate_patch_rows();
        self.dirty = true;
    }
}

pub(super) fn workspace_matches(details: &WorkspaceDetails, query: &str) -> bool {
    let query = query.trim();
    if query.is_empty() {
        return true;
    }
    let mut haystack = format!(
        "{} {} {} {} {}",
        details.reference, details.name, details.branch, details.path, details.source
    );
    if let Some(intent) = &details.intent {
        haystack.push(' ');
        haystack.push_str(intent);
    }
    for project in &details.projects {
        haystack.push(' ');
        haystack.push_str(&project.name);
        if let Some(branch) = &project.branch {
            haystack.push(' ');
            haystack.push_str(branch);
        }
    }
    crate::input::fuzzy(query, &haystack).is_some()
}

impl App {
    pub fn multiple_groups(&self) -> bool {
        let mut groups = std::collections::HashSet::new();
        for workspace in &self.workspaces {
            if let Some(group) = &workspace.group {
                groups.insert(group.as_str());
            }
        }
        groups.len() > 1
    }
}
