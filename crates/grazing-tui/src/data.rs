use grazing_schema::WorkspaceDetails;
use grazing_schema::{
    ProjectCheck, ProjectStatus, ShipSummary as CheckSummary, StatusSummary as Summary,
};
use ratatui::style::Color;
use std::time::Instant;

#[derive(Clone)]
pub struct Snapshot {
    pub details: WorkspaceDetails,
    pub projects: Vec<ProjectStatus>,
    pub summary: Summary,
    pub loaded_at: Instant,
}

impl Snapshot {
    pub fn project(&self, name: &str) -> Option<&ProjectStatus> {
        self.projects.iter().find(|project| project.name == name)
    }
}

#[derive(Clone)]
pub struct ShipSnapshot {
    pub projects: Vec<ProjectCheck>,
    pub summary: CheckSummary,
    pub loaded_at: Instant,
}

impl ShipSnapshot {
    pub fn project(&self, name: &str) -> Option<&ProjectCheck> {
        self.projects.iter().find(|project| project.project == name)
    }
}

pub use grazing_schema::{DiffMode, FileEntry};

#[derive(Clone)]
pub struct DiffSnapshot {
    pub files: Vec<FileEntry>,
    pub errors: Vec<(String, String)>,
    pub loaded_at: Instant,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PatchKey {
    pub mode: u8,
    pub project: String,
    pub path: String,
}

impl PatchKey {
    pub fn new(mode: DiffMode, project: &str, path: &str) -> Self {
        PatchKey {
            mode: mode as u8,
            project: project.to_string(),
            path: path.to_string(),
        }
    }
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
        return c.green;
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

pub fn workspace_badge(details: &WorkspaceDetails, snapshot: Option<&Snapshot>) -> String {
    let Some(snapshot) = snapshot else {
        let changes = details
            .projects
            .iter()
            .map(|project| project.changes)
            .sum::<usize>();
        if details.projects.iter().any(|project| !project.present) {
            return "missing".to_string();
        }
        return if changes > 0 {
            format!("{changes}Δ")
        } else {
            String::new()
        };
    };
    let mut parts = Vec::new();
    if snapshot.summary.conflicts > 0 {
        parts.push(format!("⚑{}", snapshot.summary.conflicts));
    } else if snapshot.summary.dirty > 0 {
        parts.push(format!("{}Δ", snapshot.summary.dirty));
    }
    if snapshot.summary.ahead > 0 {
        parts.push(format!("↑{}", snapshot.summary.ahead));
    }
    if snapshot.summary.behind > 0 {
        parts.push(format!("↓{}", snapshot.summary.behind));
    }
    if parts.is_empty() && details.projects.iter().any(|project| !project.present) {
        parts.push("missing".to_string());
    }
    parts.join(" ")
}
