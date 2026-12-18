use crate::branch;
use crate::i18n::{self, Language};
use crate::input::TextInput;
use crate::task::JobSpec;
use crate::util;
use grazing_schema::{BuildPreview, BuildPreviewProjectRequest, BuildPreviewRequest, Project};
mod flow;

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_BUILD: AtomicU64 = AtomicU64::new(1_000_000);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildMode {
    Create,
    Add,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildStep {
    Projects,
    Intent,
    Name,
    Bases,
    Preview,
}

pub struct NameState {
    pub suggestions: Vec<String>,
    pub selected: usize,
    pub manual: TextInput,
    pub manual_mode: bool,
    pub loading: bool,
    pub error: Option<String>,
}

impl Default for NameState {
    fn default() -> Self {
        NameState {
            suggestions: Vec::new(),
            selected: 0,
            manual: TextInput::default(),
            manual_mode: true,
            loading: false,
            error: None,
        }
    }
}

pub struct BuildState {
    pub mode: BuildMode,
    pub step: BuildStep,
    pub dir: TextInput,
    pub scanned_dir: Option<PathBuf>,
    pub scan: Vec<Project>,
    pub selected: HashSet<String>,
    pub filter: TextInput,
    pub filtering: bool,
    pub dir_focus: bool,
    pub cursor: usize,
    pub scroll: usize,
    pub scan_loading: bool,
    pub scan_token: u64,
    pub scan_error: Option<String>,
    pub intent: TextInput,
    pub name: NameState,
    pub suggest_token: u64,
    pub branches: HashMap<String, Vec<String>>,
    pub branches_loading: bool,
    pub branch_token: u64,
    pub branch_error: Option<String>,
    pub bases: HashMap<String, String>,
    pub base_cursor: usize,
    pub base_scroll: usize,
    pub chosen_name: Option<String>,
    pub existing: HashSet<String>,
    pub workspace: Option<String>,
    pub error: Option<String>,
    pub preview: Option<BuildPreview>,
    pub preview_loading: bool,
    pub preview_error: Option<String>,
    pub preview_token: u64,
    pub preview_scroll: usize,
}

impl BuildState {
    pub fn new_create(directory: &Path) -> Self {
        let mut state = BuildState::blank(BuildMode::Create, directory, None, HashSet::new());
        state.scan_token += 1;
        state.scan_loading = true;
        state
    }

    pub fn new_add(directory: &Path, workspace: String, existing: HashSet<String>) -> Self {
        let mut state = BuildState::blank(BuildMode::Add, directory, Some(workspace), existing);
        state.scan_token += 1;
        state.scan_loading = true;
        state
    }

    fn blank(
        mode: BuildMode,
        directory: &Path,
        workspace: Option<String>,
        existing: HashSet<String>,
    ) -> Self {
        let base = NEXT_BUILD.fetch_add(1_000_000, Ordering::Relaxed);
        BuildState {
            mode,
            step: BuildStep::Projects,
            dir: TextInput::new(display_dir(directory)),
            scanned_dir: None,
            scan: Vec::new(),
            selected: HashSet::new(),
            filter: TextInput::default(),
            filtering: false,
            dir_focus: false,
            cursor: 0,
            scroll: 0,
            scan_loading: false,
            scan_token: base,
            scan_error: None,
            intent: TextInput::default(),
            name: NameState::default(),
            suggest_token: base,
            branches: HashMap::new(),
            branches_loading: false,
            branch_token: base,
            branch_error: None,
            bases: HashMap::new(),
            base_cursor: 0,
            base_scroll: 0,
            chosen_name: None,
            existing,
            workspace,
            error: None,
            preview: None,
            preview_loading: false,
            preview_error: None,
            preview_token: 0,
            preview_scroll: 0,
        }
    }

    pub fn title(&self) -> &'static str {
        match self.mode {
            BuildMode::Create => "new workspace",
            BuildMode::Add => "add projects",
        }
    }

    pub fn steps(&self) -> &'static [&'static str] {
        match self.mode {
            BuildMode::Create => &["source", "intent", "name", "base", "preview"],
            BuildMode::Add => &["projects", "base", "preview"],
        }
    }

    pub fn step_index(&self) -> usize {
        match self.step {
            BuildStep::Projects => 0,
            BuildStep::Intent => 1,
            BuildStep::Name => 2,
            BuildStep::Bases => {
                if self.mode == BuildMode::Create {
                    3
                } else {
                    1
                }
            }
            BuildStep::Preview => {
                if self.mode == BuildMode::Create {
                    4
                } else {
                    2
                }
            }
        }
    }

    pub fn begin_scan(&mut self) -> (u64, PathBuf) {
        self.scan_token += 1;
        self.scan_loading = true;
        self.scan_error = None;
        self.scan.clear();
        self.selected.clear();
        self.scanned_dir = None;
        self.cursor = 0;
        self.scroll = 0;
        self.branches.clear();
        self.bases.clear();
        self.branches_loading = false;
        self.branch_error = None;
        self.branch_token += 1;
        self.suggest_token += 1;
        self.name = NameState::default();
        self.chosen_name = None;
        self.error = None;
        self.preview = None;
        self.preview_loading = false;
        self.preview_error = None;
        self.preview_token += 1;
        self.preview_scroll = 0;
        (
            self.scan_token,
            PathBuf::from(self.dir.value.trim().to_string()),
        )
    }

    pub fn apply_scan(&mut self, token: u64, dir: PathBuf, projects: Vec<Project>) {
        if token != self.scan_token {
            return;
        }
        self.scan_loading = false;
        self.scan_error = None;
        self.scanned_dir = Some(dir.clone());
        self.dir.set(display_dir(&dir));
        self.scan = projects;
        self.selected.clear();
        self.cursor = 0;
        self.scroll = 0;
        self.filtering = false;
        self.filter.clear();
        self.dir_focus = self.scan.is_empty();
        self.error = None;
    }

    pub fn apply_scan_error(&mut self, token: u64, error: String) {
        if token != self.scan_token {
            return;
        }
        self.scan_loading = false;
        self.dir_focus = true;
        self.scan_error = Some(error);
    }

    pub fn visible_projects(&self) -> Vec<usize> {
        let query = self.filter.value.trim();
        self.scan
            .iter()
            .enumerate()
            .filter(|(_, project)| {
                if query.is_empty() {
                    return true;
                }
                let haystack = format!("{} {}", project.name, project.branch_label());
                crate::input::fuzzy(query, &haystack).is_some()
            })
            .map(|(index, _)| index)
            .collect()
    }

    pub fn move_cursor(&mut self, delta: isize) {
        let len = self.visible_projects().len();
        if len == 0 {
            return;
        }
        let current = self.cursor.min(len - 1) as isize;
        self.cursor = (current + delta).clamp(0, len as isize - 1) as usize;
    }

    pub fn current_project(&self) -> Option<&Project> {
        let visible = self.visible_projects();
        visible
            .get(self.cursor)
            .and_then(|index| self.scan.get(*index))
    }

    pub fn project_selectable(&self, project: &Project) -> bool {
        project.has_commits && !self.existing.contains(&project.name)
    }

    pub fn toggle_current(&mut self) {
        let Some(project) = self.current_project().cloned() else {
            return;
        };
        if !self.project_selectable(&project) {
            return;
        }
        if self.selected.contains(&project.name) {
            self.selected.remove(&project.name);
        } else {
            self.selected.insert(project.name);
        }
        self.error = None;
    }

    pub fn toggle_all(&mut self) {
        let names = self
            .visible_projects()
            .into_iter()
            .filter_map(|index| self.scan.get(index))
            .filter(|project| self.project_selectable(project))
            .map(|project| project.name.clone())
            .collect::<Vec<_>>();
        let all_selected = names.iter().all(|name| self.selected.contains(name));
        if all_selected {
            for name in names {
                self.selected.remove(&name);
            }
        } else {
            self.selected.extend(names);
        }
        self.error = None;
    }

    pub fn selected_projects(&self) -> Vec<Project> {
        self.scan
            .iter()
            .filter(|project| self.selected.contains(&project.name))
            .cloned()
            .collect()
    }

    pub fn dir_matches_scan(&self) -> bool {
        let Some(dir) = &self.scanned_dir else {
            return false;
        };
        let current = self.dir.value.trim();
        current == util::display_path(dir) || std::path::Path::new(current) == dir
    }

    pub fn advance_projects(&mut self, lang: Language) -> bool {
        if !self.dir_matches_scan() {
            self.error = Some(i18n::t(lang, "scan the directory first").to_string());
            self.dir_focus = true;
            return false;
        }
        if self.selected.is_empty() {
            self.error = Some(i18n::t(lang, "select at least one project").to_string());
            return false;
        }
        self.error = None;
        match self.mode {
            BuildMode::Create => {
                self.step = BuildStep::Intent;
                true
            }
            BuildMode::Add => {
                self.step = BuildStep::Bases;
                true
            }
        }
    }

    pub fn begin_preview(&mut self, lang: Language) -> Result<(u64, BuildPreviewRequest), String> {
        if self.branches_loading {
            return Err(i18n::t(lang, "branches are still loading").to_string());
        }
        let projects = self.selected_projects();
        if projects.is_empty() {
            return Err(i18n::t(lang, "select at least one project").to_string());
        }
        let mut entries = Vec::with_capacity(projects.len());
        for project in &projects {
            let base = self.bases.get(&project.name).cloned().ok_or_else(|| {
                i18n::tr(
                    lang,
                    "choose a base branch for {project}",
                    &[("project", &project.name)],
                )
            })?;
            entries.push(BuildPreviewProjectRequest {
                name: project.name.clone(),
                base,
            });
        }
        let request =
            match self.mode {
                BuildMode::Create => {
                    let name = self
                        .chosen_name
                        .clone()
                        .ok_or_else(|| i18n::t(lang, "branch name is missing").to_string())?;
                    let dir = self.scanned_dir.clone().ok_or_else(|| {
                        i18n::t(lang, "scan the source directory first").to_string()
                    })?;
                    let intent = self.intent.value.trim().to_string();
                    BuildPreviewRequest {
                        mode: "create".to_string(),
                        directory: dir.display().to_string(),
                        workspace: None,
                        name: Some(name),
                        intent: (!intent.is_empty()).then_some(intent),
                        projects: entries,
                    }
                }
                BuildMode::Add => {
                    let workspace = self
                        .workspace
                        .clone()
                        .ok_or_else(|| i18n::t(lang, "workspace is missing").to_string())?;
                    let dir = self.scanned_dir.clone().ok_or_else(|| {
                        i18n::t(lang, "scan the source directory first").to_string()
                    })?;
                    BuildPreviewRequest {
                        mode: "add".to_string(),
                        directory: dir.display().to_string(),
                        workspace: Some(workspace),
                        name: None,
                        intent: None,
                        projects: entries,
                    }
                }
            };
        self.preview_token += 1;
        self.preview_loading = true;
        self.preview = None;
        self.preview_error = None;
        self.preview_scroll = 0;
        self.error = None;
        self.step = BuildStep::Preview;
        Ok((self.preview_token, request))
    }

    pub fn apply_preview(&mut self, token: u64, preview: BuildPreview) {
        if token != self.preview_token {
            return;
        }
        self.preview_loading = false;
        self.preview = Some(preview);
        self.preview_error = None;
    }

    pub fn apply_preview_error(&mut self, token: u64, error: String) {
        if token != self.preview_token {
            return;
        }
        self.preview_loading = false;
        self.preview_error = Some(error);
    }
}

fn display_dir(path: &Path) -> String {
    util::display_path(path)
}
