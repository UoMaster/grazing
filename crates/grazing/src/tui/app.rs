use crate::details::{ProjectDetails, WorkspaceDetails};
use crate::registry::{Registry, WorkspaceRecord};
pub use crate::tui::app::state::{Activity, Changes, LogKind, Toast, ToastKind};
use crate::tui::data::{DiffMode, ShipSnapshot, Snapshot};
use crate::tui::input::TextInput;
use crate::tui::overlay::Overlay;
use crate::tui::task::{self, Msg};
use crate::tui::theme::SPINNER;
use crate::usage::Usage;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

mod display;
mod nav;
mod state;
mod stats;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Overview,
    Changes,
    Activity,
    Ship,
}

impl View {
    pub fn index(self) -> usize {
        match self {
            View::Overview => 0,
            View::Changes => 1,
            View::Activity => 2,
            View::Ship => 3,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            View::Overview => "overview",
            View::Changes => "changes",
            View::Activity => "activity",
            View::Ship => "ship",
        }
    }

    pub fn next(self) -> Self {
        match self {
            View::Overview => View::Changes,
            View::Changes => View::Activity,
            View::Activity => View::Ship,
            View::Ship => View::Overview,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            View::Overview => View::Ship,
            View::Changes => View::Overview,
            View::Activity => View::Changes,
            View::Ship => View::Activity,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Sidebar,
    Main,
}

#[derive(Clone)]
pub enum Command {
    NewWorkspace,
    AddProject,
    RemoveWorkspace,
    RemoveProject(String),
    SyncWorkspace,
    SyncProject(String),
    SyncContinue,
    SyncAbort,
    ShipWorkspace,
    CheckWorkspace,
    LandWorkspace,
    Run,
    RunInProject(String),
    OpenChanges(Option<String>),
    OpenOverview,
    OpenActivity,
    Refresh,
    CopyWorkspacePath,
    CopyProjectPath(String),
    OpenWorkspacePath,
    OpenProjectPath(String),
    Help,
    Palette,
    Quit,
    SelectWorkspace(String),
    SelectProject { workspace: String, project: String },
    SetDiffMode(DiffMode),
    CancelJob,
}

pub struct SideGroup {
    pub key: String,
    pub label: String,
    pub count: usize,
    pub collapsed: bool,
}

pub enum SideRow {
    Group(SideGroup),
    Workspace(String),
}

pub struct App {
    pub tx: Sender<Msg>,
    pub registry: Registry,
    pub workspaces: Vec<WorkspaceDetails>,
    pub snapshots: HashMap<String, Snapshot>,
    pub snapshot_loading: HashSet<String>,
    pub snapshot_pending: HashSet<String>,
    pub snapshot_errors: HashMap<String, String>,
    pub ships: HashMap<String, ShipSnapshot>,
    pub ship_loading: HashSet<String>,
    pub ship_pending: HashSet<String>,
    pub ship_errors: HashMap<String, String>,
    pub selected: Option<String>,
    pub project: Option<String>,
    pub focus: Focus,
    pub view: View,
    pub overlays: Vec<Overlay>,
    pub sidebar_collapsed: HashSet<String>,
    pub sidebar_scroll: usize,
    pub overview_scroll: usize,
    pub ship_scroll: usize,
    pub sidebar_filter: TextInput,
    pub filter_active: bool,
    pub sidebar_visible: bool,
    pub changes: Changes,
    pub activity: Activity,
    pub toast: Option<Toast>,
    pub dirty: bool,
    pub quit: bool,
    pub list_loading: bool,
    pub last_list: Instant,
    pub usage: Usage,
    pub stats_ready: bool,
    pub stats_loading: bool,
    pub stats_at: Instant,
    pub last_stats: Instant,
    pub stats_cpu: Option<f32>,
    pub disk_ready: bool,
    pub disk_loading: bool,
    pub last_disk: Instant,
    pub last_snapshot_try: Instant,
    pub last_ship_try: Instant,
    pub pending_select_ref: Option<String>,
    pub spinner: usize,
    pub job_seq: u64,
    pub last_command: Option<String>,
    pub command_history: Vec<String>,
    pub hits: Vec<crate::tui::hit::Hit>,
    pub mouse: (u16, u16),
}

impl App {
    pub fn new(registry: Registry, tx: Sender<Msg>) -> Self {
        let workspaces = registry
            .workspaces
            .iter()
            .map(|record| crate::tui::data::from_record(record, record.path.is_dir()))
            .collect::<Vec<_>>();
        let cwd_id = crate::workspace::from_cwd()
            .ok()
            .flatten()
            .and_then(|path| {
                crate::registry::find(&registry, &path.to_string_lossy())
                    .ok()
                    .and_then(|matches| matches.first().map(|record| record.id.clone()))
            });
        let selected = cwd_id
            .filter(|id| workspaces.iter().any(|workspace| &workspace.id == id))
            .or_else(|| workspaces.first().map(|workspace| workspace.id.clone()));
        let project = selected.as_ref().and_then(|id| {
            workspaces
                .iter()
                .find(|workspace| &workspace.id == id)
                .and_then(|workspace| {
                    workspace
                        .projects
                        .first()
                        .map(|project| project.name.clone())
                })
        });
        App {
            tx,
            registry,
            workspaces,
            snapshots: HashMap::new(),
            snapshot_loading: HashSet::new(),
            snapshot_pending: HashSet::new(),
            snapshot_errors: HashMap::new(),
            ships: HashMap::new(),
            ship_loading: HashSet::new(),
            ship_pending: HashSet::new(),
            ship_errors: HashMap::new(),
            selected,
            project,
            focus: Focus::Sidebar,
            view: View::Overview,
            overlays: Vec::new(),
            sidebar_collapsed: HashSet::new(),
            sidebar_scroll: 0,
            overview_scroll: 0,
            ship_scroll: 0,
            sidebar_filter: TextInput::default(),
            filter_active: false,
            sidebar_visible: true,
            changes: Changes::new(),
            activity: Activity {
                follow: true,
                ..Activity::default()
            },
            toast: None,
            dirty: true,
            quit: false,
            list_loading: false,
            last_list: Instant::now(),
            usage: Usage::default(),
            stats_ready: false,
            stats_loading: false,
            stats_at: Instant::now(),
            last_stats: Instant::now(),
            stats_cpu: None,
            disk_ready: false,
            disk_loading: false,
            last_disk: Instant::now(),
            last_snapshot_try: Instant::now(),
            last_ship_try: Instant::now(),
            pending_select_ref: None,
            spinner: 0,
            job_seq: 0,
            last_command: None,
            command_history: Vec::new(),
            hits: Vec::new(),
            mouse: (0, 0),
        }
    }

    pub fn start(&mut self) {
        self.request_list();
        self.request_snapshot(true);
        self.request_stats(true);
        self.request_disk(true);
    }

    pub fn selected_record(&self) -> Option<&WorkspaceRecord> {
        let id = self.selected.as_deref()?;
        self.registry
            .workspaces
            .iter()
            .find(|record| record.id == id)
    }

    pub fn selected_details(&self) -> Option<&WorkspaceDetails> {
        let id = self.selected.as_deref()?;
        self.workspaces.iter().find(|workspace| workspace.id == id)
    }

    pub fn workspace_by_id(&self, id: &str) -> Option<&WorkspaceDetails> {
        self.workspaces.iter().find(|workspace| workspace.id == id)
    }

    pub fn selected_snapshot(&self) -> Option<&Snapshot> {
        let id = self.selected.as_deref()?;
        self.snapshots.get(id)
    }

    pub fn selected_ship(&self) -> Option<&ShipSnapshot> {
        let id = self.selected.as_deref()?;
        self.ships.get(id)
    }

    pub fn selected_project(&self) -> Option<&ProjectDetails> {
        let name = self.project.as_deref()?;
        self.selected_details()?
            .projects
            .iter()
            .find(|project| project.name == name)
    }

    pub fn spinner(&self) -> &'static str {
        SPINNER[self.spinner % SPINNER.len()]
    }

    pub fn toast(&mut self, kind: ToastKind, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            kind,
            created: Instant::now(),
        });
        self.dirty = true;
    }

    pub fn request_list(&mut self) {
        if self.list_loading {
            return;
        }
        self.list_loading = true;
        self.last_list = Instant::now();
        task::load_list(self.tx.clone());
        self.dirty = true;
    }

    pub fn request_snapshot(&mut self, force: bool) {
        let Some(record) = self.selected_record().cloned() else {
            return;
        };
        if self.snapshot_loading.contains(&record.id) {
            if force {
                self.snapshot_pending.insert(record.id);
            }
            return;
        }
        if !force
            && self
                .snapshots
                .get(&record.id)
                .is_some_and(|snapshot| snapshot.loaded_at.elapsed() < Duration::from_secs(6))
        {
            return;
        }
        self.snapshot_loading.insert(record.id.clone());
        self.last_snapshot_try = Instant::now();
        self.dirty = true;
        task::load_snapshot(self.tx.clone(), record);
    }

    pub fn request_ship(&mut self, force: bool) {
        let Some(record) = self.selected_record().cloned() else {
            return;
        };
        if self.ship_loading.contains(&record.id) {
            if force {
                self.ship_pending.insert(record.id);
            }
            return;
        }
        if !force
            && self
                .ships
                .get(&record.id)
                .is_some_and(|snapshot| snapshot.loaded_at.elapsed() < Duration::from_secs(20))
        {
            return;
        }
        self.ship_loading.insert(record.id.clone());
        self.last_ship_try = Instant::now();
        self.dirty = true;
        task::load_ship(self.tx.clone(), record);
    }

    pub fn request_diff(&mut self, reset: bool) {
        let Some(record) = self.selected_record().cloned() else {
            self.toast(ToastKind::Error, "no workspace selected");
            return;
        };
        if !reset && self.changes.loading {
            return;
        }
        if !reset
            && self
                .changes
                .snapshot
                .as_ref()
                .is_some_and(|snapshot| snapshot.loaded_at.elapsed() < Duration::from_secs(15))
        {
            return;
        }
        if reset {
            self.changes.reset();
        }
        self.changes.request += 1;
        self.changes.loading = true;
        self.changes.error = None;
        self.dirty = true;
        task::load_diff(
            self.tx.clone(),
            self.changes.request,
            record,
            self.changes.mode,
        );
    }

    pub fn refresh(&mut self) {
        self.request_list();
        self.request_snapshot(true);
        self.request_stats(true);
        self.request_disk(true);
        if self.view == View::Changes {
            self.request_diff(true);
        }
        if self.view == View::Ship {
            self.request_ship(true);
        }
        self.toast(ToastKind::Info, "refreshing");
    }

    pub fn tick(&mut self) {
        self.spinner = self.spinner.wrapping_add(1);
        let mut dirty = false;
        if self
            .toast
            .as_ref()
            .is_some_and(|toast| toast.created.elapsed() > Duration::from_millis(3600))
        {
            self.toast = None;
            dirty = true;
        }
        if self.overlays.is_empty() && !self.activity.running() {
            if self.last_snapshot_try.elapsed() > Duration::from_secs(10)
                && self
                    .selected_snapshot()
                    .is_none_or(|snapshot| snapshot.loaded_at.elapsed() > Duration::from_secs(10))
            {
                self.request_snapshot(false);
            }
            if self.last_list.elapsed() > Duration::from_secs(120) {
                self.request_list();
            }
            if self.last_disk.elapsed() > Duration::from_secs(180) {
                self.request_disk(false);
            }
        }
        if self.last_stats.elapsed() > Duration::from_secs(5) {
            self.request_stats(false);
        }
        if self.view == View::Ship
            && self.overlays.is_empty()
            && !self.activity.running()
            && self.last_ship_try.elapsed() > Duration::from_secs(30)
            && self
                .selected_ship()
                .is_none_or(|snapshot| snapshot.loaded_at.elapsed() > Duration::from_secs(60))
        {
            self.request_ship(false);
        }
        if let Some((key, due)) = self.changes.patch_due.clone()
            && Instant::now() >= due
        {
            self.changes.patch_due = None;
            if self.changes.patch_key.as_ref() == Some(&key)
                && let Some(record) = self.selected_record().cloned()
            {
                self.changes.patch_request += 1;
                self.changes.patch_loading = true;
                task::load_patch(
                    self.tx.clone(),
                    self.changes.patch_request,
                    record,
                    self.changes.mode,
                    key.project.clone(),
                    key.path.clone(),
                );
            }
            dirty = true;
        }
        let build_active = self.overlays.iter().any(|overlay| {
            matches!(
                overlay,
                Overlay::Build(state)
                    if state.scan_loading || state.branches_loading || state.name.loading
            )
        });
        let active = self.activity.running()
            || self.list_loading
            || !self.snapshot_loading.is_empty()
            || self.changes.loading
            || self.changes.patch_loading
            || build_active
            || self.toast.is_some();
        self.dirty |= dirty || active;
    }
}

impl Drop for App {
    fn drop(&mut self) {
        if let Some(pid) = self.activity.job.as_ref().and_then(|job| job.pid) {
            task::cancel(pid);
        }
    }
}
