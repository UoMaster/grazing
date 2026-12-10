use super::*;
use crate::tui::data::FileEntry;

#[allow(clippy::result_large_err)]
pub(super) fn build_details(registry: &Registry) -> (Vec<WorkspaceDetails>, Vec<String>) {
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

pub(super) fn collect_diff(record: &WorkspaceRecord, mode: DiffMode) -> Result<DiffSnapshot> {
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
            for (api_files, error) in chunk {
                files.extend(api_files);
                if let Some(error) = error {
                    errors.push(error);
                }
            }
        }
    });
    Ok(DiffSnapshot {
        files,
        errors,
        loaded_at: Instant::now(),
    })
}

pub(super) fn diff_project(
    project: &registry::ProjectRecord,
    mode: DiffMode,
) -> (Vec<FileEntry>, Option<(String, String)>) {
    if !project.worktree.join(".git").is_file() {
        return (
            Vec::new(),
            Some((project.name.clone(), "worktree is missing".to_string())),
        );
    }
    let args = match mode_args(mode, project.base.as_deref()) {
        Ok(args) => args,
        Err(error) => return (Vec::new(), Some((project.name.clone(), error.to_string()))),
    };
    let refs = args.iter().map(String::as_str).collect::<Vec<_>>();
    match git::diff_numstat(&project.worktree, &refs) {
        Ok(diff) => (
            diff.into_iter()
                .map(|file| FileEntry {
                    project: project.name.clone(),
                    path: file.path,
                    additions: file.additions,
                    deletions: file.deletions,
                    binary: file.binary,
                })
                .collect(),
            None,
        ),
        Err(error) => (
            Vec::new(),
            Some((project.name.clone(), format!("{error:#}"))),
        ),
    }
}

pub(super) fn mode_args(mode: DiffMode, base: Option<&str>) -> Result<Vec<String>> {
    match mode {
        DiffMode::Working => Ok(Vec::new()),
        DiffMode::Staged => Ok(vec!["--cached".to_string()]),
        DiffMode::Base => base
            .map(|base| vec![base.to_string()])
            .ok_or_else(|| anyhow!("no recorded base branch")),
    }
}

pub(super) fn expand(path: &Path) -> PathBuf {
    if let Some(text) = path.to_str()
        && let Ok(home) = util::home_dir()
    {
        if text == "~" {
            return home;
        }
        if let Some(rest) = text.strip_prefix("~/") {
            return home.join(rest);
        }
    }
    path.to_path_buf()
}
