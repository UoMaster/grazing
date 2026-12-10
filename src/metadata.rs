use crate::workspace;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const CURRENT_VERSION: u32 = 1;
pub const FILE_NAME: &str = ".grazing.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Metadata {
    pub version: u32,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub group: Option<String>,
    pub parent: PathBuf,
    pub branch: String,
    #[serde(default)]
    pub projects: Vec<ProjectMetadata>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub name: String,
    pub path: PathBuf,
    #[serde(default)]
    pub base: Option<String>,
}

pub fn load(workspace_dir: &Path) -> Result<Option<Metadata>> {
    let path = workspace_dir.join(FILE_NAME);
    if !path.is_file() {
        return Ok(None);
    }
    let text =
        fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
    let metadata: Metadata =
        serde_json::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))?;
    if metadata.version > CURRENT_VERSION {
        bail!(
            "metadata {} uses version {}, but this grazing supports version {}",
            path.display(),
            metadata.version,
            CURRENT_VERSION
        );
    }
    Ok(Some(metadata))
}

pub fn require(workspace_dir: &Path) -> Result<Metadata> {
    match load(workspace_dir) {
        Ok(Some(metadata)) => Ok(metadata),
        Ok(None) => bail!(
            "workspace {} is not initialized; run `grazing init`",
            workspace_dir.display()
        ),
        Err(error) => Err(error).with_context(|| {
            format!(
                "cannot read workspace metadata for {}; run `grazing init --force` to rebuild it",
                workspace_dir.display()
            )
        }),
    }
}

pub fn save(workspace_dir: &Path, metadata: &Metadata) -> Result<()> {
    let path = workspace_dir.join(FILE_NAME);
    let temp = workspace_dir.join(format!("{FILE_NAME}.tmp"));
    let mut json = serde_json::to_string_pretty(metadata)?;
    json.push('\n');
    fs::write(&temp, json).with_context(|| format!("cannot write {}", temp.display()))?;
    if fs::rename(&temp, &path).is_err() {
        if path.exists() {
            fs::remove_file(&path).with_context(|| format!("cannot replace {}", path.display()))?;
        }
        fs::rename(&temp, &path)
            .with_context(|| format!("cannot move metadata to {}", path.display()))?;
    }
    Ok(())
}

pub fn infer(entry: &workspace::Entry, old: Option<&Metadata>) -> Result<Metadata> {
    let inspection = workspace::inspect(&entry.path)?;
    let projects = inspection
        .projects
        .iter()
        .map(|(name, path)| ProjectMetadata {
            name: name.clone(),
            path: path.clone(),
            base: old
                .and_then(|metadata| {
                    metadata
                        .projects
                        .iter()
                        .find(|project| &project.name == name)
                })
                .and_then(|project| project.base.clone()),
        })
        .collect();
    Ok(Metadata {
        version: CURRENT_VERSION,
        id: old
            .map(|metadata| metadata.id.clone())
            .unwrap_or_else(|| workspace::id(&entry.reference())),
        name: entry.name.clone(),
        group: entry.group.clone(),
        parent: inspection.parent,
        branch: inspection.branch,
        projects,
    })
}

pub fn upsert_projects(metadata: &mut Metadata, projects: Vec<ProjectMetadata>) {
    for project in projects {
        if let Some(existing) = metadata
            .projects
            .iter_mut()
            .find(|existing| existing.name == project.name)
        {
            *existing = project;
        } else {
            metadata.projects.push(project);
        }
    }
    metadata
        .projects
        .sort_by_cached_key(|project| project.name.to_lowercase());
}

pub fn entry_id(entry: &workspace::Entry) -> Result<String> {
    Ok(load(&entry.path)?
        .map(|metadata| metadata.id)
        .unwrap_or_else(|| workspace::id(&entry.reference())))
}
