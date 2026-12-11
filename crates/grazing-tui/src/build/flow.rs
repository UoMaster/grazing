use super::*;

impl BuildState {
    pub fn skip_to_manual(&mut self) {
        self.step = BuildStep::Name;
        self.name.loading = false;
        self.name.manual_mode = true;
        self.name.error = None;
        self.error = None;
    }

    pub fn intent_request(&mut self) -> Option<(u64, String, Vec<String>, Vec<String>)> {
        self.step = BuildStep::Name;
        self.name.error = None;
        let description = self.intent.value.trim().to_string();
        if description.is_empty() {
            self.name.loading = false;
            self.name.manual_mode = true;
            return None;
        }
        Some(self.start_suggestions(description))
    }

    pub fn regenerate(&mut self) -> Option<(u64, String, Vec<String>, Vec<String>)> {
        let description = self.intent.value.trim().to_string();
        if description.is_empty() {
            return None;
        }
        Some(self.start_suggestions(description))
    }

    fn start_suggestions(
        &mut self,
        description: String,
    ) -> (u64, String, Vec<String>, Vec<String>) {
        self.suggest_token += 1;
        self.name.loading = true;
        self.name.error = None;
        self.name.manual_mode = false;
        let projects = self
            .selected_projects()
            .into_iter()
            .map(|project| project.name)
            .collect();
        (
            self.suggest_token,
            description,
            projects,
            self.avoid_branches(),
        )
    }

    fn avoid_branches(&self) -> Vec<String> {
        let mut avoid = self
            .branches
            .values()
            .flatten()
            .cloned()
            .collect::<Vec<_>>();
        avoid.extend(
            self.selected_projects()
                .into_iter()
                .filter_map(|project| project.branch),
        );
        avoid.extend(self.name.suggestions.iter().cloned());
        if !self.name.manual.is_empty() {
            avoid.push(self.name.manual.value.clone());
        }
        avoid.extend(
            [
                "main",
                "master",
                "develop",
                "development",
                "dev",
                "release",
                "staging",
                "production",
                "prod",
            ]
            .iter()
            .map(|name| (*name).to_string()),
        );
        avoid.sort();
        avoid.dedup();
        avoid
    }

    pub fn apply_suggestions(&mut self, token: u64, names: Vec<String>) {
        if token != self.suggest_token {
            return;
        }
        self.name.loading = false;
        self.name.manual_mode = names.is_empty();
        self.name.suggestions = names;
        self.name.selected = 0;
        self.name.error = None;
    }

    pub fn apply_suggestion_error(&mut self, token: u64, error: String) {
        if token != self.suggest_token {
            return;
        }
        self.name.loading = false;
        self.name.error = Some(error);
        self.name.manual_mode = true;
    }

    pub fn toggle_manual(&mut self) {
        self.name.manual_mode = !self.name.manual_mode;
        if self.name.manual_mode {
            let suggested = self
                .name
                .suggestions
                .get(self.name.selected)
                .cloned()
                .unwrap_or_default();
            if self.name.manual.is_empty() {
                self.name.manual = TextInput::new(suggested);
            }
        }
        self.name.error = None;
    }

    pub fn confirm_name(&mut self) -> Result<(), String> {
        let name = if self.name.manual_mode {
            self.name.manual.value.trim().to_string()
        } else {
            self.name
                .suggestions
                .get(self.name.selected)
                .cloned()
                .unwrap_or_default()
        };
        if name.is_empty() {
            return Err("type a branch name".to_string());
        }
        branch::validate(&name).map_err(|error| error.to_string())?;
        for project in self.selected_projects() {
            if let Some(branches) = self.branches.get(&project.name)
                && branches.iter().any(|branch| branch == &name)
            {
                return Err(format!("branch {name} already exists in {}", project.name));
            }
        }
        self.chosen_name = Some(name);
        self.name.error = None;
        self.error = None;
        self.step = BuildStep::Bases;
        self.base_cursor = 0;
        self.base_scroll = 0;
        Ok(())
    }

    pub fn begin_branches(&mut self) -> Option<(u64, Vec<Project>)> {
        if self.branches_loading {
            return None;
        }
        let projects = self.selected_projects();
        if projects.is_empty() {
            self.error = Some("select at least one project".to_string());
            return None;
        }
        self.branch_token += 1;
        self.branches_loading = true;
        self.branch_error = None;
        Some((self.branch_token, projects))
    }

    pub fn apply_branches(&mut self, token: u64, branches: HashMap<String, Vec<String>>) {
        if token != self.branch_token {
            return;
        }
        self.branches_loading = false;
        self.error = None;
        self.branches = branches;
        for project in self.selected_projects() {
            let list = self
                .branches
                .get(&project.name)
                .cloned()
                .unwrap_or_default();
            let current = project
                .branch
                .clone()
                .filter(|branch| list.iter().any(|candidate| candidate == branch))
                .or_else(|| list.first().cloned());
            match self.bases.get(&project.name) {
                Some(base) if list.iter().any(|candidate| candidate == base) => {}
                _ => {
                    if let Some(base) = current {
                        self.bases.insert(project.name.clone(), base);
                    }
                }
            }
        }
    }

