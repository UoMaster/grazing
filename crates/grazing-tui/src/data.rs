use crate::i18n::{self, Language};
use grazing_schema::{ProjectStatus, StatusSummary as Summary, WorkspaceDetails};
use ratatui::style::Color;
use std::time::Instant;

#[derive(Clone)]
pub struct Snapshot {
    pub projects: Vec<ProjectStatus>,
    pub summary: Summary,
    pub loaded_at: Instant,
}

impl Snapshot {
    pub fn project(&self, name: &str) -> Option<&ProjectStatus> {
        self.projects.iter().find(|project| project.name == name)
    }
}

pub use grazing_schema::{DiffMode, FileEntry, ProjectBaseInfo};

#[derive(Clone)]
pub struct DiffSnapshot {
    pub files: Vec<FileEntry>,
    pub errors: Vec<(String, String)>,
    pub untracked: usize,
    pub untracked_truncated: bool,
    pub staged: usize,
    pub bases: Vec<ProjectBaseInfo>,
    pub loaded_at: Instant,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PatchKey {
    pub mode: u8,
    pub project: String,
    pub path: String,
    pub old_path: Option<String>,
}

impl PatchKey {
    pub fn new(mode: DiffMode, project: &str, path: &str, old_path: Option<&str>) -> Self {
        PatchKey {
            mode: mode as u8,
            project: project.to_string(),
            path: path.to_string(),
            old_path: old_path.map(str::to_string),
        }
    }
}

#[derive(Clone)]
pub struct PatchData {
    pub text: String,
    pub truncated: bool,
    pub escaped: bool,
    pub bytes: usize,
    pub limit: usize,
}

pub fn workspace_color(
    details: &WorkspaceDetails,
    snapshot: Option<&Snapshot>,
    c: ColorSet,
) -> Color {
    if details.projects.is_empty() {
        return c.dim;
    }
    let Some(snapshot) = snapshot else {
        if details.projects.iter().any(|project| !project.present) {
            return c.red;
        }
        if details.projects.iter().any(|project| project.changes > 0) {
            return c.yellow;
        }
        return c.dim;
    };
    if snapshot.summary.projects == 0 {
        return c.dim;
    }
    if snapshot.summary.conflicts > 0 || snapshot.summary.missing > 0 {
        return c.red;
    }
    if snapshot
        .projects
        .iter()
        .any(|project| project.error.is_some())
    {
        return c.yellow;
    }
    if snapshot.summary.dirty > 0 {
        return c.yellow;
    }
    if snapshot.summary.unpushed > 0 || snapshot.summary.ahead > 0 {
        return c.blue;
    }
    c.green
}

#[derive(Clone, Copy)]
pub struct ColorSet {
    pub green: Color,
    pub yellow: Color,
    pub red: Color,
    pub blue: Color,
    pub dim: Color,
}

pub enum BadgeKind {
    Red,
    Yellow,
    Blue,
}

pub fn workspace_badge(
    lang: Language,
    details: &WorkspaceDetails,
    snapshot: Option<&Snapshot>,
) -> Option<(String, BadgeKind)> {
    let Some(snapshot) = snapshot else {
        if details.projects.iter().any(|project| !project.present) {
            return Some((i18n::t(lang, "Missing").to_string(), BadgeKind::Red));
        }
        let changes = details
            .projects
            .iter()
            .map(|project| project.changes)
            .sum::<usize>();
        if changes > 0 {
            let count = changes.to_string();
            let text = if changes == 1 {
                i18n::tr(lang, "1 change", &[("count", &count)])
            } else {
                i18n::tr(lang, "{count} changes", &[("count", &count)])
            };
            return Some((text, BadgeKind::Yellow));
        }
        return None;
    };
    if snapshot.summary.conflicts > 0 {
        let count = snapshot.summary.conflicts.to_string();
        let text = if snapshot.summary.conflicts == 1 {
            i18n::tr(lang, "1 conflict", &[("count", &count)])
        } else {
            i18n::tr(lang, "{count} conflicts", &[("count", &count)])
        };
        return Some((text, BadgeKind::Red));
    }
    if snapshot.summary.dirty > 0 {
        let count = snapshot.summary.dirty.to_string();
        let text = if snapshot.summary.dirty == 1 {
            i18n::tr(lang, "1 change", &[("count", &count)])
        } else {
            i18n::tr(lang, "{count} changes", &[("count", &count)])
        };
        return Some((text, BadgeKind::Yellow));
    }
    if snapshot.summary.missing > 0 {
        return Some((i18n::t(lang, "Missing").to_string(), BadgeKind::Red));
    }
    if snapshot.summary.unpushed > 0 {
        let count = snapshot.summary.unpushed.to_string();
        return Some((
            i18n::tr(lang, "Push {count}", &[("count", &count)]),
            BadgeKind::Blue,
        ));
    }
    if snapshot.summary.behind > 0 {
        return Some((i18n::t(lang, "Sync").to_string(), BadgeKind::Yellow));
    }
    None
}
