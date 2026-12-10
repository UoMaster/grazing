use crate::git;
use anyhow::Result;
use std::path::PathBuf;

pub struct Spec {
    pub name: String,
    pub project: PathBuf,
    pub base: String,
    pub branch: String,
    pub dest: PathBuf,
}

pub fn create_all(entries: &[Spec]) -> Result<()> {
    let mut created: Vec<&Spec> = Vec::new();
    for entry in entries {
        match git::create_worktree(&entry.project, &entry.dest, &entry.branch, &entry.base) {
            Ok(()) => created.push(entry),
            Err(error) => {
                let _ = git::remove_worktree(&entry.project, &entry.dest);
                let _ = git::delete_branch(&entry.project, &entry.branch);
                rollback(&created);
                return Err(error);
            }
        }
    }
    Ok(())
}

fn rollback(created: &[&Spec]) {
    for entry in created.iter().rev() {
        let _ = git::remove_worktree(&entry.project, &entry.dest);
        let _ = git::delete_branch(&entry.project, &entry.branch);
    }
}

pub fn remove_all(entries: &[Spec]) {
    for entry in entries.iter().rev() {
        let _ = git::remove_worktree(&entry.project, &entry.dest);
        let _ = git::delete_branch(&entry.project, &entry.branch);
    }
}
