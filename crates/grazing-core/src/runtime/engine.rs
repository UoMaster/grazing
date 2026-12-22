use crate::cli::Cli;
use crate::error::CoreError;
use crate::events::EventBus;
use crate::runtime::contract::{ContractState, RuntimeContract, read_contract};
use crate::runtime::health::{all_healthy, probe_all, summary_error};
use crate::runtime::log::RuntimeLogs;
use crate::runtime::status::build_status;
use crate::runtime::store::{self, StoreFile, StoredProject};
use grazing_protocol::{RuntimeLogsPayload, RuntimePayload, SnapshotPayload, event};
use grazing_schema::{RuntimePhase, RuntimeProjectStatus, WorkspaceDetails};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::Semaphore;

pub(super) struct Inner {
    pub(super) projects: HashMap<String, StoredProject>,
    pub(super) workspace_ids: HashMap<String, Vec<String>>,
}

#[derive(Clone)]
pub struct RuntimeManager {
    pub(super) cli: Cli,
    pub(super) events: EventBus,
    pub(super) store_path: Arc<PathBuf>,
    pub(super) inner: Arc<Mutex<Inner>>,
    pub(super) logs: RuntimeLogs,
    locks: Arc<Mutex<HashMap<String, Arc<Semaphore>>>>,
    recovery: Arc<tokio::sync::Mutex<bool>>,
}

#[derive(Clone, Debug)]
pub(super) struct WorkspaceContext {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) reference: String,
    pub(super) source: String,
    pub(super) source_path: PathBuf,
    pub(super) path: String,
    pub(super) repos: BTreeMap<String, String>,
}

impl RuntimeManager {
    pub fn new(cli: Cli, events: EventBus) -> anyhow::Result<Self> {
        let path = store::store_path()?;
        Ok(Self::with_store(cli, events, path))
    }

    pub fn with_store(cli: Cli, events: EventBus, store_path: PathBuf) -> Self {
        let store = store::load(&store_path);
        let inner = Inner {
            projects: store.projects.into_iter().collect(),
            workspace_ids: HashMap::new(),
        };
        Self {
            cli,
            events,
            store_path: Arc::new(store_path),
            inner: Arc::new(Mutex::new(inner)),
            logs: RuntimeLogs::default(),
            locks: Arc::new(Mutex::new(HashMap::new())),
            recovery: Arc::new(tokio::sync::Mutex::new(false)),
        }
    }

    pub async fn overview(&self) -> Result<RuntimePayload, CoreError> {
        self.ensure_recovered().await?;
        let workspaces = self.snapshot_workspaces().await?;
        let order = self.cache_workspaces(&workspaces);
        let mut sources = order;
        let persisted: Vec<String> = self
            .inner
            .lock()
            .unwrap()
            .projects
            .keys()
            .cloned()
            .collect();
        for source in persisted {
            if !sources.contains(&source) {
                sources.push(source);
            }
        }
        let mut runtimes = Vec::with_capacity(sources.len());
        for source in sources {
            let contract = read_contract(Path::new(&source));
            let (stored, ids) = {
                let inner = self.inner.lock().unwrap();
                (
                    inner.projects.get(&source).cloned().unwrap_or_default(),
                    inner
                        .workspace_ids
                        .get(&source)
                        .cloned()
                        .unwrap_or_default(),
                )
            };
            runtimes.push(build_status(&source, &contract, &stored, &ids));
        }
        Ok(RuntimePayload { runtimes })
    }

    pub async fn logs(
        &self,
        workspace_id: &str,
        limit: Option<usize>,
    ) -> Result<RuntimeLogsPayload, CoreError> {
        self.ensure_recovered().await?;
        let context = self.resolve_workspace(workspace_id).await?;
        let lines = self.logs.lines(&context.source, limit);
        Ok(RuntimeLogsPayload {
            source: context.source,
            workspace: workspace_id.to_string(),
            lines,
        })
    }

    pub async fn recover(&self) -> Result<(), CoreError> {
        self.ensure_recovered().await
    }

    pub async fn health_loop(self) {
        let mut interval = tokio::time::interval(Duration::from_secs(4));
        interval.tick().await;
        loop {
            interval.tick().await;
            self.refresh_active().await;
        }
    }

    pub(super) async fn ensure_recovered(&self) -> Result<(), CoreError> {
        let mut recovered = self.recovery.lock().await;
        if *recovered {
            return Ok(());
        }
        self.recover_inner().await;
        *recovered = true;
        Ok(())
    }

