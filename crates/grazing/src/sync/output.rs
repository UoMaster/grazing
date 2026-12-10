use crate::util;
use anyhow::Result;
use serde::Serialize;
use std::path::Path;

use super::plan::Plan;

#[derive(Serialize)]
pub struct Output {
    pub workspace: String,
    pub id: String,
    pub branch: String,
    pub action: String,
    pub mode: String,
    pub dry_run: bool,
    pub projects: Vec<ProjectReport>,
    pub summary: Summary,
}

#[derive(Serialize, Default)]
pub struct Summary {
    pub projects: usize,
    pub updated: usize,
    pub up_to_date: usize,
    pub conflicts: usize,
    pub errors: usize,
    pub blocked: usize,
    pub skipped: usize,
}

#[derive(Serialize)]
pub struct ProjectReport {
    pub project: String,
    pub worktree: String,
    pub branch: String,
    pub recorded_base: Option<String>,
    pub base: Option<String>,
    pub state: String,
    pub ahead: usize,
    pub behind: usize,
    pub files: Vec<String>,
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stdout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stderr: Option<String>,
}

impl ProjectReport {
    pub fn from_plan(plan: &Plan, state: &str) -> Self {
        ProjectReport {
            project: plan.name.clone(),
            worktree: plan.worktree.display().to_string(),
            branch: plan.branch.clone(),
            recorded_base: plan.recorded_base.clone(),
            base: plan.base.clone(),
            state: state.to_string(),
            ahead: plan.ahead,
            behind: plan.behind,
            files: Vec::new(),
            message: plan.blocker.clone(),
            stdout: None,
            stderr: None,
        }
    }

    pub fn with_files(mut self, files: Vec<String>) -> Self {
        self.files = files;
        self
    }

    pub fn with_message(mut self, message: String) -> Self {
        self.message = Some(message);
        self
    }

    pub fn with_output(mut self, stdout: String, stderr: String) -> Self {
        self.stdout = Some(stdout);
        self.stderr = Some(stderr);
        self
    }
}

pub fn summarize(reports: &[ProjectReport], projects: usize) -> Summary {
    let mut summary = Summary {
        projects,
        ..Summary::default()
    };
    for report in reports {
        match report.state.as_str() {
            "rebased" | "merged" | "would-rebase" | "would-merge" | "continued" | "aborted" => {
                summary.updated += 1;
            }
            "up-to-date" => summary.up_to_date += 1,
            "conflict" => summary.conflicts += 1,
            "error" => summary.errors += 1,
            "blocked" => summary.blocked += 1,
            "skipped" => summary.skipped += 1,
            _ => {}
        }
    }
    summary.skipped += projects.saturating_sub(reports.len());
    summary
}

pub fn print_json(output: &Output) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(output)?);
    Ok(())
}

