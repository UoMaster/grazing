use super::parse::relative_time;
use crate::util;
use console::truncate_str;
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
pub struct Output {
    pub workspace: String,
    pub id: String,
    pub branch: String,
    pub intent: Option<String>,
    pub source: String,
    pub path: String,
    pub summary: Summary,
    pub projects: Vec<ProjectStatus>,
}

#[derive(Serialize, Default, Clone)]
pub struct Summary {
    pub projects: usize,
    pub missing: usize,
    pub dirty: usize,
    pub conflicts: usize,
    pub ahead: usize,
    pub behind: usize,
    pub unpushed: usize,
}

#[derive(Serialize, Clone)]
pub struct ProjectStatus {
    pub name: String,
    pub source: String,
    pub worktree: String,
    pub branch: Option<String>,
    pub base: Option<String>,
    pub present: bool,
    pub dirty: usize,
    pub staged: usize,
    pub unstaged: usize,
    pub untracked: usize,
    pub conflicts: usize,
    pub ahead: Option<usize>,
    pub behind: Option<usize>,
    pub unpushed: Option<usize>,
    pub last_commit: Option<CommitInfo>,
    pub error: Option<String>,
    pub base_error: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct CommitInfo {
    pub hash: String,
    pub subject: String,
    pub timestamp: u64,
}

pub fn print_human(output: &Output) {
    println!("workspace  {}", output.workspace);
    println!("id         {}", output.id);
    println!("branch     {}", output.branch);
    if let Some(intent) = &output.intent {
        println!("intent     {intent}");
    }
    println!(
        "source     {}",
        util::display_path(Path::new(&output.source))
    );
    println!("path       {}", util::display_path(Path::new(&output.path)));
    println!();
    if output.projects.is_empty() {
        println!("no projects in this workspace");
        return;
    }

    let name_width = output
        .projects
        .iter()
        .map(|project| project.name.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let branch_width = output
        .projects
        .iter()
        .map(|project| project.branch_label().chars().count())
        .chain(std::iter::once("BRANCH".len()))
        .max()
        .unwrap_or(0);
    let base_width = output
        .projects
        .iter()
        .map(|project| project.base_label().chars().count())
        .chain(std::iter::once("BASE".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<branch_width$}  {:<base_width$}  {:>5}  {:>5}  {:>6}  {:>8}  {:>8}  LAST",
        "PROJECT", "BRANCH", "BASE", "DIRTY", "AHEAD", "BEHIND", "UNPUSHED", "CONFLICT"
    );
    for project in &output.projects {
        println!(
            "{:<name_width$}  {:<branch_width$}  {:<base_width$}  {:>5}  {:>5}  {:>6}  {:>8}  {:>8}  {}",
            project.name,
            project.branch_label(),
            project.base_label(),
            project.dirty_label(),
            project.ahead_label(),
            project.behind_label(),
            project.unpushed_label(),
            project.conflict_label(),
            project.last_label()
        );
    }
    println!();
    println!("{}", summary_line(&output.summary));
}

fn summary_line(summary: &Summary) -> String {
    let mut parts = vec![
        plural(summary.projects, "project"),
        format!("{} dirty", summary.dirty),
        format!(
            "{} conflict{}",
            summary.conflicts,
            plural_suffix(summary.conflicts)
        ),
        format!("{} ahead", summary.ahead),
        format!("{} behind", summary.behind),
        format!("{} unpushed", summary.unpushed),
    ];
    if summary.missing > 0 {
        parts.push(format!("{} missing", summary.missing));
    }
    parts.join("  ·  ")
}

fn plural(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", plural_suffix(count))
}

fn plural_suffix(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

impl ProjectStatus {
    fn branch_label(&self) -> String {
        if !self.present {
            return "-".to_string();
        }
        self.branch
            .clone()
            .unwrap_or_else(|| "detached".to_string())
    }

    fn base_label(&self) -> String {
        self.base.clone().unwrap_or_else(|| "-".to_string())
    }

    fn dirty_label(&self) -> String {
        if !self.present {
            return "missing".to_string();
        }
        if self.error.is_some() {
            return "error".to_string();
        }
        if self.dirty == 0 {
            return "clean".to_string();
        }
        self.dirty.to_string()
    }

    fn ahead_label(&self) -> String {
        count_label(self.ahead)
    }

    fn behind_label(&self) -> String {
        count_label(self.behind)
    }

    fn unpushed_label(&self) -> String {
        count_label(self.unpushed)
    }

    fn conflict_label(&self) -> String {
        if self.conflicts > 0 {
            self.conflicts.to_string()
        } else {
            "-".to_string()
        }
    }

    fn last_label(&self) -> String {
        let Some(commit) = &self.last_commit else {
            return "-".to_string();
        };
        let relative = relative_time(commit.timestamp);
        let subject = truncate_str(&commit.subject, 52, "…");
        if subject.is_empty() {
            format!("{relative}  {}", commit.hash)
        } else {
            format!("{relative}  {}  {subject}", commit.hash)
        }
    }
}

fn count_label(value: Option<usize>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}