    async fn recover_inner(&self) {
        let workspaces = self.snapshot_workspaces().await.unwrap_or_default();
        self.cache_workspaces(&workspaces);
        let sources: Vec<String> = self
            .inner
            .lock()
            .unwrap()
            .projects
            .keys()
            .cloned()
            .collect();
        let mut updates: Vec<(String, RuntimeContract, StoredProject)> = Vec::new();
        let mut changed = false;
        for source in sources {
            let contract = read_contract(Path::new(&source));
            let mut stored = self
                .inner
                .lock()
                .unwrap()
                .projects
                .get(&source)
                .cloned()
                .unwrap_or_default();
            let original = stored.clone();
            let was_degraded = stored.phase == RuntimePhase::Degraded;
            match stored.phase {
                RuntimePhase::Switching => {
                    stored.phase = RuntimePhase::Failed;
                    stored.last_error = Some("Core restarted during switch".to_string());
                }
                RuntimePhase::Stopping => {
                    stored.phase = RuntimePhase::Failed;
                    stored.active = None;
                    stored.services.clear();
                    stored.verify = None;
                    stored.switched_at = None;
                    stored.last_error = Some("Core restarted during stop".to_string());
                }
                _ => {}
            }
            stored.pending = None;
            match &contract {
                ContractState::Ready(contract) => {
                    if stored.active.is_some() {
                        let timeout = Duration::from_secs(contract.health_timeout.max(1));
                        let statuses = probe_all(&contract.service_specs(), timeout).await;
                        stored.services = statuses.clone();
                        stored.checked_at = Some(now_millis());
                        if all_healthy(&statuses) {
                            stored.phase = RuntimePhase::Running;
                            if was_degraded
                                && stored
                                    .last_error
                                    .as_deref()
                                    .is_some_and(|error| error.starts_with("unhealthy services"))
                            {
                                stored.last_error = None;
                            }
                        } else {
                            stored.phase = RuntimePhase::Degraded;
                            if stored.last_error.is_none() {
                                stored.last_error = summary_error(&statuses);
                            }
                        }
                    } else {
                        stored.phase = RuntimePhase::Stopped;
                        stored.services.clear();
                        stored.verify = None;
                        stored.switched_at = None;
                    }
                }
                _ => {
                    stored.phase = RuntimePhase::Stopped;
                    stored.active = None;
                    stored.services.clear();
                    stored.verify = None;
                    stored.switched_at = None;
                }
            }
            if stored != original {
                self.inner
                    .lock()
                    .unwrap()
                    .projects
                    .insert(source.clone(), stored.clone());
                changed = true;
            }
            if let ContractState::Ready(contract) = contract {
                updates.push((source, contract, stored));
            }
        }
        if changed {
            self.save_store();
        }
        for (source, contract, _) in updates {
            self.emit(&source, &ContractState::Ready(contract));
        }
    }

    async fn refresh_active(&self) {
        let candidates: Vec<(String, RuntimeContract, StoredProject)> = {
            let inner = self.inner.lock().unwrap();
            inner
                .projects
                .iter()
                .filter_map(|(source, stored)| {
                    if !matches!(stored.phase, RuntimePhase::Running | RuntimePhase::Degraded)
                        || stored.active.is_none()
                    {
                        return None;
                    }
                    match read_contract(Path::new(source)) {
                        ContractState::Ready(contract) => {
                            Some((source.clone(), contract, stored.clone()))
                        }
                        _ => None,
                    }
                })
                .collect()
        };
        let mut changed = false;
        let mut updates = Vec::new();
        for (source, contract, stored) in candidates {
            let timeout = Duration::from_secs(contract.health_timeout.clamp(1, 2));
            let statuses = probe_all(&contract.service_specs(), timeout).await;
            let active_id = stored
                .active
                .as_ref()
                .map(|active| active.workspace_id.clone())
                .unwrap_or_default();
            let phase = if all_healthy(&statuses) {
                RuntimePhase::Running
            } else {
                RuntimePhase::Degraded
            };
            let applied = {
                let mut inner = self.inner.lock().unwrap();
                let Some(current) = inner.projects.get_mut(&source) else {
                    continue;
                };
                let same_active = current
                    .active
                    .as_ref()
                    .is_some_and(|active| active.workspace_id == active_id);
                if !matches!(
                    current.phase,
                    RuntimePhase::Running | RuntimePhase::Degraded
                ) || !same_active
                {
                    continue;
                }
                let changed_state = current.phase != phase || current.services != statuses;
                if changed_state {
                    let was_degraded = current.phase == RuntimePhase::Degraded;
                    current.phase = phase;
                    current.services = statuses;
                    current.checked_at = Some(now_millis());
                    if phase == RuntimePhase::Degraded {
                        current.last_error = summary_error(&current.services);
                    } else if was_degraded
                        && current
                            .last_error
                            .as_deref()
                            .is_some_and(|error| error.starts_with("unhealthy services"))
                    {
                        current.last_error = None;
                    }
                }
                changed_state
            };
            if applied {
                changed = true;
                updates.push((source, contract));
            }
        }
        if changed {
            self.save_store();
            for (source, contract) in updates {
                self.emit(&source, &ContractState::Ready(contract));
            }
        }
    }

