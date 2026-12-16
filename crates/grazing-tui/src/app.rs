pub use crate::app::changes::Changes;
pub use crate::app::state::{Activity, LogKind, Toast, ToastKind};
use crate::data::{ShipSnapshot, Snapshot};
use crate::input::TextInput;
use crate::overlay::Overlay;
use crate::task::{self, Msg};
use crate::theme::{Appearance, SPINNER, Theme, ThemeConfig};
use grazing_client::Client;
use grazing_schema::Usage;
use grazing_schema::{ProjectDetails, WorkspaceDetails};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

mod changes;
mod command;
mod display;
mod nav;
mod state;
mod stats;
#[cfg(test)]
mod tests;

pub use command::Command;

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
    pub client: Client,
    pub workspaces: Vec<WorkspaceDetails>,
    pub job_select: HashMap<u64, Option<String>>,
    pub core_connected: bool,
    pub core_error: Option<String>,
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
    pub sidebar_override: Option<bool>,
    pub screen: (u16, u16),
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
    pub pending_handoff: Option<String>,
    pub spinner: usize,
    pub job_seq: u64,
    pub last_command: Option<String>,
    pub command_history: Vec<String>,
    pub hits: Vec<crate::hit::Hit>,
    pub mouse: (u16, u16),
    pub mouse_state: crate::select::MouseState,
    pub theme: Theme,
    pub theme_name: String,
    pub theme_config: ThemeConfig,
    pub appearance: Appearance,
    pub update: crate::update::UpdateState,
}

impl App {
    pub fn new(workspaces: Vec<WorkspaceDetails>, tx: Sender<Msg>, client: Client) -> Self {
        let cwd = std::env::current_dir().ok().map(|path| {
            crate::util::canonical(&path).unwrap_or_else(|_| crate::util::simplify_path(&path))
        });
        let selected = cwd
            .as_ref()
            .and_then(|cwd| {
                workspaces
                    .iter()
                    .filter(|workspace| cwd.starts_with(std::path::Path::new(&workspace.path)))
                    .max_by_key(|workspace| workspace.path.len())
                    .map(|workspace| workspace.id.clone())
            })
            .or_else(|| workspaces.first().map(|workspace| workspace.id.clone()));
        let project = selected.as_ref().and_then(|id| {
            let workspace = workspaces.iter().find(|workspace| &workspace.id == id)?;
            cwd.as_ref()
                .and_then(|cwd| {
                    workspace
                        .projects
                        .iter()
                        .filter(|project| cwd.starts_with(std::path::Path::new(&project.worktree)))
                        .max_by_key(|project| project.worktree.len())
                        .map(|project| project.name.clone())
                })
                .or_else(|| {
                    workspace
                        .projects
                        .first()
                        .map(|project| project.name.clone())
                })
        });
        App {
            tx,
            client,
            workspaces,
            job_select: HashMap::new(),
            core_connected: true,
            core_error: None,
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
            sidebar_override: None,
            screen: (0, 0),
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
            pending_handoff: None,
            spinner: 0,
            job_seq: 0,
            last_command: None,
            command_history: Vec::new(),
            hits: Vec::new(),
            mouse: (0, 0),
            mouse_state: crate::select::MouseState::default(),
            theme: Theme::grazing(),
            theme_name: crate::theme::DEFAULT_THEME.to_string(),
            theme_config: ThemeConfig::default(),
            appearance: Appearance::Dark,
            update: crate::update::UpdateState::new(),
        }
    }

    pub fn start(&mut self) {
        self.request_list();
        self.request_snapshot(true);
        self.request_stats(true);
        self.request_disk(true);
        self.request_update(false);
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

    pub fn update_hover(&mut self) -> bool {
        let next = if self.mouse_state.dragging() {
            None
        } else {
            crate::hit::hover(&self.hits, self.mouse.0, self.mouse.1).map(|hit| hit.action.clone())
        };
        if self.mouse_state.hover == next {
            return false;
        }
        self.mouse_state.hover = next;
        true
    }

    pub fn request_list(&mut self) {
        if self.list_loading {
            return;
        }
        self.list_loading = true;
        self.last_list = Instant::now();
        task::load_list(self.tx.clone(), self.client.clone());
        self.dirty = true;
    }

    pub fn request_snapshot(&mut self, force: bool) {
        let Some(details) = self.selected_details().cloned() else {
            return;
        };
        if self.snapshot_loading.contains(&details.id) {
            if force {
                self.snapshot_pending.insert(details.id);
            }
            return;
        }
        if !force
            && self
                .snapshots
                .get(&details.id)
                .is_some_and(|snapshot| snapshot.loaded_at.elapsed() < Duration::from_secs(6))
        {
            return;
        }
        self.snapshot_loading.insert(details.id.clone());
        self.last_snapshot_try = Instant::now();
        self.dirty = true;
        task::load_snapshot(self.tx.clone(), self.client.clone(), details, false);
    }

    pub fn request_ship(&mut self, force: bool) {
        let Some(details) = self.selected_details().cloned() else {
            return;
        };
        if self.ship_loading.contains(&details.id) {
            if force {
                self.ship_pending.insert(details.id);
            }
            return;
        }
        if !force
            && self
                .ships
                .get(&details.id)
                .is_some_and(|snapshot| snapshot.loaded_at.elapsed() < Duration::from_secs(20))
        {
            return;
        }
        self.ship_loading.insert(details.id.clone());
        self.last_ship_try = Instant::now();
        self.dirty = true;
        task::load_ship(self.tx.clone(), self.client.clone(), details);
    }

    pub fn request_diff(&mut self, reset: bool) {
        let Some(details) = self.selected_details().cloned() else {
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
            self.client.clone(),
            self.changes.request,
            details,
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
                && let Some(details) = self.selected_details().cloned()
            {
                self.changes.patch_request += 1;
                self.changes.patch_loading = true;
                task::load_patch(
                    self.tx.clone(),
                    self.client.clone(),
                    self.changes.patch_request,
                    details,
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
