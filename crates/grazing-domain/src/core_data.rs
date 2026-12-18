use crate::details::{self, WorkspaceDetails};
use crate::git;
use crate::registry::{self, Registry, WorkspaceRecord};
use crate::util;
use anyhow::{Result, anyhow, bail};
use grazing_schema::{DiffMode, FileEntry};
use std::path::{Path, PathBuf};

pub struct DiffData {
    pub files: Vec<FileEntry>,
    pub errors: Vec<(String, String)>,
    pub untracked: usize,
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
            for (api_files, chunk_untracked, chunk_errors) in chunk {
                files.extend(api_files);
                untracked += chunk_untracked;
                errors.extend(chunk_errors);
            }
        }
    });
    Ok(DiffData {
        files,
        errors,
        untracked,
    })
}

pub(super) fn diff_project(
    project: &registry::ProjectRecord,
    mode: DiffMode,
) -> (Vec<FileEntry>, usize, Vec<(String, String)>) {
    if !project.worktree.join(".git").is_file() {
        return (
            Vec::new(),
            0,
            vec![(project.name.clone(), "worktree is missing".to_string())],
        );
    }
    let args = match mode_args(mode, project.base.as_deref(), &project.worktree) {
        Ok(args) => args,
        Err(error) => {
            return (
                Vec::new(),
                0,
                vec![(project.name.clone(), error.to_string())],
            );
        }
    };
    let refs = args.iter().map(String::as_str).collect::<Vec<_>>();
    let mut files = match git::diff_numstat(&project.worktree, &refs) {
        Ok(diff) => diff,
        Err(error) => {
            return (
                Vec::new(),
                0,
                vec![(project.name.clone(), format!("{error:#}"))],
            );
        }
    };
    let mut errors = Vec::new();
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
            }
        }
    };
    for warning in scan.warnings {
        errors.push((project.name.clone(), warning));
    }
    let untracked = if mode == DiffMode::Base {
        for entry in &scan.entries {
            files.push(git::DiffFile {
                path: entry.path.clone(),
                additions: entry.additions,
                deletions: entry.deletions,
                binary: entry.binary,
            });
        }
        files.sort_by(|left, right| left.path.cmp(&right.path));
        0
    } else {
        scan.entries.len()
    };
    let entries = files
        .into_iter()
        .map(|file| FileEntry {
            project: project.name.clone(),
            path: file.path,
            additions: file.additions,
            deletions: file.deletions,
            binary: file.binary,
        })
        .collect();
    (entries, untracked, errors)
}

pub fn mode_args(mode: DiffMode, base: Option<&str>, worktree: &Path) -> Result<Vec<String>> {
    match mode {
        DiffMode::Working => Ok(Vec::new()),
        DiffMode::Staged => Ok(vec!["--cached".to_string()]),
        DiffMode::Base => {
            let base = base.ok_or_else(|| anyhow!("no recorded base branch"))?;
            Ok(vec![git::merge_base(worktree, base)?])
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

pub fn limit_patch(mut text: String) -> String {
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
