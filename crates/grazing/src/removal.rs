use crate::git;
use crate::registry::{self, Registry, WorkspaceRecord};
use crate::util;
use crate::workspace;
use anyhow::{Context, Result, bail};
use grazing_schema::{RemovalPlan, RemovalProject};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Workspace,
    Project,
}

pub struct Plan {
    pub record: WorkspaceRecord,
    pub plan: RemovalPlan,
    pub all_names: HashSet<String>,
}

#[derive(Default)]
pub struct Outcome {
    pub removed_worktrees: Vec<String>,
    pub deleted_branches: Vec<String>,
    pub errors: Vec<String>,
    pub worktree_errors: usize,
}

pub struct Options<'a> {
    pub selection: Option<&'a str>,
}

impl Plan {
    pub fn build(record: &WorkspaceRecord, options: &Options<'_>) -> Result<Self> {
        let present = record.path.is_dir();
        let record_root = canonical(&record.path);
        let mut projects = Vec::new();
        let mut all_names = HashSet::new();
        let mut removing = HashSet::new();

        if present {
            for worktree in workspace::worktrees(&record.path)? {
                let info = git::worktree_info(&worktree)
                    .with_context(|| format!("cannot inspect worktree {}", worktree.display()))?;
                let source = info
                    .common_dir
                    .parent()
                    .with_context(|| {
                        format!("cannot locate the project for {}", worktree.display())
                    })?
                    .to_path_buf();
                let name = source
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
                    .or_else(|| {
                        worktree
                            .file_name()
                            .map(|name| name.to_string_lossy().to_string())
                    })
                    .context("cannot determine the project name")?;
                all_names.insert(name.clone());
                if options.selection.is_some_and(|selected| selected != name) {
                    continue;
                }
                let changes = git::status_count(&worktree)
                    .with_context(|| format!("cannot read the status of {}", worktree.display()))?;
                let base = record
                    .projects
                    .iter()
                    .find(|project| project.name == name)
                    .and_then(|project| project.base.clone());
                removing.insert(canonical(&worktree));
                projects.push(RemovalProject {
                    name,
                    source: source.display().to_string(),
                    worktree: worktree.display().to_string(),
                    branch: info.branch,
                    base,
                    branch_exists: false,
                    delete_branch: None,
                    changes,
                    unpushed: 0,
                    unmerged: None,
                    present: true,
                    branch_in_use: None,
                    source_missing: false,
                });
            }
        }

        for project in &record.projects {
            all_names.insert(project.name.clone());
            if options
                .selection
                .is_some_and(|selected| selected != project.name)
            {
                continue;
            }
            if projects.iter().any(|item| item.name == project.name) {
                continue;
            }
            let worktree_present = present && project.worktree.join(".git").is_file();
            let changes = if worktree_present {
                git::status_count(&project.worktree).with_context(|| {
                    format!("cannot read the status of {}", project.worktree.display())
                })?
            } else {
                0
            };
            projects.push(RemovalProject {
                name: project.name.clone(),
                source: project.path.display().to_string(),
                worktree: project.worktree.display().to_string(),
                branch: None,
                base: project.base.clone(),
                branch_exists: false,
                delete_branch: None,
                changes,
                unpushed: 0,
                unmerged: None,
                present: worktree_present,
                branch_in_use: None,
                source_missing: false,
            });
        }

        if let Some(selected) = options.selection
            && !all_names.contains(selected)
        {
            let available = all_names.iter().cloned().collect::<Vec<_>>().join(", ");
            bail!(
                "project {selected} is not in workspace {}; available projects: {available}",
                record.reference()
            );
        }

        for project in &mut projects {
            let source = PathBuf::from(&project.source);
            let source_ok = source.is_dir() && git::is_repo(&source);
            project.source_missing = !source_ok;
            if !source_ok {
                project.unpushed = 0;
                project.unmerged = None;
                continue;
            }
            project.branch_exists = git::branch_exists(&source, &record.branch);
            let branch_ref = format!("refs/heads/{}", record.branch);
            if project.branch_exists {
                project.delete_branch = Some(record.branch.clone());
                let paths = git::branch_worktree_paths(&source, &record.branch)
                    .with_context(|| format!("cannot inspect worktrees of {}", source.display()))?;
                project.branch_in_use = paths
                    .into_iter()
                    .map(|path| absolute(&source, &path))
                    .find(|path| {
                        !removing.contains(&canonical(path))
                            && if options.selection.is_none() {
                                !canonical(path).starts_with(&record_root)
                            } else {
                                canonical(path) != canonical(&PathBuf::from(&project.worktree))
                            }
                    })
                    .map(|path| path.display().to_string());
                let comparison =
                    comparison_base(record, &project.name, Path::new(&project.worktree))
                        .or_else(|| project.base.clone());
                project.unpushed =
                    git::unpushed_count_excluding(&source, &branch_ref, comparison.as_deref())
                        .unwrap_or(0);
                project.unmerged = comparison
                    .as_deref()
                    .and_then(|base| git::unmerged_count(&source, base, &branch_ref).ok());
            } else if project.present {
                let worktree = PathBuf::from(&project.worktree);
                let comparison = comparison_base(record, &project.name, &worktree)
                    .or_else(|| project.base.clone());
                project.unpushed = git::unpushed_count(&worktree).unwrap_or(0);
                project.unmerged = comparison
                    .as_deref()
                    .and_then(|base| git::unmerged_count(&worktree, base, "HEAD").ok());
            }
        }

        projects.sort_by_cached_key(|item| item.name.to_lowercase());
        Ok(Plan {
            record: record.clone(),
            plan: RemovalPlan {
                workspace: record.reference(),
                id: record.id.clone(),
                branch: record.branch.clone(),
                path: record.path.display().to_string(),
                present,
                projects,
            },
            all_names,
        })
    }

