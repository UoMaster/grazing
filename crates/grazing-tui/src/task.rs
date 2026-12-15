use crate::data::{DiffMode, DiffSnapshot, PatchKey, ShipSnapshot, Snapshot};
use anyhow::{Context, Result};
use grazing_client::{Client, Event};
use grazing_schema::{JobRequest, JobStatus, Project, WorkspaceDetails};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub enum LineLevel {
    Output,
    Stderr,
}

pub struct JobSpec {
    pub id: u64,
    pub workspace: Option<String>,
    pub title: String,
    pub args: Vec<String>,
    pub select_ref: Option<String>,
}

#[allow(clippy::large_enum_variant)]
pub enum Msg {
    ListLoaded {
        workspaces: Vec<WorkspaceDetails>,
        warnings: Vec<String>,
    },
    ListFailed(String),
    StatsLoaded {
        runtime: grazing_schema::RuntimeUsage,
        memory: grazing_schema::MemoryUsage,
    },
    DiskLoaded {
        disk: grazing_schema::DiskUsage,
    },
    SnapshotLoaded {
        workspace: String,
        snapshot: Snapshot,
    },
    SnapshotFailed {
        workspace: String,
        error: String,
    },
    ShipLoaded {
        workspace: String,
        snapshot: ShipSnapshot,
    },
    ShipFailed {
        workspace: String,
        error: String,
    },
    DiffLoaded {
        request: u64,
        workspace: String,
        mode: DiffMode,
        snapshot: DiffSnapshot,
    },
    DiffFailed {
        request: u64,
        workspace: String,
        error: String,
    },
    PatchLoaded {
        request: u64,
        key: PatchKey,
        text: String,
    },
    PatchFailed {
        request: u64,
        key: PatchKey,
        error: String,
    },
    ScanLoaded {
        token: u64,
        dir: PathBuf,
        projects: Vec<Project>,
    },
    ScanFailed {
        token: u64,
        error: String,
    },
    BranchesLoaded {
        token: u64,
        branches: HashMap<String, Vec<String>>,
    },
    BranchesFailed {
        token: u64,
        error: String,
    },
    SuggestLoaded {
        token: u64,
        names: Vec<String>,
    },
    SuggestFailed {
        token: u64,
        error: String,
    },
    JobQueued {
        id: u64,
        remote: String,
        select_ref: Option<String>,
    },
    JobStarted {
        id: u64,
        remote: String,
        pid: Option<u32>,
    },
    JobLine {
        id: u64,
        text: String,
        level: LineLevel,
    },
    JobDone {
        id: u64,
        ok: bool,
        code: Option<i32>,
        duration: Duration,
        error: Option<String>,
    },
    JobRejected {
        id: u64,
        error: String,
    },
    AgentToolsLoaded {
        tools: Vec<grazing_schema::AgentTool>,
    },
    AgentToolsFailed {
        error: String,
    },
    AgentAttached {
        attachment: grazing_schema::AgentAttachment,
    },
    AgentAttachFailed {
        error: String,
    },
    AgentOpened {
        label: String,
        name: String,
        method: String,
        error: Option<String>,
    },
    CoreConnected,
    CoreDisconnected(String),
    WorkspaceUpdated {
        id: String,
    },
}

pub fn load_list(tx: Sender<Msg>, client: Client) {
    std::thread::spawn(move || {
        let message = match client.snapshot() {
            Ok(snapshot) => Msg::ListLoaded {
                workspaces: snapshot.workspaces,
                warnings: snapshot.warnings,
            },
            Err(error) => Msg::ListFailed(format!("{error:#}")),
        };
        let _ = tx.send(message);
    });
}

