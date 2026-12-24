use crate::util;
use crate::workspace;
use anyhow::{Context, Result, bail};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const CURRENT_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Registry {
    pub version: u32,
    #[serde(default)]
    pub workspaces: Vec<WorkspaceRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkspaceRecord {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub group: Option<String>,
    pub source: PathBuf,
    pub branch: String,
    #[serde(default)]
    pub intent: Option<String>,
    pub path: PathBuf,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
    #[serde(default)]
    pub projects: Vec<ProjectRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectRecord {
    pub name: String,
    pub path: PathBuf,
    pub worktree: PathBuf,
    #[serde(default)]
    pub base: Option<String>,
    #[serde(default)]
    pub base_oid: Option<String>,
    #[serde(default)]
    pub base_upstream: Option<String>,
}

impl WorkspaceRecord {
    pub fn reference(&self) -> String {
        match &self.group {
            Some(group) => format!("{group}/{}", self.name),
            None => self.name.clone(),
        }
    }
}

#[derive(Deserialize)]
struct LegacyMetadata {
    id: String,
    #[serde(default)]
    projects: Vec<LegacyProject>,
}

#[derive(Deserialize)]
struct LegacyProject {
    name: String,
    #[serde(default)]
    base: Option<String>,
}

pub struct Lock {
    file: std::fs::File,
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

pub fn lock() -> Result<Lock> {
    let path = util::home_dir()?.join(".grazing").join("registry.lock");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create directory {}", parent.display()))?;
    }
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&path)
        .with_context(|| format!("cannot open {}", path.display()))?;
    file.lock_exclusive()
        .with_context(|| format!("cannot lock {}", path.display()))?;
    Ok(Lock { file })
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

pub fn ensure() -> Result<Registry> {
    Ok(ensure_with_warnings()?.0)
}

pub fn ensure_quiet() -> Result<Registry> {
    Ok(ensure_with_warnings()?.0)
}

pub fn ensure_with_warnings() -> Result<(Registry, Vec<String>)> {
    let root = util::workspace_root()?;
    fs::create_dir_all(&root)
        .with_context(|| format!("cannot create directory {}", root.display()))?;
    let path = util::registry_path()?;
    let backup = backup_path(&path);
    let mut warnings = Vec::new();
    let mut corrupt_error = None;

    if path.is_file() {
        match load(&path) {
            Ok(mut registry) => {
                normalize(&mut registry);
                return Ok((registry, warnings));
            }
            Err(error) => {
                let corrupt = unique_corrupt_path(&path);
                fs::rename(&path, &corrupt)
                    .with_context(|| format!("cannot move corrupt registry {}", path.display()))?;
                corrupt_error = Some(format!(
                    "{error:#}; moved corrupt registry {} to {}",
                    path.display(),
                    corrupt.display()
                ));
            }
        }
    }

    let mut backup_invalid = false;
    if backup.is_file() {
        match load(&backup) {
            Ok(mut registry) => {
                normalize(&mut registry);
                save(&mut registry)?;
                let reason = corrupt_error.as_deref().unwrap_or("registry was missing");
                warnings.push(format!(
                    "{reason}; restored workspace registry from backup {}",
                    backup.display()
                ));
                return Ok((registry, warnings));
            }
            Err(error) => {
                backup_invalid = true;
                warnings.push(format!(
                    "registry backup {} is unusable: {error:#}",
                    backup.display()
                ));
            }
        }
    }

    if let Some(error) = corrupt_error {
        warnings.push(format!("{error}; rebuilt the workspace registry"));
    } else if backup_invalid {
        warnings.push(
            "workspace registry backup was unusable; rebuilt the workspace registry".to_string(),
        );
    }
    let mut registry = build(&mut warnings)?;
    save(&mut registry)?;
    cleanup_legacy(&registry);
    Ok((registry, warnings))
}

fn backup_path(path: &Path) -> PathBuf {
    path.with_file_name("workspace.json.bak")
}

fn unique_corrupt_path(path: &Path) -> PathBuf {
    let stamp = now();
    let mut candidate = path.with_file_name(format!("workspace.corrupt-{stamp}.json"));
    let mut suffix = 1usize;
    while candidate.exists() {
        candidate = path.with_file_name(format!("workspace.corrupt-{stamp}-{suffix}.json"));
        suffix += 1;
    }
    candidate
}

fn load(path: &Path) -> Result<Registry> {
    let text =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    let registry: Registry =
        serde_json::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))?;
    if registry.version > CURRENT_VERSION {
        bail!(
            "registry {} uses version {}, but this grazing supports version {}",
            path.display(),
            registry.version,
            CURRENT_VERSION
        );
    }
    Ok(registry)
}

pub fn save(registry: &mut Registry) -> Result<()> {
    registry.version = CURRENT_VERSION;
    let path = util::registry_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create directory {}", parent.display()))?;
    }
    let backup = backup_path(&path);
    let temp = path.with_file_name("workspace.json.tmp");
    let backup_temp = path.with_file_name("workspace.json.bak.tmp");
    let mut json = serde_json::to_string_pretty(registry)?;
    json.push('\n');
    fs::write(&temp, &json).with_context(|| format!("cannot write {}", temp.display()))?;
    fs::write(&backup_temp, &json)
        .with_context(|| format!("cannot write {}", backup_temp.display()))?;
    if let Ok(file) = fs::File::open(&temp) {
        let _ = file.sync_all();
    }
    if let Ok(file) = fs::File::open(&backup_temp) {
        let _ = file.sync_all();
    }
    util::replace_file(&temp, &path)
        .with_context(|| format!("cannot move registry to {}", path.display()))?;
    util::replace_file(&backup_temp, &backup)
        .with_context(|| format!("cannot move registry backup to {}", backup.display()))?;
    Ok(())
}