pub fn print_human(output: &Output) {
    println!("workspace  {}", output.workspace);
    println!("branch     {}", output.branch);
    println!(
        "mode       {}{}",
        output.mode,
        if output.dry_run { " (dry run)" } else { "" }
    );
    if output.action != "sync" {
        println!("action     {}", output.action);
    }
    println!();

    if output.projects.is_empty() {
        println!("nothing to do");
        return;
    }

    let name_width = output
        .projects
        .iter()
        .map(|project| project.project.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let base_width = output
        .projects
        .iter()
        .map(|project| base_label(project).chars().count())
        .chain(std::iter::once("BASE".len()))
        .max()
        .unwrap_or(0);
    let state_width = output
        .projects
        .iter()
        .map(|project| state_label(project).chars().count())
        .chain(std::iter::once("STATE".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<base_width$}  {:<state_width$}",
        "PROJECT", "BASE", "STATE"
    );
    for project in &output.projects {
        println!(
            "{:<name_width$}  {:<base_width$}  {:<state_width$}",
            project.project,
            base_label(project),
            state_label(project)
        );
    }
    println!();

    for project in &output.projects {
        if matches!(project.state.as_str(), "blocked" | "error" | "skipped")
            && let Some(message) = &project.message
        {
            if project.files.is_empty() {
                println!("{}: {message}", project.project);
            } else {
                println!(
                    "{}: {message} ({})",
                    project.project,
                    project.files.join(", ")
                );
            }
        }
    }

    if matches!(output.action.as_str(), "sync" | "continue") {
        for project in &output.projects {
            if project.state != "conflict" {
                continue;
            }
            if output.action == "continue" {
                let files = if project.files.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", project.files.join(", "))
                };
                println!(
                    "{} still has conflicts{}; resolve and stage them, then run `grazing sync --continue` again.",
                    project.project, files
                );
                continue;
            }
            let operation = if output.mode == "merge" {
                "merge"
            } else {
                "rebase"
            };
            println!("{} is paused in a {operation}:", project.project);
            println!("  cd {}", util::display_path(Path::new(&project.worktree)));
            println!("  git status");
            if !project.files.is_empty() {
                println!("  conflicted: {}", project.files.join(", "));
            }
            println!("resolve the files, then stage them:");
            println!("  git add <files>");
            println!("then run:");
            println!("  grazing sync --continue");
            println!("or give up with:");
            println!("  grazing sync --abort");
        }
    }

    if output.summary.updated > 0 || output.summary.up_to_date > 0 {
        let updated = match output.action.as_str() {
            "continue" => "continued",
            "abort" => "aborted",
            _ if output.dry_run => "to update",
            _ => "updated",
        };
        println!(
            "{} {}  ·  {} up to date",
            output.summary.updated, updated, output.summary.up_to_date
        );
    }
    let mut problems = Vec::new();
    if output.summary.conflicts > 0 {
        problems.push(format!(
            "{} conflict{}",
            output.summary.conflicts,
            suffix(output.summary.conflicts)
        ));
    }
    if output.summary.errors > 0 {
        problems.push(format!(
            "{} error{}",
            output.summary.errors,
            suffix(output.summary.errors)
        ));
    }
    if output.summary.blocked > 0 {
        problems.push(format!("{} blocked", output.summary.blocked));
    }
    if output.summary.skipped > 0 {
        problems.push(format!("{} skipped", output.summary.skipped));
    }
    if !problems.is_empty() {
        println!("{}", problems.join("  ·  "));
    }
}

fn base_label(project: &ProjectReport) -> String {
    match (&project.recorded_base, &project.base) {
        (Some(recorded), Some(base)) if recorded != base => format!("{recorded} -> {base}"),
        (_, Some(base)) => base.clone(),
        (Some(recorded), None) => recorded.clone(),
        _ => "-".to_string(),
    }
}

fn state_label(project: &ProjectReport) -> String {
    match project.state.as_str() {
        "rebased" => "rebased".to_string(),
        "merged" => "merged".to_string(),
        "up-to-date" => "up to date".to_string(),
        "would-rebase" => "would rebase".to_string(),
        "would-merge" => "would merge".to_string(),
        "continued" => "continued".to_string(),
        "aborted" => "aborted".to_string(),
        "blocked" => "blocked".to_string(),
        "error" => "error".to_string(),
        "skipped" => "skipped".to_string(),
        "conflict" => {
            if project.files.is_empty() {
                "conflict".to_string()
            } else {
                format!(
                    "conflict ({} file{})",
                    project.files.len(),
                    suffix(project.files.len())
                )
            }
        }
        other => other.to_string(),
    }
}

fn suffix(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

#[cfg(test)]
mod tests {
    use super::{ProjectReport, summarize};

    fn report(state: &str) -> ProjectReport {
        ProjectReport {
            project: "api".to_string(),
            worktree: String::new(),
            branch: "feat".to_string(),
            recorded_base: Some("main".to_string()),
            base: Some("origin/main".to_string()),
            state: state.to_string(),
            ahead: 1,
            behind: 1,
            files: Vec::new(),
            message: None,
            stdout: None,
            stderr: None,
        }
    }

    #[test]
    fn summarizes_states() {
        let reports = vec![
            report("rebased"),
            report("up-to-date"),
            report("conflict"),
            report("error"),
            report("blocked"),
        ];
        let summary = summarize(&reports, 7);
        assert_eq!(summary.projects, 7);
        assert_eq!(summary.updated, 1);
        assert_eq!(summary.up_to_date, 1);
        assert_eq!(summary.conflicts, 1);
        assert_eq!(summary.errors, 1);
        assert_eq!(summary.blocked, 1);
        assert_eq!(summary.skipped, 2);
    }
}