    pub(super) async fn snapshot_workspaces(&self) -> Result<Vec<WorkspaceDetails>, CoreError> {
        let value = self
            .cli
            .json(["api", "snapshot"])
            .await
            .map_err(CoreError::from)?;
        let payload: SnapshotPayload =
            serde_json::from_value(value).map_err(CoreError::internal)?;
        Ok(payload.workspaces)
    }

    pub(super) async fn resolve_workspace(
        &self,
        workspace_id: &str,
    ) -> Result<WorkspaceContext, CoreError> {
        let workspaces = self.snapshot_workspaces().await?;
        self.cache_workspaces(&workspaces);
        let details = workspaces
            .into_iter()
            .find(|workspace| workspace.id == workspace_id)
            .ok_or_else(|| {
                CoreError::not_found(
                    "workspace_not_found",
                    format!("workspace {workspace_id} does not exist"),
                )
            })?;
        Ok(context_from_details(&details))
    }

    fn cache_workspaces(&self, workspaces: &[WorkspaceDetails]) -> Vec<String> {
        let mut order = Vec::new();
        let mut map: HashMap<String, Vec<String>> = HashMap::new();
        for workspace in workspaces {
            let source = canonical_source(&workspace.source);
            if !map.contains_key(&source) {
                order.push(source.clone());
            }
            map.entry(source).or_default().push(workspace.id.clone());
        }
        self.inner.lock().unwrap().workspace_ids = map;
        order
    }

    pub(super) fn lock_for(&self, source: &str) -> Arc<Semaphore> {
        let mut locks = self.locks.lock().unwrap();
        locks
            .entry(source.to_string())
            .or_insert_with(|| Arc::new(Semaphore::new(1)))
            .clone()
    }

    pub(super) fn save_store(&self) {
        let store = StoreFile {
            version: 1,
            projects: self
                .inner
                .lock()
                .unwrap()
                .projects
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        };
        let _ = store::save(&self.store_path, &store);
    }

    pub(super) fn emit(&self, source: &str, contract: &ContractState) {
        let inner = self.inner.lock().unwrap();
        let Some(stored) = inner.projects.get(source) else {
            return;
        };
        let ids = inner.workspace_ids.get(source).cloned().unwrap_or_default();
        let status = build_status(source, contract, stored, &ids);
        drop(inner);
        self.events.publish(event::RUNTIME_UPDATED, &status);
    }

    pub(super) fn status_of(&self, source: &str, contract: &ContractState) -> RuntimeProjectStatus {
        let inner = self.inner.lock().unwrap();
        let stored = inner.projects.get(source).cloned().unwrap_or_default();
        let ids = inner.workspace_ids.get(source).cloned().unwrap_or_default();
        build_status(source, contract, &stored, &ids)
    }

    pub(super) fn log_system(&self, source: &str, text: impl Into<String>) {
        self.logs.push(&self.events, source, "system", text.into());
    }

    pub(super) fn register_workspace_id(&self, source: &str, workspace_id: &str) {
        let mut inner = self.inner.lock().unwrap();
        let ids = inner.workspace_ids.entry(source.to_string()).or_default();
        if !ids.iter().any(|id| id == workspace_id) {
            ids.push(workspace_id.to_string());
        }
    }
}

pub(super) fn context_from_details(details: &WorkspaceDetails) -> WorkspaceContext {
    let source_path = canonical_path(Path::new(&details.source));
    let source = source_path.to_string_lossy().to_string();
    let repos = details
        .projects
        .iter()
        .map(|project| (project.name.clone(), project.worktree.clone()))
        .collect();
    WorkspaceContext {
        id: details.id.clone(),
        name: details.name.clone(),
        reference: details.reference.clone(),
        source,
        source_path,
        path: details.path.clone(),
        repos,
    }
}

pub(super) fn canonical_source(source: &str) -> String {
    canonical_path(Path::new(source))
        .to_string_lossy()
        .to_string()
}

pub(super) fn canonical_path(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

pub(super) fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

pub(super) fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}
