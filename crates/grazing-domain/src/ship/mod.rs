pub mod checks;
pub mod git;

use crate::forge;
use crate::git as git_ops;
use crate::registry::{ProjectRecord, WorkspaceRecord};
use anyhow::{Result, bail};
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

pub fn worker_count(len: usize) -> usize {
    std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .min(8)
        .min(len.max(1))
}

pub fn parallel_map<T, R, F>(items: &[T], run: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    if items.is_empty() {
        return Vec::new();
    }
    let workers = worker_count(items.len());
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::with_capacity(items.len()));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(index) else {
                        break;
                    };
                    let value = run(item);
                    results
                        .lock()
                        .expect("ship results are not poisoned")
                        .push((index, value));
                }
            });
        }
    });
    let mut values = results.into_inner().expect("ship results are not poisoned");
    values.sort_by_key(|(index, _)| *index);
    values.into_iter().map(|(_, value)| value).collect()
}

pub fn ensure_worktree(project: &ProjectRecord) -> Result<()> {
    if !project.worktree.join(".git").is_file() {
        bail!(
            "worktree for {} is missing: {}",
            project.name,
            project.worktree.display()
        );
    }
    Ok(())
}

pub fn nothing_to_ship(project: &ProjectRecord) -> bool {
    if !project.worktree.join(".git").is_file() {
        return false;
    }
    let Some(base) = project.base.as_deref() else {
        return false;
    };
    git_ops::divergence(&project.worktree, base)
        .map(|divergence| divergence.ahead == 0)
        .unwrap_or(false)
}

pub fn ensure_gh(projects: &[ProjectRecord]) -> Result<()> {
    if projects
        .iter()
        .any(|project| project.pull_request.is_some())
    {
        forge::ensure()?;
    }
    Ok(())
}

pub fn push_remote(project: &ProjectRecord) -> Result<String> {
    let remotes = git_ops::remotes(&project.worktree)?;
    if remotes.is_empty() {
        bail!("{} has no remote", project.name);
    }
    if let Some(upstream) = git_ops::upstream(&project.worktree)
        && let Some((remote, _)) = upstream.split_once('/')
        && remotes.iter().any(|candidate| candidate == remote)
    {
        return Ok(remote.to_string());
    }
    if let Some(base) = &project.base
        && let Some((remote, _)) = base.split_once('/')
        && remotes.iter().any(|candidate| candidate == remote)
    {
        return Ok(remote.to_string());
    }
    if remotes.iter().any(|remote| remote == "origin") {
        return Ok("origin".to_string());
    }
    Ok(remotes[0].clone())
}

pub fn pr_base(project: &ProjectRecord) -> Option<String> {
    let base = project.base.as_deref()?;
    let remotes = git_ops::remotes(&project.worktree).unwrap_or_default();
    match base.split_once('/') {
        Some((remote, rest)) if remotes.iter().any(|candidate| candidate == remote) => {
            Some(rest.to_string())
        }
        _ => Some(base.to_string()),
    }
}

pub fn select_projects(
    record: &WorkspaceRecord,
    requested: &[String],
) -> Result<Vec<ProjectRecord>> {
    if requested.is_empty() {
        return Ok(record.projects.clone());
    }
    let mut seen = HashSet::new();
    let mut selected = Vec::new();
    for name in requested {
        if !seen.insert(name.clone()) {
            bail!("project {name} selected more than once");
        }
        let project = record
            .projects
            .iter()
            .find(|project| &project.name == name)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "project {name} is not in workspace {}; available projects: {}",
                    record.reference(),
                    record
                        .projects
                        .iter()
                        .map(|project| project.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?;
        selected.push(project.clone());
    }
    Ok(selected)
}
