use crate::registry::{self, WorkspaceRecord};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Rebase,
    Merge,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Mode::Rebase => "rebase",
            Mode::Merge => "merge",
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct State {
    pub version: u32,
    pub workspace: String,
    pub branch: String,
    pub mode: Mode,
    pub started_at: u64,
    #[serde(default)]
    pub projects: Vec<Entry>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub name: String,
    pub base: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded_base: Option<String>,
    pub worktree: PathBuf,
    pub state: EntryState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryState {
    Running,
    Conflict,
    Error,
}

impl State {
    pub fn new(record: &WorkspaceRecord, mode: Mode) -> Self {
        State {
            version: VERSION,
            workspace: record.reference(),
            branch: record.branch.clone(),
            mode,
            started_at: registry::now(),
            projects: Vec::new(),
        }
    }

    pub fn upsert(&mut self, entry: Entry) {
        if let Some(existing) = self
            .projects
            .iter_mut()
            .find(|existing| existing.name == entry.name)
        {
            *existing = entry;
        } else {
            self.projects.push(entry);
        }
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.projects.len();
        self.projects.retain(|entry| entry.name != name);
        before != self.projects.len()
    }

    pub fn is_empty(&self) -> bool {
        self.projects.is_empty()
    }
}

pub fn load(workspace: &Path) -> Result<Option<State>> {
    let path = path(workspace);
    if !path.is_file() {
        return Ok(None);
    }
    let text =
        fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
    let state: State =
        serde_json::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))?;
    if state.version > VERSION {
        bail!(
            "sync state {} uses version {}, but this grazing supports version {}",
            path.display(),
            state.version,
            VERSION
        );
    }
    Ok(Some(state))
}

pub fn save(workspace: &Path, state: &State) -> Result<()> {
    let path = path(workspace);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create directory {}", parent.display()))?;
    }
    let temp = path.with_file_name("sync.json.tmp");
    let mut json = serde_json::to_string_pretty(state)?;
    json.push('\n');
    fs::write(&temp, json).with_context(|| format!("cannot write {}", temp.display()))?;
    if fs::rename(&temp, &path).is_err() {
        if path.exists() {
            fs::remove_file(&path).with_context(|| format!("cannot replace {}", path.display()))?;
        }
        fs::rename(&temp, &path)
            .with_context(|| format!("cannot move state to {}", path.display()))?;
    }
    Ok(())
}

pub fn remove(workspace: &Path) {
    let path = path(workspace);
    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(path.with_file_name("sync.json.tmp"));
    if let Some(parent) = path.parent() {
        let _ = fs::remove_dir(parent);
    }
}

pub fn path(workspace: &Path) -> PathBuf {
    workspace.join(".grazing").join("sync.json")
}
