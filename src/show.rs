use crate::git;
use crate::registry::{self, Registry, WorkspaceRecord};
use crate::util;
use crate::workspace;
use anyhow::{Context, Result, bail};
use dialoguer::{FuzzySelect, theme::ColorfulTheme};
use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, clap::Args)]
pub struct ShowArgs {
    #[arg(
        help = "Workspace ID, GROUP/NAME, name, or path; inferred from the current directory when omitted"
    )]
    pub target: Option<String>,
}

#[derive(Serialize)]
struct Details {
    id: String,
    reference: String,
    name: String,
    group: Option<String>,
    source: String,
    path: String,
    branch: String,
    agents: bool,
    created_at: u64,
    updated_at: u64,
    projects: Vec<ProjectDetails>,
}

#[derive(Serialize)]
struct ProjectDetails {
    name: String,
    source: String,
    worktree: String,
    base: Option<String>,
    branch: Option<String>,
    changes: usize,
    present: bool,
}

pub fn run(target: Option<&str>, registry: &Registry, json: bool) -> Result<()> {
    let theme = ColorfulTheme::default();
    let record = resolve(target, registry, &theme)?;
    let details = build(record)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&details)?);
        return Ok(());
    }
    print_human(&details);
    Ok(())
}

fn resolve<'a>(
    target: Option<&str>,
    registry: &'a Registry,
    theme: &ColorfulTheme,
) -> Result<&'a WorkspaceRecord> {
    if let Some(target) = target {
        let matches = registry::find(registry, target)?;
        return select_one(matches, target, theme);
    }

    if let Some(path) = workspace::from_cwd()? {
        let matches = registry::find(registry, &path.to_string_lossy())?;
        if let Some(record) = matches.into_iter().next() {
            return Ok(record);
        }
        bail!("the current directory is not inside a registered workspace");
    }

    if !util::is_interactive() {
        bail!("missing workspace; pass an ID or GROUP/NAME");
    }
    if registry.workspaces.is_empty() {
        bail!("no workspaces found; run grazing create first");
    }
    let labels: Vec<String> = registry
        .workspaces
        .iter()
        .map(|record| {
            format!(
                "{}  ({} project{})",
                record.reference(),
                record.projects.len(),
                if record.projects.len() == 1 { "" } else { "s" }
            )
        })
        .collect();
    let index = FuzzySelect::with_theme(theme)
        .with_prompt("Workspace")
        .items(&labels)
        .default(0)
        .interact()?;
    Ok(&registry.workspaces[index])
}

fn select_one<'a>(
    matches: Vec<&'a WorkspaceRecord>,
    target: &str,
    theme: &ColorfulTheme,
) -> Result<&'a WorkspaceRecord> {
    match matches.len() {
        0 => bail!("workspace {target} does not exist"),
        1 => Ok(matches[0]),
        _ => {
            if !util::is_interactive() {
                let references = matches
                    .iter()
                    .map(|record| record.reference())
                    .collect::<Vec<_>>()
                    .join(", ");
                bail!("workspace name {target} is ambiguous; use GROUP/NAME ({references})");
            }
            let labels: Vec<String> = matches.iter().map(|record| record.reference()).collect();
            let index = FuzzySelect::with_theme(theme)
                .with_prompt("Workspace")
                .items(&labels)
                .default(0)
                .interact()?;
            Ok(matches[index])
        }
    }
}

fn build(record: &WorkspaceRecord) -> Result<Details> {
    let mut projects = Vec::new();
    let mut seen = HashSet::new();
    if record.path.is_dir() {
        for worktree in workspace::worktrees(&record.path)? {
            let info = git::worktree_info(&worktree)?;
            let name = info
                .common_dir
                .parent()
                .and_then(Path::file_name)
                .map(|name| name.to_string_lossy().to_string())
                .or_else(|| {
                    worktree
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string())
                })
                .context("cannot determine the project name")?;
            let project = record.projects.iter().find(|project| project.name == name);
            seen.insert(name.clone());
            projects.push(ProjectDetails {
                name,
                source: project
                    .map(|project| project.path.display().to_string())
                    .unwrap_or_default(),
                worktree: worktree.display().to_string(),
                base: project.and_then(|project| project.base.clone()),
                branch: info.branch,
                changes: git::change_count(&worktree),
                present: true,
            });
        }
    }
    for project in &record.projects {
        if seen.contains(&project.name) {
            continue;
        }
        projects.push(ProjectDetails {
            name: project.name.clone(),
            source: project.path.display().to_string(),
            worktree: record.path.join(&project.name).display().to_string(),
            base: project.base.clone(),
            branch: None,
            changes: 0,
            present: false,
        });
    }
    projects.sort_by_cached_key(|project| project.name.to_lowercase());

    Ok(Details {
        id: record.id.clone(),
        reference: record.reference(),
        name: record.name.clone(),
        group: record.group.clone(),
        source: record.source.display().to_string(),
        path: record.path.display().to_string(),
        branch: record.branch.clone(),
        agents: record.path.join("AGENTS.md").is_file(),
        created_at: record.created_at,
        updated_at: record.updated_at,
        projects,
    })
}

fn print_human(details: &Details) {
    println!("workspace  {}", details.reference);
    println!("id         {}", details.id);
    println!("branch     {}", details.branch);
    println!(
        "source     {}",
        util::display_path(Path::new(&details.source))
    );
    println!(
        "path       {}",
        util::display_path(Path::new(&details.path))
    );
    println!(
        "agents     {}",
        if details.agents { "present" } else { "absent" }
    );
    println!();

    let name_width = details
        .projects
        .iter()
        .map(|project| project.name.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let base_width = details
        .projects
        .iter()
        .map(|project| project.base_label().chars().count())
        .chain(std::iter::once("BASE".len()))
        .max()
        .unwrap_or(0);
    let branch_width = details
        .projects
        .iter()
        .map(|project| project.branch_label().chars().count())
        .chain(std::iter::once("BRANCH".len()))
        .max()
        .unwrap_or(0);
    let status_width = details
        .projects
        .iter()
        .map(|project| project.status_label().chars().count())
        .chain(std::iter::once("STATUS".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<base_width$}  {:<branch_width$}  {:<status_width$}  WORKTREE",
        "PROJECT", "BASE", "BRANCH", "STATUS"
    );
    for project in &details.projects {
        println!(
            "{:<name_width$}  {:<base_width$}  {:<branch_width$}  {:<status_width$}  {}",
            project.name,
            project.base_label(),
            project.branch_label(),
            project.status_label(),
            util::display_path(Path::new(&project.worktree))
        );
    }
}

impl ProjectDetails {
    fn base_label(&self) -> String {
        self.base.clone().unwrap_or_else(|| "-".to_string())
    }

    fn branch_label(&self) -> String {
        self.branch.clone().unwrap_or_else(|| "-".to_string())
    }

    fn status_label(&self) -> String {
        if !self.present {
            return "missing".to_string();
        }
        match self.changes {
            0 => "clean".to_string(),
            1 => "1 change".to_string(),
            count => format!("{count} changes"),
        }
    }
}