    pub fn blockers(&self, keep_branches: bool, force: bool, force_branch: bool) -> Vec<String> {
        self.plan.blockers(keep_branches, force, force_branch)
    }
}

fn comparison_base(record: &WorkspaceRecord, name: &str, worktree: &Path) -> Option<String> {
    let project = record
        .projects
        .iter()
        .find(|project| project.name == name)?;
    let base = project.base.as_deref()?;
    if !worktree.join(".git").is_file() {
        return Some(base.to_string());
    }
    match git::resolve_base(
        worktree,
        base,
        project.base_oid.as_deref(),
        project.base_upstream.as_deref(),
    ) {
        Ok(resolved) => Some(git::comparison_ref(&resolved).to_string()),
        Err(_) => Some(base.to_string()),
    }
}

pub fn execute(
    plan: &Plan,
    kind: Kind,
    registry: &mut Registry,
    keep_branches: bool,
) -> Result<(Outcome, bool)> {
    leave_removed_directory(plan, kind)?;
    let mut outcome = Outcome::default();
    let mut removed = vec![true; plan.plan.projects.len()];

    for (index, item) in plan.plan.projects.iter().enumerate() {
        if !item.present {
            continue;
        }
        let source = Path::new(&item.source);
        let worktree = Path::new(&item.worktree);
        match git::remove_worktree(source, worktree) {
            Ok(()) => outcome.removed_worktrees.push(item.worktree.clone()),
            Err(error) => {
                removed[index] = false;
                outcome.worktree_errors += 1;
                outcome.errors.push(format!(
                    "cannot remove worktree {}: {error:#}",
                    item.worktree
                ));
            }
        }
    }

    let mut sources: Vec<PathBuf> = Vec::new();
    for item in &plan.plan.projects {
        let source = PathBuf::from(&item.source);
        if !sources.iter().any(|candidate| candidate == &source) {
            sources.push(source);
        }
    }
    for source in &sources {
        let _ = git::prune_worktrees(source);
    }

    if !keep_branches {
        for (index, item) in plan.plan.projects.iter().enumerate() {
            if !removed[index] {
                continue;
            }
            let Some(branch) = &item.delete_branch else {
                continue;
            };
            match git::delete_branch(Path::new(&item.source), branch) {
                Ok(()) => outcome
                    .deleted_branches
                    .push(format!("{}/{}", item.name, branch)),
                Err(error) => outcome.errors.push(format!(
                    "cannot delete branch {branch} in {}: {error:#}",
                    item.name
                )),
            }
        }
    }

    let mut workspace_deleted = false;
    if outcome.worktree_errors > 0 {
        return Ok((outcome, false));
    }

    match kind {
        Kind::Workspace => {
            if plan.plan.present {
                fs::remove_dir_all(&plan.record.path).with_context(|| {
                    format!("cannot remove directory {}", plan.record.path.display())
                })?;
            }
            cleanup_group(&plan.record.path);
            registry
                .workspaces
                .retain(|workspace| workspace.id != plan.record.id);
            registry::save(registry)?;
            workspace_deleted = true;
        }
        Kind::Project => {
            let names: HashSet<&str> = plan
                .plan
                .projects
                .iter()
                .map(|item| item.name.as_str())
                .collect();
            let worktrees: HashSet<PathBuf> = plan
                .plan
                .projects
                .iter()
                .map(|item| canonical(Path::new(&item.worktree)))
                .collect();
            if let Some(record) = registry
                .workspaces
                .iter_mut()
                .find(|workspace| workspace.id == plan.record.id)
            {
                record.projects.retain(|project| {
                    !names.contains(project.name.as_str())
                        && !worktrees.contains(&canonical(&project.worktree))
                });
                record.updated_at = registry::now();
            }
            registry::save(registry)?;
        }
    }

    Ok((outcome, workspace_deleted))
}

fn absolute(source: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        source.join(path)
    }
}

fn leave_removed_directory(plan: &Plan, kind: Kind) -> Result<()> {
    let Ok(current) = std::env::current_dir() else {
        return Ok(());
    };
    let current = canonical(&current);
    let inside = plan
        .plan
        .projects
        .iter()
        .find(|item| item.present && current.starts_with(canonical(Path::new(&item.worktree))));
    let inside_workspace = kind == Kind::Workspace
        && plan.plan.present
        && current.starts_with(canonical(&plan.record.path));
    if inside.is_none() && !inside_workspace {
        return Ok(());
    }
    let fallback = inside
        .map(|item| PathBuf::from(&item.source))
        .filter(|path| path.is_dir())
        .or_else(|| {
            plan.plan
                .projects
                .iter()
                .map(|item| PathBuf::from(&item.source))
                .find(|path| path.is_dir())
        })
        .or_else(|| util::home_dir().ok())
        .unwrap_or_else(std::env::temp_dir);
    std::env::set_current_dir(&fallback)
        .with_context(|| format!("cannot leave {}", plan.record.path.display()))?;
    Ok(())
}

fn canonical(path: &Path) -> PathBuf {
    if let Ok(canonical) = util::canonical(path) {
        return canonical;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => canonical(parent).join(name),
        _ => path.to_path_buf(),
    }
}

fn cleanup_group(path: &Path) {
    let Some(parent) = path.parent() else {
        return;
    };
    if let Ok(root) = util::workspace_root() {
        let parent = canonical(parent);
        let root = canonical(&root);
        if parent != root && parent.starts_with(&root) {
            let _ = fs::remove_dir(&parent);
        }
    }
}
