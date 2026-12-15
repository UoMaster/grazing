mod run;
mod state;
mod tree;

pub use state::JobStore;

use crate::cli::Cli;
use crate::error::CoreError;
use crate::events::EventBus;
use grazing_schema::{JobRequest, JobSnapshot, JobStatus, LogLine};
use state::{JobInner, now_millis};
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const ALLOWED: &[&str] = &[
    "add", "checks", "commit", "create", "diff", "exec", "land", "pr", "push", "remove", "ship",
    "status", "sync", "upgrade", "usage", "ws",
];

#[derive(Clone)]
pub struct JobManager {
    cli: Cli,
    events: EventBus,
    store: JobStore,
    sequence: Arc<AtomicU64>,
    active: Arc<Mutex<HashSet<String>>>,
    upgrading: Arc<AtomicBool>,
}

impl JobManager {
    pub fn new(cli: Cli, events: EventBus) -> Self {
        Self {
            cli,
            events,
            store: JobStore::default(),
            sequence: Arc::new(AtomicU64::new(1)),
            active: Arc::new(Mutex::new(HashSet::new())),
            upgrading: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn start(&self, request: JobRequest) -> Result<JobSnapshot, CoreError> {
        validate(&request)?;
        let upgrading = request.args[0] == "upgrade";
        let mut active = self.active.lock().unwrap();
        if upgrading {
            let busy = self
                .store
                .snapshots()
                .iter()
                .any(|job| matches!(job.status, JobStatus::Queued | JobStatus::Running));
            if busy || self.upgrading.load(Ordering::Acquire) {
                return Err(CoreError::conflict(
                    "core_busy",
                    "core has active jobs; finish or cancel them before upgrading",
                ));
            }
            self.upgrading.store(true, Ordering::Release);
        } else if self.upgrading.load(Ordering::Acquire) {
            return Err(CoreError::conflict(
                "core_busy",
                "core is upgrading; try again when it finishes",
            ));
        }
        if let Some(workspace) = &request.workspace
            && !active.insert(workspace.clone())
        {
            if upgrading {
                self.upgrading.store(false, Ordering::Release);
            }
            return Err(CoreError::conflict(
                "workspace_busy",
                format!("workspace {workspace} already has a running job"),
            ));
        }
        drop(active);
        let sequence = self.sequence.fetch_add(1, Ordering::Relaxed);
        let id = format!("{}-{sequence}", now_millis());
        let title = request
            .title
            .clone()
            .filter(|title| !title.trim().is_empty())
            .unwrap_or_else(|| request.args.join(" "));
        let snapshot = JobSnapshot {
            id: id.clone(),
            client_id: request.client_id,
            workspace: request.workspace.clone(),
            title,
            status: JobStatus::Queued,
            pid: None,
            started_at: now_millis(),
            finished_at: None,
            exit_code: None,
            error: None,
        };
        let inner = Arc::new(Mutex::new(JobInner::new(snapshot.clone())));
        self.store.insert(id.clone(), inner.clone());
        self.events.publish("job.queued", &snapshot);
        let cli = self.cli.clone();
        let events = self.events.clone();
        let args = request.args;
        let active = self.active.clone();
        let workspace = request.workspace;
        let upgrade_state = self.upgrading.clone();
        tokio::spawn(async move {
            let _ = run::run(cli, events, id, inner, args).await;
            if upgrading {
                upgrade_state.store(false, Ordering::Release);
            }
            if let Some(workspace) = workspace {
                active.lock().unwrap().remove(&workspace);
            }
        });
        Ok(snapshot)
    }

    pub fn list(&self) -> Vec<JobSnapshot> {
        self.store.snapshots()
    }

    pub fn get(&self, id: &str) -> Option<JobSnapshot> {
        let inner = self.store.get(id)?;
        inner.lock().ok().map(|inner| inner.snapshot.clone())
    }

    pub fn log(&self, id: &str) -> Option<Vec<LogLine>> {
        self.store.logs(id)
    }

    pub fn cancel(&self, id: &str) -> Result<JobSnapshot, CoreError> {
        let inner = self.store.get(id).ok_or_else(|| {
            CoreError::not_found("job_not_found", format!("job {id} does not exist"))
        })?;
        let (pid, snapshot) = {
            let mut inner = inner.lock().unwrap();
            inner.cancel_requested = true;
            (inner.snapshot.pid, inner.snapshot.clone())
        };
        let pid = pid.ok_or_else(|| {
            CoreError::bad_request("job_not_running", format!("job {id} is not running"))
        })?;
        run::terminate(pid);
        Ok(snapshot)
    }
}

fn validate(request: &JobRequest) -> Result<(), CoreError> {
    if request.args.is_empty() {
        return Err(CoreError::bad_request(
            "invalid_job",
            "job args cannot be empty",
        ));
    }
    if request.args.len() > 64 {
        return Err(CoreError::bad_request(
            "invalid_job",
            "job args are too long",
        ));
    }
    let command = request.args[0].as_str();
    if !ALLOWED.contains(&command) {
        return Err(CoreError::bad_request(
            "invalid_job",
            format!("command {command} cannot run as a job"),
        ));
    }
    if command == "ws"
        && !matches!(
            request.args.get(1).map(String::as_str),
            Some("ls" | "show" | "rm")
        )
    {
        return Err(CoreError::bad_request(
            "invalid_job",
            "only ws ls, ws show and ws rm can run as jobs",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(args: &[&str]) -> JobRequest {
        JobRequest {
            workspace: None,
            title: None,
            client_id: None,
            args: args.iter().map(|arg| arg.to_string()).collect(),
        }
    }

    #[test]
    fn rejects_unknown_commands() {
        assert!(validate(&request(&["serve"])).is_err());
        assert!(validate(&request(&["ws", "other"])).is_err());
        assert!(validate(&request(&["status"])).is_ok());
        assert!(validate(&request(&["ws", "show"])).is_ok());
        assert!(validate(&request(&["ws", "rm", "demo", "--yes"])).is_ok());
        assert!(validate(&request(&["upgrade"])).is_ok());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn rejects_a_second_job_in_the_same_workspace() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let script = directory.path().join("fake-grazing");
        std::fs::write(&script, "#!/bin/sh\nsleep 1\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let manager = JobManager::new(Cli::new(script), EventBus::new(16));
        let first = manager
            .start(JobRequest {
                workspace: Some("demo".to_string()),
                title: Some("first".to_string()),
                client_id: Some(1),
                args: vec!["usage".to_string()],
            })
            .unwrap();
        let second = manager.start(JobRequest {
            workspace: Some("demo".to_string()),
            title: Some("second".to_string()),
            client_id: Some(2),
            args: vec!["usage".to_string()],
        });
        assert!(second.is_err());
        assert!(manager.start(request(&["upgrade"])).is_err());
        let _ = manager.cancel(&first.id);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn rejects_other_jobs_while_upgrading() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let script = directory.path().join("fake-grazing");
        std::fs::write(&script, "#!/bin/sh\nsleep 1\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let manager = JobManager::new(Cli::new(script), EventBus::new(16));
        let upgrade = manager.start(request(&["upgrade"])).unwrap();
        assert!(manager.start(request(&["usage"])).is_err());
        let _ = manager.cancel(&upgrade.id);
    }
}
