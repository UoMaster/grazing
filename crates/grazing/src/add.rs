use crate::base;
use crate::git;
use crate::project::{self, Project};
use crate::registry::{self, ProjectRecord, Registry, WorkspaceRecord};
use crate::util;
use crate::workspace;
use crate::worktree::{self, Spec};
use anyhow::{Context, Result, anyhow, bail};
use dialoguer::{Confirm, FuzzySelect, MultiSelect, theme::ColorfulTheme};
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, clap::Args)]
pub struct AddArgs {
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "NAME|GROUP/NAME|PATH",
        help = "Workspace to add to; prompted if omitted"
    )]
    pub workspace: Option<PathBuf>,
    #[arg(
        long,
        value_name = "DIR",
        help = "Directory that contains the projects; inferred from the workspace when omitted"
    )]
    pub dir: Option<PathBuf>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Project to add; repeat for several projects"
    )]
    pub projects: Vec<String>,
    #[arg(
        short = 'b',
        long = "base",
        value_name = "[PROJECT=]BRANCH",
        help = "Base branch, optionally per project; repeatable"
    )]
    pub bases: Vec<String>,
    #[arg(short = 'y', long, help = "Skip the confirmation prompt")]
    pub yes: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

struct WorkspaceInfo {
    branch: String,
    parent: PathBuf,
    existing: HashSet<String>,
}

#[derive(Serialize)]
struct JsonOutput {
    workspace: String,
    id: String,
    branch: String,
    projects: Vec<JsonProject>,
}

#[derive(Serialize)]
struct JsonProject {
    name: String,
    path: String,
    base: String,
    branch: String,
}

pub fn run(args: AddArgs, registry: &mut Registry) -> Result<()> {
    let theme = ColorfulTheme::default();
    registry::reconcile(registry)?;
    let index = resolve_workspace(registry, args.workspace.as_deref(), &theme)?;
    let record = registry.workspaces[index].clone();
    let info = inspect_workspace(&record, args.dir.as_deref())?;

    let available = project::scan(&info.parent)?;
    if available.is_empty() {
        bail!("no Git projects found in {}", info.parent.display());
    }
    let selected = select_projects(&available, &info.existing, &args.projects, &theme)?;

    let base_args = base::parse_bases(&args.bases)?;
    for name in base_args.per_project.keys() {
        if !selected.iter().any(|project| &project.name == name) {
            bail!("--base {name}=... refers to a project that is not selected");
        }
    }

    for project in &selected {
        let dest = record.path.join(&project.name);
        if dest.exists() {
            bail!("{} already exists", dest.display());
        }
    }

    let branch_lists = base::load_branches(&selected)?;
    let bases = base::resolve_bases(&selected, &base_args, &info.branch, &branch_lists, &theme)?;
    let entries: Vec<Spec> = selected
        .iter()
        .map(|project| Spec {
            name: project.name.clone(),
            project: project.path.clone(),
            base: bases[&project.name].clone(),
            branch: info.branch.clone(),
            dest: record.path.join(&project.name),
        })
        .collect();

    if !args.json {
        print_plan(&record.path, &record.id, &info.branch, &entries);
    }

    if !args.yes && util::is_interactive() {
        let confirmed = Confirm::with_theme(&theme)
            .with_prompt("Add projects?")
            .default(true)
            .interact()?;
        if !confirmed {
            if !args.json {
                println!("cancelled");
            }
            return Ok(());
        }
    }

    worktree::create_all(&entries)?;

    let projects: Vec<ProjectRecord> = entries
        .iter()
        .map(|entry| {
            let metadata = git::base_metadata(&entry.project, &entry.base);
            ProjectRecord {
                name: entry.name.clone(),
                path: entry.project.clone(),
                worktree: entry.dest.clone(),
                base: Some(entry.base.clone()),
                base_oid: metadata.base_oid,
                base_upstream: metadata.base_upstream,
            }
        })
        .collect();
    let original = registry.workspaces[index].clone();
    registry::upsert_projects(&mut registry.workspaces[index], projects);
    registry.workspaces[index].updated_at = registry::now();
    if let Err(error) = registry::save(registry) {
        registry.workspaces[index] = original;
        worktree::remove_all(&entries);
        return Err(error);
    }

    if args.json {
        print_json(&record.path, &record.id, &info.branch, &entries)?;
    } else {
        print_success(&record.path, &record.id, &entries);
    }
    Ok(())
}

fn resolve_workspace(
    registry: &Registry,
    value: Option<&Path>,
    theme: &ColorfulTheme,
) -> Result<usize> {
    if let Some(value) = value {
        let target = value.to_string_lossy();
        let matches = registry::find(registry, &target)?;
        return select_record(registry, matches, &target, theme);
    }

    if let Some(path) = workspace::from_cwd()? {
        let target = path.to_string_lossy();
        let matches = registry::find(registry, &target)?;
        if let Some(record) = matches.into_iter().next() {
            return record_index(registry, record);
        }
        bail!("the current directory is not inside a registered workspace");
    }

    if !util::is_interactive() {
        bail!("missing --workspace; pass an ID or GROUP/NAME");
    }
    if registry.workspaces.is_empty() {
        bail!("no workspaces found; run grazing create first");
    }
    let labels: Vec<String> = registry.workspaces.iter().map(workspace_label).collect();
    Ok(FuzzySelect::with_theme(theme)
        .with_prompt("Workspace")
        .items(&labels)
        .default(0)
        .interact()?)
}

