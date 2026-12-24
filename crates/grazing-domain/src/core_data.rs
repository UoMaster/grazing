use crate::details::{self, WorkspaceDetails};
use crate::git;
use crate::registry::{self, Registry, WorkspaceRecord};
use crate::util;
use anyhow::{Result, anyhow, bail};
use grazing_schema::{DiffMode, FileEntry, ProjectBaseInfo, ResolvedBase};
use std::path::{Path, PathBuf};

pub struct DiffData {
    pub files: Vec<FileEntry>,
    pub errors: Vec<(String, String)>,
    pub untracked: usize,
    pub untracked_truncated: bool,
    pub staged: usize,
    pub bases: Vec<ProjectBaseInfo>,
}

pub struct ModeArgs {
    pub args: Vec<String>,
    pub resolved_base: Option<ResolvedBase>,
}

pub(super) struct ProjectDiffData {
    files: Vec<FileEntry>,
    untracked: usize,
    untracked_truncated: bool,
    staged: usize,
    base: Option<ProjectBaseInfo>,
    errors: Vec<(String, String)>,
}

#[allow(clippy::result_large_err)]
pub fn build_details(registry: &Registry) -> (Vec<WorkspaceDetails>, Vec<String>) {
    if registry.workspaces.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let workers = std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .min(4)
        .min(registry.workspaces.len());
    let chunk_size = registry.workspaces.len().div_ceil(workers);
    let results = std::thread::scope(|scope| {
        let handles = registry
            .workspaces
            .chunks(chunk_size)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|record| match details::build(record) {
                            Ok(details) => Ok(details),
                            Err(error) => Err((
                                fallback(record),
                                format!("{}: {error:#}", record.reference()),
                            )),
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect::<Vec<_>>();
        let mut output = Vec::with_capacity(registry.workspaces.len());
        for handle in handles {
            if let Ok(chunk) = handle.join() {
                output.extend(chunk);
            }
        }
        output
    });
    let mut details = Vec::with_capacity(results.len());
    let mut warnings = Vec::new();
    for result in results {
        match result {
            Ok(workspace) => details.push(workspace),
            Err((workspace, warning)) => {
                details.push(workspace);
                warnings.push(warning);
            }
        }
    }
    details.sort_by_cached_key(|workspace| workspace.reference.to_lowercase());
    (details, warnings)
}

pub(super) fn fallback(record: &WorkspaceRecord) -> WorkspaceDetails {
    WorkspaceDetails {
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
        projects: record
            .projects
            .iter()
            .map(|project| details::ProjectDetails {
                name: project.name.clone(),
                source: project.path.display().to_string(),
                worktree: project.worktree.display().to_string(),
                base: project.base.clone(),
                branch: None,
                changes: 0,
                present: false,
            })
            .collect(),
    }
}

pub fn collect_diff(record: &WorkspaceRecord, mode: DiffMode) -> Result<DiffData> {
    if record.projects.is_empty() {
        bail!("workspace {} has no projects", record.reference());
    }
    let workers = std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .min(4)
        .min(record.projects.len());
    let chunk_size = record.projects.len().div_ceil(workers);
    let mut files = Vec::new();
    let mut errors = Vec::new();
    let mut untracked = 0usize;
    let mut untracked_truncated = false;
    let mut staged = 0usize;
    let mut bases = Vec::new();
    std::thread::scope(|scope| {
        let handles = record
            .projects
            .chunks(chunk_size)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|project| diff_project(project, mode))
                        .collect::<Vec<_>>()
                })
            })
            .collect::<Vec<_>>();
        for handle in handles {
            let Ok(chunk) = handle.join() else {
                continue;
            };
            for chunk_data in chunk {
                files.extend(chunk_data.files);
                untracked += chunk_data.untracked;
                untracked_truncated |= chunk_data.untracked_truncated;
                staged += chunk_data.staged;
                if let Some(base) = chunk_data.base {
                    bases.push(base);
                }
                errors.extend(chunk_data.errors);
            }
        }
    });
    bases.sort_by(|left, right| left.project.cmp(&right.project));
    Ok(DiffData {
        files,
        errors,
        untracked,
        untracked_truncated,
        staged,
        bases,
    })
}

