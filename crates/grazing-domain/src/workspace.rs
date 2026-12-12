use crate::git;
use crate::util;
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Entry {
    pub group: Option<String>,
    pub name: String,
    pub path: PathBuf,
}

pub struct Inspection {
    pub branch: String,
    pub parent: PathBuf,
    pub projects: Vec<(String, PathBuf)>,
}

impl Entry {
    pub fn reference(&self) -> String {
        match &self.group {
            Some(group) => format!("{group}/{}", self.name),
            None => self.name.clone(),
        }
    }
}

pub fn discover(root: &Path) -> Result<Vec<Entry>> {
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for first in
        fs::read_dir(root).with_context(|| format!("cannot read directory {}", root.display()))?
    {
        let first = first?;
        let first_path = first.path();
        if !first_path.is_dir() {
            continue;
        }
        let first_name = first.file_name().to_string_lossy().to_string();
        let first_worktrees = worktrees(&first_path)?;
        if !first_worktrees.is_empty() {
            entries.push(Entry {
                group: None,
                name: first_name,
                path: first_path,
            });
            continue;
        }
        for second in fs::read_dir(&first_path)
            .with_context(|| format!("cannot read directory {}", first_path.display()))?
        {
            let second = second?;
            let second_path = second.path();
            if !second_path.is_dir() {
                continue;
            }
            let second_worktrees = worktrees(&second_path)?;
            if second_worktrees.is_empty() {
                continue;
            }
            entries.push(Entry {
                group: Some(first_name.clone()),
                name: second.file_name().to_string_lossy().to_string(),
                path: second_path,
            });
        }
    }
    entries.sort_by_cached_key(|entry| entry.reference().to_lowercase());
    Ok(entries)
}

pub fn worktrees(workspace: &Path) -> Result<Vec<PathBuf>> {
    let mut worktrees = Vec::new();
    for entry in fs::read_dir(workspace)
        .with_context(|| format!("cannot read directory {}", workspace.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() && path.join(".git").is_file() {
            worktrees.push(path);
        }
    }
    worktrees.sort();
    Ok(worktrees)
}

pub fn is_workspace(path: &Path) -> Result<bool> {
    Ok(!worktrees(path)?.is_empty())
}

pub fn inspect(workspace: &Path) -> Result<Inspection> {
    let mut branch: Option<String> = None;
    let mut parent: Option<PathBuf> = None;
    let mut projects = Vec::new();
    for worktree in worktrees(workspace)? {
        let info = git::worktree_info(&worktree)?;
        let current = info.branch.ok_or_else(|| {
            anyhow::anyhow!(
                "cannot read the branch checked out in {}; the worktree may have a detached HEAD",
                worktree.display()
            )
        })?;
        if let Some(known) = &branch {
            if known != &current {
                bail!(
                    "workspace {} mixes branches {known} and {current}",
                    workspace.display()
                );
            }
        } else {
            branch = Some(current);
        }
        let project = info
            .common_dir
            .parent()
            .with_context(|| format!("cannot locate the project for {}", worktree.display()))?;
        let name = project
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .with_context(|| format!("cannot read the project name for {}", worktree.display()))?;
        projects.push((name, project.to_path_buf()));
        let project_parent = project.parent().with_context(|| {
            format!(
                "cannot locate the projects directory for {}",
                worktree.display()
            )
        })?;
        if let Some(known) = &parent {
            if known != project_parent {
                bail!(
                    "workspace {} contains projects from different directories",
                    workspace.display()
                );
            }
        } else {
            parent = Some(project_parent.to_path_buf());
        }
    }
    let branch =
        branch.with_context(|| format!("{} is not a grazing workspace", workspace.display()))?;
    let parent =
        parent.with_context(|| format!("{} is not a grazing workspace", workspace.display()))?;
    projects.sort_by_cached_key(|(name, _)| name.to_lowercase());
    projects.dedup_by(|a, b| a.0 == b.0);
    Ok(Inspection {
        branch,
        parent,
        projects,
    })
}

pub fn id(reference: &str) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in reference.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")[..12].to_string()
}

pub fn from_cwd() -> Result<Option<PathBuf>> {
    let cwd = std::env::current_dir().context("cannot determine the current directory")?;
    let cwd = util::canonical(&cwd).unwrap_or_else(|_| util::simplify_path(&cwd));
    let root = util::workspace_root()?;
    let root = match util::canonical(&root) {
        Ok(root) => root,
        Err(_) => return Ok(None),
    };
    if !cwd.starts_with(&root) {
        return Ok(None);
    }
    let mut current = cwd.as_path();
    while current != root.as_path() {
        if is_workspace(current)? {
            return Ok(Some(current.to_path_buf()));
        }
        match current.parent() {
            Some(parent) => current = parent,
            None => break,
        }
    }
    Ok(None)
}
