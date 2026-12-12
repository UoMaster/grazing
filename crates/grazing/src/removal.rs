use crate::git;
use crate::registry::{self, Registry, WorkspaceRecord};
use crate::util;
use crate::workspace;
use anyhow::{Context, Result, bail};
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
    pub items: Vec<Item>,
    pub all_names: HashSet<String>,
    pub blockers: Vec<String>,
    pub present: bool,
}

pub struct Item {
    pub name: String,
    pub source: PathBuf,
    pub worktree: PathBuf,
    pub branch: Option<String>,
    pub changes: usize,
    pub present: bool,
    pub delete_branch: Option<String>,
}

#[derive(Default)]
pub struct Outcome {
    pub removed_worktrees: Vec<String>,
    pub deleted_branches: Vec<String>,
    pub errors: Vec<String>,
    pub worktree_errors: usize,
}

pub struct Options<'a> {
    pub keep_branches: bool,
    pub force: bool,
    pub selection: Option<&'a str>,
}

impl Plan {
    pub fn build(record: &WorkspaceRecord, options: &Options<'_>) -> Result<Self> {
        let present = record.path.is_dir();
        let record_root = canonical(&record.path);
        let mut items = Vec::new();
        let mut all_names = HashSet::new();
        let mut blockers = Vec::new();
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
                if changes > 0 && !options.force {
                    blockers.push(format!(
                        "{} has {} uncommitted change{}; rerun with --force",
                        name,
                        changes,
                        if changes == 1 { "" } else { "s" }
                    ));
                }
                removing.insert(canonical(&worktree));
                items.push(Item {
                    name,
                    source,
                    worktree,
                    branch: info.branch,
                    changes,
                    present: true,
                    delete_branch: None,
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
            if items.iter().any(|item| item.name == project.name) {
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
            if changes > 0 && !options.force {
                blockers.push(format!(
                    "{} has {} uncommitted change{}; rerun with --force",
                    project.name,
                    changes,
                    if changes == 1 { "" } else { "s" }
                ));
            }
            items.push(Item {
                name: project.name.clone(),
                source: project.path.clone(),
                worktree: project.worktree.clone(),
                branch: None,
                changes,
                present: worktree_present,
                delete_branch: None,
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

        for item in &mut items {
            if options.keep_branches {
                continue;
            }
            if !item.source.is_dir() || !git::is_repo(&item.source) {
                blockers.push(format!(
                    "cannot delete branch {} in {}: project directory {} is missing; use --keep-branches",
                    record.branch,
                    item.name,
                    util::display_path(&item.source)
                ));
                continue;
            }
            if !git::branch_exists(&item.source, &record.branch) {
                continue;
            }
            item.delete_branch = Some(record.branch.clone());
            let paths =
                git::branch_worktree_paths(&item.source, &record.branch).with_context(|| {
                    format!("cannot inspect worktrees of {}", item.source.display())
                })?;
            let outside = paths
                .into_iter()
                .map(|path| absolute(&item.source, &path))
                .filter(|path| !removing.contains(&canonical(path)))
                .filter(|path| {
                    if options.selection.is_none() {
                        !canonical(path).starts_with(&record_root)
                    } else {
                        canonical(path) != canonical(&item.worktree)
                    }
                })
                .collect::<Vec<_>>();
            if let Some(path) = outside.first() {
                blockers.push(format!(
                    "branch {} is checked out in {}; remove that worktree first",
                    record.branch,
                    path.display()
                ));
            }
        }

        items.sort_by_cached_key(|item| item.name.to_lowercase());
        Ok(Plan {
            record: record.clone(),
            items,
            all_names,
            blockers,
            present,
        })
    }
}

pub fn execute(plan: &Plan, kind: Kind, registry: &mut Registry) -> Result<(Outcome, bool)> {
    leave_removed_directory(plan, kind)?;
    let mut outcome = Outcome::default();
    let mut removed = vec![true; plan.items.len()];

    for (index, item) in plan.items.iter().enumerate() {
        if !item.present {
            continue;
        }
        match git::remove_worktree(&item.source, &item.worktree) {
            Ok(()) => outcome
                .removed_worktrees
                .push(item.worktree.display().to_string()),
            Err(error) => {
                removed[index] = false;
                outcome.worktree_errors += 1;
                outcome.errors.push(format!(
                    "cannot remove worktree {}: {error:#}",
                    item.worktree.display()
                ));
            }
        }
    }

    let mut sources = Vec::new();
    for item in &plan.items {
        if !sources.iter().any(|source| source == &item.source) {
            sources.push(item.source.clone());
        }
    }
    for source in sources {
        let _ = git::prune_worktrees(&source);
    }

    for (index, item) in plan.items.iter().enumerate() {
        if !removed[index] {
            continue;
        }
        let Some(branch) = &item.delete_branch else {
            continue;
        };
        match git::delete_branch(&item.source, branch) {
            Ok(()) => outcome
                .deleted_branches
                .push(format!("{}/{}", item.name, branch)),
            Err(error) => outcome.errors.push(format!(
                "cannot delete branch {branch} in {}: {error:#}",
                item.name
            )),
        }
    }

    let mut workspace_deleted = false;
    if outcome.worktree_errors > 0 {
        return Ok((outcome, false));
    }

    match kind {
        Kind::Workspace => {
            if plan.present {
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
            let names: HashSet<&str> = plan.items.iter().map(|item| item.name.as_str()).collect();
            let worktrees: HashSet<PathBuf> = plan
                .items
                .iter()
                .map(|item| canonical(&item.worktree))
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

impl Item {
    pub fn branch_label(&self) -> String {
        self.branch.clone().unwrap_or_else(|| "-".to_string())
    }

    pub fn delete_label(&self) -> String {
        self.delete_branch
            .clone()
            .unwrap_or_else(|| "-".to_string())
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
        .items
        .iter()
        .find(|item| item.present && current.starts_with(canonical(&item.worktree)));
    let inside_workspace = kind == Kind::Workspace
        && plan.present
        && current.starts_with(canonical(&plan.record.path));
    if inside.is_none() && !inside_workspace {
        return Ok(());
    }
    let fallback = inside
        .and_then(|item| item.source.is_dir().then(|| item.source.clone()))
        .or_else(|| {
            plan.items
                .iter()
                .map(|item| item.source.clone())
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
