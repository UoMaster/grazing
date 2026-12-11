use crate::git;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub use grazing_schema::Project;

pub fn scan(directory: &Path) -> Result<Vec<Project>> {
    let mut candidates = Vec::new();
    for entry in std::fs::read_dir(directory)
        .with_context(|| format!("cannot read directory {}", directory.display()))?
    {
        let entry =
            entry.with_context(|| format!("cannot read an entry in {}", directory.display()))?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if !path.is_dir() || !git::is_repo(&path) {
            continue;
        }
        candidates.push((name, path));
    }

    let mut projects: Vec<Project> = std::thread::scope(|scope| {
        let handles: Vec<_> = candidates
            .into_iter()
            .map(|(name, path)| scope.spawn(move || inspect(name, path)))
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("project scan panicked"))
            .collect()
    });

    projects.sort_by_cached_key(|project| project.name.to_lowercase());
    Ok(projects)
}

fn inspect(name: String, path: PathBuf) -> Project {
    let has_commits = git::has_commits(&path);
    let branch = git::current_branch(&path);
    let changes = git::change_count(&path);
    Project {
        name,
        path,
        branch,
        changes,
        has_commits,
    }
}