fn select_record(
    registry: &Registry,
    matches: Vec<&WorkspaceRecord>,
    target: &str,
    theme: &ColorfulTheme,
) -> Result<usize> {
    match matches.len() {
        0 => bail!("workspace {target} does not exist"),
        1 => record_index(registry, matches[0]),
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
            record_index(registry, matches[index])
        }
    }
}

fn record_index(registry: &Registry, record: &WorkspaceRecord) -> Result<usize> {
    registry
        .workspaces
        .iter()
        .position(|workspace| workspace.id == record.id)
        .with_context(|| format!("workspace {} is not in the registry", record.reference()))
}

fn workspace_label(record: &WorkspaceRecord) -> String {
    format!(
        "{}  ({} project{})",
        record.reference(),
        record.projects.len(),
        if record.projects.len() == 1 { "" } else { "s" }
    )
}

fn inspect_workspace(record: &WorkspaceRecord, dir: Option<&Path>) -> Result<WorkspaceInfo> {
    let inspection = workspace::inspect(&record.path)?;
    if inspection.branch != record.branch {
        bail!(
            "workspace {} registry says branch {} but its worktrees are on {}; check out {} in the worktrees or recreate the workspace",
            record.path.display(),
            record.branch,
            inspection.branch,
            record.branch
        );
    }
    let parent = match dir {
        Some(dir) => util::ensure_absolute_dir(dir)?,
        None => util::ensure_absolute_dir(&record.source).with_context(|| {
            format!(
                "cannot open the projects directory {} recorded for {}; pass --dir",
                record.source.display(),
                record.path.display()
            )
        })?,
    };
    let mut existing: HashSet<String> = record
        .projects
        .iter()
        .map(|project| project.name.clone())
        .collect();
    for (name, _) in &inspection.projects {
        existing.insert(name.clone());
    }
    Ok(WorkspaceInfo {
        branch: record.branch.clone(),
        parent,
        existing,
    })
}

fn select_projects(
    available: &[Project],
    existing: &HashSet<String>,
    requested: &[String],
    theme: &ColorfulTheme,
) -> Result<Vec<Project>> {
    if !requested.is_empty() {
        let mut selected = Vec::new();
        let mut seen = HashSet::new();
        for name in requested {
            if !seen.insert(name.clone()) {
                bail!("project {name} selected more than once");
            }
            let project = available
                .iter()
                .find(|project| &project.name == name)
                .ok_or_else(|| anyhow!("{name} is not a Git project in this directory"))?;
            if existing.contains(name) {
                bail!("project {name} is already in the workspace");
            }
            if !project.has_commits {
                bail!("project {name} has no commits; make an initial commit first");
            }
            selected.push(project.clone());
        }
        return Ok(selected);
    }

    let candidates: Vec<&Project> = available
        .iter()
        .filter(|project| project.has_commits && !existing.contains(&project.name))
        .collect();
    if candidates.is_empty() {
        bail!("no projects available to add to this workspace");
    }
    if !util::is_interactive() {
        let names = candidates
            .iter()
            .map(|project| project.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        bail!("no projects selected; pass --project NAME (available: {names})");
    }

    let labels: Vec<String> = candidates
        .iter()
        .map(|project| {
            format!(
                "{}  ({}, {})",
                project.name,
                project.branch_label(),
                project.status_label()
            )
        })
        .collect();
    let picks = MultiSelect::with_theme(theme)
        .with_prompt("Select projects to add (space toggles, enter confirms)")
        .items(&labels)
        .interact()?;
    if picks.is_empty() {
        bail!("no projects selected");
    }
    Ok(picks
        .into_iter()
        .map(|index| candidates[index].clone())
        .collect())
}

fn print_plan(workspace: &Path, id: &str, branch: &str, entries: &[Spec]) {
    println!("workspace  {}", workspace.display());
    println!("id         {id}");
    println!("branch     {branch}");
    println!();
    let name_width = entries
        .iter()
        .map(|entry| entry.name.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let base_width = entries
        .iter()
        .map(|entry| entry.base.chars().count())
        .chain(std::iter::once("BASE".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<base_width$}  WORKTREE",
        "PROJECT", "BASE"
    );
    for entry in entries {
        println!(
            "{:<name_width$}  {:<base_width$}  {}",
            entry.name,
            entry.base,
            entry.dest.display()
        );
    }
}

fn print_success(workspace: &Path, id: &str, entries: &[Spec]) {
    println!("added to {}", workspace.display());
    println!("  id {id}");
    for entry in entries {
        println!(
            "  {}  branch {} from {}  -> {}",
            entry.name,
            entry.branch,
            entry.base,
            entry.dest.display()
        );
    }
}

fn print_json(workspace: &Path, id: &str, branch: &str, entries: &[Spec]) -> Result<()> {
    let output = JsonOutput {
        workspace: workspace.display().to_string(),
        id: id.to_string(),
        branch: branch.to_string(),
        projects: entries
            .iter()
            .map(|entry| JsonProject {
                name: entry.name.clone(),
                path: entry.dest.display().to_string(),
                base: entry.base.clone(),
                branch: entry.branch.clone(),
            })
            .collect(),
    };
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