pub fn find<'a>(registry: &'a Registry, target: &str) -> Result<Vec<&'a WorkspaceRecord>> {
    let path_like = target.starts_with('.')
        || target.starts_with('~')
        || target.contains('\\')
        || Path::new(target).is_absolute();
    if path_like {
        let path = util::ensure_absolute_dir(Path::new(target))?;
        return Ok(registry
            .workspaces
            .iter()
            .filter(|record| same_path(&record.path, &path))
            .collect());
    }
    if let Some(exact) = registry
        .workspaces
        .iter()
        .find(|record| record.reference() == target)
    {
        return Ok(vec![exact]);
    }
    let by_id: Vec<&WorkspaceRecord> = registry
        .workspaces
        .iter()
        .filter(|record| record.id == target)
        .collect();
    if !by_id.is_empty() {
        return Ok(by_id);
    }
    if target.contains('/') {
        return Ok(Vec::new());
    }
    Ok(registry
        .workspaces
        .iter()
        .filter(|record| record.name == target)
        .collect())
}

pub fn reconcile(registry: &mut Registry) -> Result<bool> {
    Ok(reconcile_with_warnings(registry)?.0)
}

pub fn reconcile_quiet(registry: &mut Registry) -> Result<bool> {
    Ok(reconcile_with_warnings(registry)?.0)
}

pub fn reconcile_with_warnings(registry: &mut Registry) -> Result<(bool, Vec<String>)> {
    let mut warnings = Vec::new();
    let changed = reconcile_inner(registry, &mut warnings)?;
    Ok((changed, warnings))
}

fn reconcile_inner(registry: &mut Registry, warnings: &mut Vec<String>) -> Result<bool> {
    let root = util::workspace_root()?;
    let known: HashSet<PathBuf> = registry
        .workspaces
        .iter()
        .map(|record| canonical(&record.path))
        .collect();
    let mut changed = false;
    for entry in workspace::discover(&root)? {
        if known.contains(&canonical(&entry.path)) {
            continue;
        }
        match record_from_entry(&entry) {
            Ok(record) => {
                registry.workspaces.push(record);
                changed = true;
            }
            Err(error) => {
                warnings.push(format!(
                    "cannot import workspace {}: {error:#}",
                    entry.reference()
                ));
            }
        }
    }
    if changed {
        registry
            .workspaces
            .sort_by_cached_key(|record| record.reference().to_lowercase());
        save(registry)?;
        cleanup_legacy(registry);
    }
    Ok(changed)
}

pub fn upsert_projects(record: &mut WorkspaceRecord, projects: Vec<ProjectRecord>) {
    for project in projects {
        if let Some(existing) = record
            .projects
            .iter_mut()
            .find(|existing| existing.name == project.name)
        {
            *existing = project;
        } else {
            record.projects.push(project);
        }
    }
    record
        .projects
        .sort_by_cached_key(|project| project.name.to_lowercase());
}

fn build(warnings: &mut Vec<String>) -> Result<Registry> {
    let root = util::workspace_root()?;
    let mut registry = Registry {
        version: CURRENT_VERSION,
        workspaces: Vec::new(),
    };
    for entry in workspace::discover(&root)? {
        match record_from_entry(&entry) {
            Ok(record) => registry.workspaces.push(record),
            Err(error) => warnings.push(format!(
                "cannot import workspace {}: {error:#}",
                entry.reference()
            )),
        }
    }
    registry
        .workspaces
        .sort_by_cached_key(|record| record.reference().to_lowercase());
    Ok(registry)
}

fn record_from_entry(entry: &workspace::Entry) -> Result<WorkspaceRecord> {
    let inspection = workspace::inspect(&entry.path)?;
    let legacy = load_legacy(entry);
    let id = legacy
        .as_ref()
        .map(|metadata| metadata.id.clone())
        .unwrap_or_else(|| workspace::id(&entry.reference()));
    let projects = inspection
        .projects
        .iter()
        .map(|(name, path)| ProjectRecord {
            name: name.clone(),
            path: path.clone(),
            worktree: entry.path.join(name),
            base: legacy
                .as_ref()
                .and_then(|metadata| {
                    metadata
                        .projects
                        .iter()
                        .find(|project| &project.name == name)
                })
                .and_then(|project| project.base.clone()),
            base_oid: None,
            base_upstream: None,
        })
        .collect();
    let timestamp = now();
    Ok(WorkspaceRecord {
        id,
        name: entry.name.clone(),
        group: entry.group.clone(),
        source: inspection.parent,
        branch: inspection.branch,
        intent: None,
        path: entry.path.clone(),
        created_at: timestamp,
        updated_at: timestamp,
        projects,
    })
}

fn load_legacy(entry: &workspace::Entry) -> Option<LegacyMetadata> {
    let path = entry.path.join(".grazing.json");
    if !path.is_file() {
        return None;
    }
    fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
}

fn cleanup_legacy(registry: &Registry) {
    for record in &registry.workspaces {
        let _ = fs::remove_file(record.path.join(".grazing.json"));
        let _ = fs::remove_file(record.path.join(".grazing.json.tmp"));
    }
}

fn normalize(registry: &mut Registry) {
    for workspace in &mut registry.workspaces {
        workspace.source = util::simplify_path(&workspace.source);
        workspace.path = util::simplify_path(&workspace.path);
        for project in &mut workspace.projects {
            project.path = util::simplify_path(&project.path);
            project.worktree = util::simplify_path(&project.worktree);
        }
    }
}

fn canonical(path: &Path) -> PathBuf {
    util::canonical(path).unwrap_or_else(|_| util::simplify_path(path))
}

fn same_path(left: &Path, right: &Path) -> bool {
    canonical(left) == canonical(right)
}