fn empty_diff(project: &registry::ProjectRecord, message: String) -> ProjectDiffData {
    ProjectDiffData {
        files: Vec::new(),
        untracked: 0,
        untracked_truncated: false,
        staged: 0,
        base: None,
        errors: vec![(project.name.clone(), message)],
    }
}

pub(super) fn diff_project(project: &registry::ProjectRecord, mode: DiffMode) -> ProjectDiffData {
    if !project.worktree.join(".git").is_file() {
        return empty_diff(project, "worktree is missing".to_string());
    }
    let mode_args = match mode_args(mode, project, &project.worktree) {
        Ok(mode_args) => mode_args,
        Err(error) => return empty_diff(project, error.to_string()),
    };
    let resolved = mode_args.resolved_base;
    let base = resolved.as_ref().map(|resolved| ProjectBaseInfo {
        project: project.name.clone(),
        resolved: resolved.clone(),
    });
    let mut errors = Vec::new();
    let refs = mode_args
        .args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    let mut files = match git::diff_numstat(&project.worktree, &refs) {
        Ok(diff) => diff,
        Err(error) => return empty_diff(project, format!("{error:#}")),
    };
    let mut untracked = 0usize;
    let mut untracked_truncated = false;
    let mut staged = 0usize;
    if mode != DiffMode::Staged {
        let scan = match git::untracked_scan(&project.worktree) {
            Ok(scan) => scan,
            Err(error) => {
                errors.push((
                    project.name.clone(),
                    format!("cannot list untracked files: {error:#}"),
                ));
                git::UntrackedScan {
                    entries: Vec::new(),
                    warnings: Vec::new(),
                    total: 0,
                    truncated: false,
                }
            }
        };
        for warning in scan.warnings {
            errors.push((project.name.clone(), warning));
        }
        if mode == DiffMode::Working {
            match git::staged_count(&project.worktree) {
                Ok(count) => staged = count,
                Err(error) => errors.push((
                    project.name.clone(),
                    format!("cannot count staged changes: {error:#}"),
                )),
            }
        }
        let _included = git::merge_untracked_files(&mut files, &scan.entries);
        untracked = scan.total;
        untracked_truncated = scan.truncated;
        files.sort_by(|left, right| left.path.cmp(&right.path));
    }
    let entries = files
        .into_iter()
        .map(|file| FileEntry {
            project: project.name.clone(),
            path: file.path,
            old_path: file.old_path,
            status: file.status,
            additions: file.additions,
            deletions: file.deletions,
            binary: file.binary,
            too_large: file.too_large,
        })
        .collect();
    ProjectDiffData {
        files: entries,
        untracked,
        untracked_truncated,
        staged,
        base,
        errors,
    }
}

pub fn mode_args(
    mode: DiffMode,
    project: &registry::ProjectRecord,
    worktree: &Path,
) -> Result<ModeArgs> {
    match mode {
        DiffMode::Working => Ok(ModeArgs {
            args: Vec::new(),
            resolved_base: None,
        }),
        DiffMode::Staged => Ok(ModeArgs {
            args: vec!["--cached".to_string()],
            resolved_base: None,
        }),
        DiffMode::Base => {
            let base = project
                .base
                .as_deref()
                .ok_or_else(|| anyhow!("no recorded base branch"))?;
            let resolved = git::resolve_base(
                worktree,
                base,
                project.base_oid.as_deref(),
                project.base_upstream.as_deref(),
            )?;
            Ok(ModeArgs {
                args: vec![resolved.merge_base.clone()],
                resolved_base: Some(resolved),
            })
        }
    }
}

pub fn expand(path: &Path) -> PathBuf {
    if let Some(text) = path.to_str()
        && let Ok(home) = util::home_dir()
    {
        if text == "~" {
            return home;
        }
        if let Some(rest) = text.strip_prefix("~/") {
            return home.join(rest);
        }
        if cfg!(windows)
            && let Some(rest) = text.strip_prefix("~\\")
        {
            return home.join(rest);
        }
    }
    path.to_path_buf()
}