    pub fn apply_branch_error(&mut self, token: u64, error: String) {
        if token != self.branch_token {
            return;
        }
        self.branches_loading = false;
        self.branch_error = Some(error);
    }

    pub fn base_projects(&self) -> Vec<&Project> {
        let selected = &self.selected;
        self.scan
            .iter()
            .filter(|project| selected.contains(&project.name))
            .collect()
    }

    pub fn move_base(&mut self, delta: isize) {
        let len = self.base_projects().len();
        if len == 0 {
            return;
        }
        let current = self.base_cursor.min(len - 1) as isize;
        self.base_cursor = (current + delta).clamp(0, len as isize - 1) as usize;
    }

    pub fn current_base_project(&self) -> Option<&Project> {
        self.base_projects().get(self.base_cursor).copied()
    }

    pub fn branch_items(&self, project: &Project) -> Vec<String> {
        let mut items = self
            .branches
            .get(&project.name)
            .cloned()
            .unwrap_or_default();
        if let Some(current) = &project.branch
            && let Some(index) = items.iter().position(|branch| branch == current)
        {
            let branch = items.remove(index);
            items.insert(0, branch);
        }
        items
    }

    pub fn set_base(&mut self, project: &str, branch: String) {
        self.bases.insert(project.to_string(), branch);
    }

    pub fn back(&mut self) -> bool {
        self.error = None;
        self.name.error = None;
        match self.step {
            BuildStep::Projects => return false,
            BuildStep::Intent => self.step = BuildStep::Projects,
            BuildStep::Name => {
                if self.name.manual_mode && !self.name.suggestions.is_empty() {
                    self.name.manual_mode = false;
                    self.name.error = None;
                } else if self.mode == BuildMode::Create {
                    self.step = BuildStep::Intent;
                } else {
                    self.step = BuildStep::Projects;
                }
            }
            BuildStep::Bases => {
                if self.mode == BuildMode::Create {
                    self.step = BuildStep::Name;
                } else {
                    self.step = BuildStep::Projects;
                }
            }
        }
        true
    }

    pub fn job(&self, id: u64) -> Result<JobSpec, String> {
        if !self.dir_matches_scan() {
            return Err("scan the directory first".to_string());
        }
        let projects = self.selected_projects();
        if projects.is_empty() {
            return Err("select at least one project".to_string());
        }
        if self.branches_loading {
            return Err("branches are still loading".to_string());
        }
        let mut args = Vec::new();
        let (title, select_ref) = match self.mode {
            BuildMode::Create => {
                let name = self
                    .chosen_name
                    .clone()
                    .ok_or_else(|| "branch name is missing".to_string())?;
                let dir = self
                    .scanned_dir
                    .clone()
                    .ok_or_else(|| "scan the source directory first".to_string())?;
                let group = dir
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
                    .filter(|name| !name.is_empty())
                    .ok_or_else(|| "cannot determine the workspace group".to_string())?;
                let reference = format!("{group}/{name}");
                args.extend(["create".to_string(), name]);
                args.extend(["--dir".to_string(), dir.display().to_string()]);
                args.extend(["--yes".to_string(), "--no-copy".to_string()]);
                let description = self.intent.value.trim();
                if !description.is_empty() {
                    args.extend(["--intent".to_string(), description.to_string()]);
                }
                (format!("create {reference}"), Some(reference))
            }
            BuildMode::Add => {
                let workspace = self
                    .workspace
                    .clone()
                    .ok_or_else(|| "workspace is missing".to_string())?;
                args.extend([
                    "add".to_string(),
                    "--workspace".to_string(),
                    workspace.clone(),
                ]);
                if let Some(dir) = &self.scanned_dir {
                    args.extend(["--dir".to_string(), dir.display().to_string()]);
                }
                args.extend(["--yes".to_string()]);
                (
                    format!(
                        "add {} project{} to {workspace}",
                        projects.len(),
                        if projects.len() == 1 { "" } else { "s" }
                    ),
                    Some(workspace),
                )
            }
        };
        for project in &projects {
            let base = self
                .bases
                .get(&project.name)
                .ok_or_else(|| format!("choose a base branch for {}", project.name))?;
            args.extend(["--project".to_string(), project.name.clone()]);
            args.extend(["--base".to_string(), format!("{}={base}", project.name)]);
        }
        Ok(JobSpec {
            id,
            workspace: None,
            title,
            args,
            select_ref,
        })
    }
}
