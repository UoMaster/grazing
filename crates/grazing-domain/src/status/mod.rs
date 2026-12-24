pub mod parse;

use crate::git;
use crate::registry::ProjectRecord;
use grazing_schema::{CommitInfo, ProjectStatus, StatusSummary};
use parse::parse_porcelain;

pub fn inspect_all(projects: &[ProjectRecord]) -> Vec<ProjectStatus> {
    if projects.is_empty() {
        return Vec::new();
    }
    let workers = workers(projects.len());
    let chunk_size = projects.len().div_ceil(workers);
    let mut statuses = std::thread::scope(|scope| {
        let handles: Vec<_> = projects
            .chunks(chunk_size)
            .map(|chunk| scope.spawn(move || chunk.iter().map(inspect_project).collect::<Vec<_>>()))
            .collect();
        let mut statuses = Vec::with_capacity(projects.len());
        for handle in handles {
            if let Ok(chunk) = handle.join() {
                statuses.extend(chunk);
            }
        }
        statuses
    });
    statuses.sort_by_cached_key(|status| status.name.to_lowercase());
    statuses
}

fn inspect_project(project: &ProjectRecord) -> ProjectStatus {
    let present = project.worktree.join(".git").is_file();
    let mut status = ProjectStatus {
        name: project.name.clone(),
        source: project.path.display().to_string(),
        worktree: project.worktree.display().to_string(),
        branch: None,
        base: project.base.clone(),
        present,
        dirty: 0,
        staged: 0,
        unstaged: 0,
        untracked: 0,
        conflicts: 0,
        ahead: None,
        behind: None,
        unpushed: None,
        last_commit: None,
        error: None,
        base_error: None,
        resolved_base: None,
    };
    if !present {
        return status;
    }
    let porcelain = match git::status_porcelain_v2(&project.worktree) {
        Ok(text) => parse_porcelain(&text),
        Err(error) => {
            status.error = Some(format!("{error:#}"));
            return status;
        }
    };
    status.branch = porcelain.branch;
    status.dirty = porcelain.dirty;
    status.staged = porcelain.staged;
    status.unstaged = porcelain.unstaged;
    status.untracked = git::untracked_count(&project.worktree).unwrap_or(porcelain.untracked);
    status.conflicts = porcelain.conflicts;
    status.unpushed = match (porcelain.upstream.as_deref(), porcelain.ahead) {
        (Some(_), Some(ahead)) => Some(ahead),
        _ => git::unpushed_count(&project.worktree).ok(),
    };
    status.last_commit = git::last_commit(&project.worktree)
        .ok()
        .flatten()
        .map(|commit| CommitInfo {
            hash: commit.hash,
            subject: commit.subject,
            timestamp: commit.timestamp,
        });
    if status.last_commit.is_none() {
        status.unpushed = Some(0);
    }
    if let Some(base) = &project.base {
        match git::resolve_base(
            &project.worktree,
            base,
            project.base_oid.as_deref(),
            project.base_upstream.as_deref(),
        ) {
            Ok(resolved) => {
                let reference = git::comparison_ref(&resolved).to_string();
                status.resolved_base = Some(resolved);
                match git::divergence(&project.worktree, &reference) {
                    Ok(divergence) => {
                        status.ahead = Some(divergence.ahead);
                        status.behind = Some(divergence.behind);
                    }
                    Err(error) => {
                        status.base_error = Some(format!("cannot compare with {base}: {error:#}"));
                    }
                }
            }
            Err(error) => {
                status.base_error = Some(format!("cannot compare with {base}: {error:#}"));
            }
        }
    }
    status
}

pub fn summarize(projects: &[ProjectStatus]) -> StatusSummary {
    let mut summary = StatusSummary {
        projects: projects.len(),
        ..StatusSummary::default()
    };
    for project in projects {
        if !project.present {
            summary.missing += 1;
        }
        summary.dirty += project.dirty;
        summary.conflicts += project.conflicts;
        summary.ahead += project.ahead.unwrap_or(0);
        summary.behind += project.behind.unwrap_or(0);
        summary.unpushed += project.unpushed.unwrap_or(0);
    }
    summary
}

fn workers(len: usize) -> usize {
    std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .min(8)
        .min(len.max(1))
}

#[cfg(test)]
mod tests {
    use super::{ProjectStatus, summarize};

    fn status(dirty: usize, conflicts: usize, present: bool) -> ProjectStatus {
        ProjectStatus {
            name: "api".to_string(),
            source: String::new(),
            worktree: String::new(),
            branch: None,
            base: None,
            present,
            dirty,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            conflicts,
            ahead: None,
            behind: None,
            unpushed: None,
            last_commit: None,
            error: None,
            base_error: None,
            resolved_base: None,
        }
    }

    #[test]
    fn summarizes_projects() {
        let mut api = status(2, 1, true);
        api.ahead = Some(3);
        api.behind = Some(1);
        api.unpushed = Some(2);
        let mut web = status(0, 0, true);
        web.ahead = Some(0);
        web.behind = Some(0);
        web.unpushed = Some(0);
        let missing = status(0, 0, false);
        let summary = summarize(&[api, web, missing]);
        assert_eq!(summary.projects, 3);
        assert_eq!(summary.dirty, 2);
        assert_eq!(summary.conflicts, 1);
        assert_eq!(summary.ahead, 3);
        assert_eq!(summary.behind, 1);
        assert_eq!(summary.unpushed, 2);
        assert_eq!(summary.missing, 1);
    }
}
