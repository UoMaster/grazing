use crate::git;
use crate::registry::WorkspaceRecord;
use crate::workspace;
use anyhow::{Context, Result};
use std::collections::HashSet;
use std::path::Path;

pub use grazing_schema::{ProjectDetails, WorkspaceDetails};

pub fn build(record: &WorkspaceRecord) -> Result<WorkspaceDetails> {
    let mut projects = Vec::new();
    let mut seen = HashSet::new();
    if record.path.is_dir() {
        for worktree in workspace::worktrees(&record.path)? {
            let info = git::worktree_info(&worktree)?;
            let source_fallback = info
                .common_dir
                .parent()
                .map(|path| path.display().to_string())
                .unwrap_or_default();
            let name = info
                .common_dir
                .parent()
                .and_then(Path::file_name)
                .map(|name| name.to_string_lossy().to_string())
                .or_else(|| {
                    worktree
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string())
                })
                .context("cannot determine the project name")?;
            let project = record.projects.iter().find(|project| project.name == name);
            seen.insert(name.clone());
            projects.push(ProjectDetails {
                name,
                source: project
                    .map(|project| project.path.display().to_string())
                    .unwrap_or(source_fallback),
                worktree: worktree.display().to_string(),
                base: project.and_then(|project| project.base.clone()),
                branch: info.branch,
                changes: git::change_count(&worktree),
                present: true,
                pull_request: project.and_then(|project| project.pull_request.clone()),
            });
        }
    }
    for project in &record.projects {
        if seen.contains(&project.name) {
            continue;
        }
        projects.push(ProjectDetails {
            name: project.name.clone(),
            source: project.path.display().to_string(),
            worktree: record.path.join(&project.name).display().to_string(),
            base: project.base.clone(),
            branch: None,
            changes: 0,
            present: false,
            pull_request: project.pull_request.clone(),
        });
    }
    projects.sort_by_cached_key(|project| project.name.to_lowercase());

    Ok(WorkspaceDetails {
        id: record.id.clone(),
        reference: record.reference(),
        name: record.name.clone(),
        group: record.group.clone(),
        source: record.source.display().to_string(),
        path: record.path.display().to_string(),
        branch: record.branch.clone(),
        intent: record
            .intent
            .clone()
            .filter(|intent| !intent.trim().is_empty()),
        agents: record.path.join("AGENTS.md").is_file(),
        created_at: record.created_at,
        updated_at: record.updated_at,
        projects,
    })
}
