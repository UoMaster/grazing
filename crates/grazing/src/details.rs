use crate::git;
use crate::registry::WorkspaceRecord;
use crate::workspace;
use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;

#[derive(Serialize, Clone)]
pub struct WorkspaceDetails {
    pub id: String,
    pub reference: String,
    pub name: String,
    pub group: Option<String>,
    pub source: String,
    pub path: String,
    pub branch: String,
    pub intent: Option<String>,
    pub agents: bool,
    pub created_at: u64,
    pub updated_at: u64,
    pub projects: Vec<ProjectDetails>,
}

#[derive(Serialize, Clone)]
pub struct ProjectDetails {
    pub name: String,
    pub source: String,
    pub worktree: String,
    pub base: Option<String>,
    pub branch: Option<String>,
    pub changes: usize,
    pub present: bool,
}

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

impl ProjectDetails {
    pub fn base_label(&self) -> String {
        self.base.clone().unwrap_or_else(|| "-".to_string())
    }

    pub fn branch_label(&self) -> String {
        self.branch.clone().unwrap_or_else(|| "-".to_string())
    }

    pub fn status_label(&self) -> String {
        if !self.present {
            return "missing".to_string();
        }
        match self.changes {
            0 => "clean".to_string(),
            1 => "1 change".to_string(),
            count => format!("{count} changes"),
        }
    }
}
