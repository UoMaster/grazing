use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Entry {
    pub group: Option<String>,
    pub name: String,
    pub path: PathBuf,
    pub projects: usize,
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
                projects: first_worktrees.len(),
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
                projects: second_worktrees.len(),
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
