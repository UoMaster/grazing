use super::parse::relative_time;
use crate::util;
use console::truncate_str;
use std::path::Path;

pub use grazing_schema::{ProjectStatus, StatusOutput as Output, StatusSummary as Summary};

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
        .map(|project| branch_label(project).chars().count())
        .chain(std::iter::once("BRANCH".len()))
        .max()
        .unwrap_or(0);
    let base_width = output
        .projects
        .iter()
        .map(|project| base_label(project).chars().count())
        .chain(std::iter::once("BASE".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<branch_width$}  {:<base_width$}  {:>5}  {:>7}  {:>8}  {:>9}  {:>5}  {:>5}  {:>6}  {:>8}  LAST",
        "PROJECT",
        "BRANCH",
        "BASE",
        "DIRTY",
        "STAGED",
        "UNSTAGED",
        "UNTRACKED",
        "AHEAD",
        "BEHIND",
        "UNPUSHED",
        "CONFLICT"
    );
    for project in &output.projects {
        println!(
            "{:<name_width$}  {:<branch_width$}  {:<base_width$}  {:>5}  {:>7}  {:>8}  {:>9}  {:>5}  {:>5}  {:>6}  {:>8}  {}",
            project.name,
            branch_label(project),
            base_label(project),
            dirty_label(project),
            staged_label(project),
            unstaged_label(project),
            untracked_label(project),
            ahead_label(project),
            behind_label(project),
            unpushed_label(project),
            conflict_label(project),
            last_label(project)
        );
    }
    println!();
    println!("{}", summary_line(&output.summary));
    println!(
        "ahead/behind compare against the local base ref or its upstream when configured (no fetch); run `grazing status --fetch` to update from remotes"
    );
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

fn count_label(value: Option<usize>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}

fn branch_label(project: &ProjectStatus) -> String {
    if !project.present {
        return "-".to_string();
    }
    project
        .branch
        .clone()
        .unwrap_or_else(|| "detached".to_string())
}

fn base_label(project: &ProjectStatus) -> String {
    let Some(base) = &project.base else {
        return "-".to_string();
    };
    if let Some(name) = project
        .resolved_base
        .as_ref()
        .and_then(|resolved| resolved.ref_name.as_deref())
        && name != base
    {
        return format!("{base}→{name}");
    }
    base.clone()
}

fn dirty_label(project: &ProjectStatus) -> String {
    if !project.present {
        return "missing".to_string();
    }
    if project.error.is_some() {
        return "error".to_string();
    }
    if project.dirty == 0 {
        return "clean".to_string();
    }
    project.dirty.to_string()
}

fn staged_label(project: &ProjectStatus) -> String {
    if !project.present || project.error.is_some() {
        "-".to_string()
    } else {
        project.staged.to_string()
    }
}

fn unstaged_label(project: &ProjectStatus) -> String {
    if !project.present || project.error.is_some() {
        "-".to_string()
    } else {
        project.unstaged.to_string()
    }
}

fn untracked_label(project: &ProjectStatus) -> String {
    if !project.present || project.error.is_some() {
        "-".to_string()
    } else {
        project.untracked.to_string()
    }
}

fn ahead_label(project: &ProjectStatus) -> String {
    count_label(project.ahead)
}

fn behind_label(project: &ProjectStatus) -> String {
    count_label(project.behind)
}

fn unpushed_label(project: &ProjectStatus) -> String {
    count_label(project.unpushed)
}

fn conflict_label(project: &ProjectStatus) -> String {
    if project.conflicts > 0 {
        project.conflicts.to_string()
    } else {
        "-".to_string()
    }
}

fn last_label(project: &ProjectStatus) -> String {
    let Some(commit) = &project.last_commit else {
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