pub fn load_snapshot(tx: Sender<Msg>, client: Client, details: WorkspaceDetails, fetch: bool) {
    std::thread::spawn(move || {
        let workspace = details.id.clone();
        let message = match client.status(&workspace, fetch) {
            Ok(output) => Msg::SnapshotLoaded {
                workspace,
                snapshot: Snapshot {
                    details,
                    projects: output.projects,
                    summary: output.summary,
                    loaded_at: Instant::now(),
                },
            },
            Err(error) => Msg::SnapshotFailed {
                workspace,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_ship(tx: Sender<Msg>, client: Client, details: WorkspaceDetails) {
    std::thread::spawn(move || {
        let workspace = details.id.clone();
        let message = match client.checks(&workspace) {
            Ok(output) => Msg::ShipLoaded {
                workspace,
                snapshot: ShipSnapshot {
                    projects: output.projects,
                    summary: output.summary,
                    loaded_at: Instant::now(),
                },
            },
            Err(error) => Msg::ShipFailed {
                workspace,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_diff(
    tx: Sender<Msg>,
    client: Client,
    request: u64,
    details: WorkspaceDetails,
    mode: DiffMode,
) {
    std::thread::spawn(move || {
        let workspace = details.id.clone();
        let message = match client.diff(&workspace, mode) {
            Ok(output) => Msg::DiffLoaded {
                request,
                workspace,
                mode,
                snapshot: DiffSnapshot {
                    files: output.files,
                    errors: output.errors,
                    loaded_at: Instant::now(),
                },
            },
            Err(error) => Msg::DiffFailed {
                request,
                workspace,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_patch(
    tx: Sender<Msg>,
    client: Client,
    request: u64,
    details: WorkspaceDetails,
    mode: DiffMode,
    project: String,
    path: String,
) {
    std::thread::spawn(move || {
        let key = PatchKey::new(mode, &project, &path);
        let message = match client.patch(&details.id, mode, &project, &path) {
            Ok(text) => Msg::PatchLoaded { request, key, text },
            Err(error) => Msg::PatchFailed {
                request,
                key,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_stats(tx: Sender<Msg>, client: Client) {
    std::thread::spawn(move || {
        if let Ok(usage) = client.usage(false) {
            let _ = tx.send(Msg::StatsLoaded {
                runtime: usage.runtime,
                memory: usage.memory,
            });
        }
    });
}

pub fn load_disk(tx: Sender<Msg>, client: Client) {
    std::thread::spawn(move || {
        if let Ok(usage) = client.usage(true) {
            let _ = tx.send(Msg::DiskLoaded { disk: usage.disk });
        }
    });
}

pub fn scan_projects(tx: Sender<Msg>, client: Client, token: u64, directory: PathBuf) {
    std::thread::spawn(move || {
        let message = match client.scan(&directory) {
            Ok(output) => Msg::ScanLoaded {
                token,
                dir: output.directory,
                projects: output.projects,
            },
            Err(error) => Msg::ScanFailed {
                token,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_branches(
    tx: Sender<Msg>,
    client: Client,
    token: u64,
    directory: PathBuf,
    projects: Vec<String>,
) {
    std::thread::spawn(move || {
        let message = match client.branches(&directory, &projects) {
            Ok(branches) => Msg::BranchesLoaded { token, branches },
            Err(error) => Msg::BranchesFailed {
                token,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn suggest_names(
    tx: Sender<Msg>,
    client: Client,
    token: u64,
    description: String,
    projects: Vec<String>,
    avoid: Vec<String>,
) {
    std::thread::spawn(move || {
        let message = match client.suggest(&description, &projects, &avoid) {
            Ok(names) => Msg::SuggestLoaded { token, names },
            Err(error) => Msg::SuggestFailed {
                token,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_agent_tools(tx: Sender<Msg>, client: Client) {
    std::thread::spawn(move || {
        let message = match client.agent_tools() {
            Ok(tools) => Msg::AgentToolsLoaded { tools },
            Err(error) => Msg::AgentToolsFailed {
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn attach_agent(tx: Sender<Msg>, client: Client, tool: String, path: String, name: String) {
    std::thread::spawn(move || {
        let message = match client.agent_attach(&tool, &path, &name) {
            Ok(attachment) => Msg::AgentAttached { attachment },
            Err(error) => Msg::AgentAttachFailed {
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn open_agent(
    tx: Sender<Msg>,
    client: Client,
    tool: String,
    path: String,
    label: String,
    name: String,
) {
    std::thread::spawn(move || {
        let message = match client.agent_open(&tool, &path) {
            Ok(activation) => Msg::AgentOpened {
                label,
                name,
                method: activation.method,
                error: None,
            },
            Err(error) => Msg::AgentOpened {
                label,
                name,
                method: String::new(),
                error: Some(format!("{error:#}")),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn run_job(tx: Sender<Msg>, client: Client, spec: JobSpec) {
    std::thread::spawn(move || {
        let request = JobRequest {
            workspace: spec.workspace,
            title: Some(spec.title.clone()),
            client_id: Some(spec.id),
            args: spec.args,
        };
        let message = match client.start_job(request) {
            Ok(snapshot) => Msg::JobQueued {
                id: spec.id,
                remote: snapshot.id,
                select_ref: spec.select_ref,
            },
            Err(error) => Msg::JobRejected {
                id: spec.id,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn cancel(client: &Client, remote: &str) -> Result<()> {
    client.cancel_job(remote)
}

pub fn spawn_events(tx: Sender<Msg>, client: Client) {
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    grazing_client::spawn_events(event_tx, client);
    std::thread::spawn(move || {
        while let Ok(event) = event_rx.recv() {
            if let Some(message) = map_event(event)
                && tx.send(message).is_err()
            {
                break;
            }
        }
    });
}

fn map_event(event: Event) -> Option<Msg> {
    match event {
        Event::Connected => Some(Msg::CoreConnected),
        Event::Disconnected(error) => Some(Msg::CoreDisconnected(error)),
        Event::JobQueued(snapshot) => snapshot.client_id.map(|id| Msg::JobQueued {
            id,
            remote: snapshot.id,
            select_ref: None,
        }),
        Event::JobStarted(snapshot) => snapshot.client_id.map(|id| Msg::JobStarted {
            id,
            remote: snapshot.id,
            pid: snapshot.pid,
        }),
        Event::JobOutput {
            client_id,
            stream,
            line,
            ..
        } => Some(Msg::JobLine {
            id: client_id,
            text: line,
            level: if stream == "stderr" {
                LineLevel::Stderr
            } else {
                LineLevel::Output
            },
        }),
        Event::JobFinished(snapshot) => snapshot.client_id.map(|id| {
            let duration = snapshot
                .finished_at
                .map(|finished| finished.saturating_sub(snapshot.started_at))
                .unwrap_or_default();
            Msg::JobDone {
                id,
                ok: snapshot.status == JobStatus::Succeeded,
                code: snapshot.exit_code,
                duration: Duration::from_millis(duration),
                error: snapshot.error,
            }
        }),
        Event::WorkspaceUpdated(id) => Some(Msg::WorkspaceUpdated { id }),
    }
}

pub fn open_path(path: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = Command::new("open");
        command.arg(path);
        command
    };
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", ""]).arg(path);
        command
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = {
        let mut command = Command::new("xdg-open");
        command.arg(path);
        command
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("cannot open {}", path.display()))?;
    Ok(())
}
