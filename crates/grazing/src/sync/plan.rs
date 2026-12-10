use crate::git;
use crate::registry::{ProjectRecord, WorkspaceRecord};
use crate::report;
use std::path::PathBuf;

use super::git as sync_git;

pub struct Plan {
    pub name: String,
    pub source: PathBuf,
    pub worktree: PathBuf,
    pub branch: String,
    pub recorded_base: Option<String>,
    pub base: Option<String>,
    pub remote: Option<String>,
    pub ahead: usize,
    pub behind: usize,
    pub blocker: Option<String>,
    fetch_error: Option<String>,
}

pub fn build(record: &WorkspaceRecord, projects: &[&ProjectRecord], local_base: bool) -> Vec<Plan> {
    projects
        .iter()
        .map(|project| {
            let mut plan = Plan {
                name: project.name.clone(),
                source: project.path.clone(),
                worktree: project.worktree.clone(),
                branch: record.branch.clone(),
                recorded_base: project.base.clone(),
                base: project.base.clone(),
                remote: None,
                ahead: 0,
                behind: 0,
                blocker: None,
                fetch_error: None,
            };
            let Some(recorded) = &project.base else {
                plan.blocker =
                    Some("no recorded base branch; recreate the workspace with --base".to_string());
                return plan;
            };
            if !project.worktree.join(".git").is_file() {
                plan.blocker = Some("worktree is missing".to_string());
                return plan;
            }
            let remotes = match git::remotes(&project.path) {
                Ok(remotes) => remotes,
                Err(error) => {
                    plan.blocker = Some(format!("cannot read remotes: {error:#}"));
                    return plan;
                }
            };
            let mut effective = recorded.clone();
            let mut remote = None;
            let local = sync_git::ref_exists(&project.worktree, &format!("refs/heads/{recorded}"));
            let prefix = recorded
                .split_once('/')
                .map(|(prefix, _)| prefix)
                .filter(|prefix| remotes.iter().any(|candidate| candidate == prefix));
            if !(local_base && local) {
                if local {
                    if let Some(upstream) = sync_git::branch_upstream(&project.worktree, recorded) {
                        if let Some((prefix, _)) = upstream.split_once('/')
                            && remotes.iter().any(|candidate| candidate == prefix)
                        {
                            remote = Some(prefix.to_string());
                        }
                        effective = upstream;
                    }
                } else if let Some(prefix) = prefix {
                    remote = Some(prefix.to_string());
                }
            }
            plan.base = Some(effective);
            plan.remote = remote;
            plan
        })
        .collect()
}

pub fn fetch(plans: &mut [Plan]) {
    if !plans
        .iter()
        .any(|plan| plan.remote.is_some() && plan.blocker.is_none())
    {
        return;
    }
    let workers = workers(plans.len());
    let chunk_size = plans.len().div_ceil(workers);
    let warnings = std::thread::scope(|scope| {
        let handles: Vec<_> = plans
            .chunks_mut(chunk_size)
            .map(|chunk| {
                scope.spawn(move || {
                    let mut warnings = Vec::new();
                    for plan in chunk {
                        if plan.blocker.is_some() {
                            continue;
                        }
                        let Some(remote) = plan.remote.clone() else {
                            continue;
                        };
                        if let Err(error) = git::fetch(&plan.source, &remote) {
                            plan.fetch_error = Some(format!("fetch {remote} failed: {error:#}"));
                            warnings
                                .push(format!("{}: cannot fetch {remote}: {error:#}", plan.name));
                        }
                    }
                    warnings
                })
            })
            .collect();
        let mut warnings = Vec::new();
        for handle in handles {
            if let Ok(chunk) = handle.join() {
                warnings.extend(chunk);
            }
        }
        warnings
    });
    for warning in warnings {
        report::warning(&warning);
    }
}

pub fn preflight(plans: &mut [Plan], branch: &str, autostash: bool) {
    for plan in plans {
        if plan.blocker.is_some() {
            continue;
        }
        if let Some(error) = &plan.fetch_error {
            plan.blocker = Some(error.clone());
            continue;
        }
        let Some(base) = plan.base.clone() else {
            plan.blocker = Some("no recorded base branch".to_string());
            continue;
        };
        if !sync_git::ref_exists(&plan.worktree, &base) {
            plan.blocker = Some(format!(
                "base {base} does not exist; fetch or check the recorded base"
            ));
            continue;
        }
        if base == branch {
            plan.blocker = Some("base and workspace branch are the same".to_string());
            continue;
        }
        match git::current_branch(&plan.worktree) {
            Some(current) if current == branch => {}
            Some(current) => {
                plan.blocker = Some(format!("worktree is on {current}, expected {branch}"));
                continue;
            }
            None => {
                plan.blocker = Some("worktree has a detached HEAD".to_string());
                continue;
            }
        }
        if let Some(operation) = sync_git::operation_in_progress(&plan.worktree) {
            plan.blocker = Some(format!(
                "a {operation} is already in progress; finish or abort it with Git first"
            ));
            continue;
        }
        match sync_git::conflicted_files(&plan.worktree) {
            Ok(files) if !files.is_empty() => {
                plan.blocker = Some(format!(
                    "{} unresolved conflict{}; resolve them first",
                    files.len(),
                    if files.len() == 1 { "" } else { "s" }
                ));
                continue;
            }
            Ok(_) => {}
            Err(error) => {
                plan.blocker = Some(format!("cannot read conflicts: {error:#}"));
                continue;
            }
        }
        match git::divergence(&plan.worktree, &base) {
            Ok(divergence) => {
                plan.ahead = divergence.ahead;
                plan.behind = divergence.behind;
            }
            Err(error) => {
                plan.blocker = Some(format!("cannot compare with {base}: {error:#}"));
                continue;
            }
        }
        if plan.behind == 0 {
            continue;
        }
        match sync_git::tracked_changes(&plan.worktree) {
            Ok(0) => {}
            Ok(_) if autostash => {}
            Ok(changes) => {
                plan.blocker = Some(format!(
                    "{changes} uncommitted change{}; rerun with --autostash",
                    if changes == 1 { "" } else { "s" }
                ));
                continue;
            }
            Err(error) => {
                plan.blocker = Some(format!("cannot read status: {error:#}"));
                continue;
            }
        }
    }
}

fn workers(len: usize) -> usize {
    std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .min(8)
        .min(len.max(1))
}
