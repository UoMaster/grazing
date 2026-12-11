use crate::base;
use crate::details::{self, WorkspaceDetails};
use crate::git;
use crate::model;
use crate::project::{self, Project};
use crate::registry::{self, Registry, WorkspaceRecord};
use crate::status;
use crate::tui::data::{DiffMode, DiffSnapshot, PatchKey, ShipSnapshot, Snapshot};
use crate::util;
use anyhow::{Context, Result, anyhow, bail};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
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
    pub title: String,
    pub args: Vec<String>,
    pub select_ref: Option<String>,
}

mod data;
mod run;
mod stats;

pub use run::{cancel, open_path, run_job};
pub use stats::{load_disk, load_stats};

use data::{build_details, collect_diff, expand, mode_args};

#[allow(clippy::large_enum_variant)]
pub enum Msg {
    ListLoaded {
        registry: Registry,
        details: Vec<WorkspaceDetails>,
        warnings: Vec<String>,
    },
    ListFailed(String),
    StatsLoaded {
        runtime: crate::usage::RuntimeUsage,
        memory: crate::usage::MemoryUsage,
    },
    DiskLoaded {
        disk: crate::usage::DiskUsage,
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
    JobStarted {
        id: u64,
        pid: u32,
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
        select_ref: Option<String>,
        error: Option<String>,
    },
}

pub fn load_list(tx: Sender<Msg>) {
    std::thread::spawn(move || {
        let result = (|| -> Result<(Registry, Vec<WorkspaceDetails>, Vec<String>)> {
            let mut registry = registry::ensure_quiet()?;
            registry::reconcile_quiet(&mut registry)?;
            let (details, warnings) = build_details(&registry);
            Ok((registry, details, warnings))
        })();
        let message = match result {
            Ok((registry, details, warnings)) => Msg::ListLoaded {
                registry,
                details,
                warnings,
            },
            Err(error) => Msg::ListFailed(format!("{error:#}")),
        };
        let _ = tx.send(message);
    });
}

pub fn load_snapshot(tx: Sender<Msg>, record: WorkspaceRecord) {
    std::thread::spawn(move || {
        let workspace = record.id.clone();
        let result = (|| -> Result<Snapshot> {
            let details = details::build(&record)?;
            let projects = status::inspect_all(&record.projects);
            let summary = status::summarize(&projects);
            Ok(Snapshot {
                details,
                projects,
                summary,
                loaded_at: Instant::now(),
            })
        })();
        let message = match result {
            Ok(snapshot) => Msg::SnapshotLoaded {
                workspace,
                snapshot,
            },
            Err(error) => Msg::SnapshotFailed {
                workspace,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_ship(tx: Sender<Msg>, record: WorkspaceRecord) {
    std::thread::spawn(move || {
        let workspace = record.id.clone();
        let result = (|| -> Result<ShipSnapshot> {
            let selection = crate::ship::Selection {
                record: record.clone(),
                projects: record.projects.clone(),
            };
            crate::ship::ensure_gh(&selection)?;
            let projects = crate::ship::checks::snapshot(&selection)?;
            let summary = crate::ship::checks::summarize(&projects);
            Ok(ShipSnapshot {
                projects,
                summary,
                loaded_at: Instant::now(),
            })
        })();
        let message = match result {
            Ok(snapshot) => Msg::ShipLoaded {
                workspace,
                snapshot,
            },
            Err(error) => Msg::ShipFailed {
                workspace,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_diff(tx: Sender<Msg>, request: u64, record: WorkspaceRecord, mode: DiffMode) {
    std::thread::spawn(move || {
        let workspace = record.id.clone();
        let result = collect_diff(&record, mode);
        let message = match result {
            Ok(snapshot) => Msg::DiffLoaded {
                request,
                workspace,
                mode,
                snapshot,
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
    request: u64,
    record: WorkspaceRecord,
    mode: DiffMode,
    project: String,
    path: String,
) {
    std::thread::spawn(move || {
        let key = PatchKey::new(mode, &project, &path);
        let result = (|| -> Result<String> {
            let entry = record
                .projects
                .iter()
                .find(|entry| entry.name == project)
                .with_context(|| format!("project {project} is not in the workspace"))?;
            let mut args = mode_args(mode, entry.base.as_deref())?;
            args.push("--".to_string());
            args.push(path.clone());
            let refs = args.iter().map(String::as_str).collect::<Vec<_>>();
            let text = git::diff_text(&entry.worktree, &refs, false)?;
            Ok(limit_patch(text))
        })();
        let message = match result {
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

pub fn scan_projects(tx: Sender<Msg>, token: u64, directory: PathBuf) {
    std::thread::spawn(move || {
        let result = (|| -> Result<(PathBuf, Vec<Project>)> {
            let directory = expand(&directory);
            let directory = util::ensure_absolute_dir(&directory)?;
            let projects = project::scan(&directory)?;
            Ok((directory, projects))
        })();
        let message = match result {
            Ok((dir, projects)) => Msg::ScanLoaded {
                token,
                dir,
                projects,
            },
            Err(error) => Msg::ScanFailed {
                token,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_branches(tx: Sender<Msg>, token: u64, projects: Vec<Project>) {
    std::thread::spawn(move || {
        let message = match base::load_branches(&projects) {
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
    token: u64,
    description: String,
    projects: Vec<String>,
    avoid: Vec<String>,
) {
    std::thread::spawn(move || {
        let result = (|| -> Result<Vec<String>> {
            let provider = model::active_provider()?
                .context("no model configured; run `grazing model login` or type a name")?;
            let client = crate::deepseek::Client::new(&provider);
            client.suggest(&description, &projects, &avoid)
        })();
        let message = match result {
            Ok(names) => Msg::SuggestLoaded { token, names },
            Err(error) => Msg::SuggestFailed {
                token,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

fn limit_patch(mut text: String) -> String {
    const LIMIT: usize = 800_000;
    if text.len() <= LIMIT {
        return text;
    }
    let mut end = LIMIT;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text.push_str("\n… patch truncated after 800 KB");
    text
}
