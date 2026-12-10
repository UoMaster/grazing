use crate::details;
use crate::registry::{self, Registry, WorkspaceRecord};
use crate::util;
use anyhow::{Result, anyhow, bail};
use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, clap::Args)]
pub struct ProjectsArgs {
    #[arg(help = "Filter by project name (case-insensitive substring)")]
    pub project: Option<String>,
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "ID|GROUP/NAME|PATH",
        help = "Only show projects in this workspace"
    )]
    pub workspace: Option<String>,
    #[arg(
        long,
        conflicts_with = "missing",
        help = "Only show projects with uncommitted changes"
    )]
    pub dirty: bool,
    #[arg(long, help = "Only show projects whose worktree is missing")]
    pub missing: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Serialize)]
struct Output {
    projects: Vec<Entry>,
}

#[derive(Serialize)]
struct Entry {
    workspace: String,
    workspace_id: String,
    workspace_path: String,
    name: String,
    source: String,
    worktree: String,
    base: Option<String>,
    branch: Option<String>,
    status: String,
    changes: usize,
    present: bool,
}

pub fn run(args: ProjectsArgs, registry: &mut Registry) -> Result<()> {
    registry::reconcile(registry)?;
    let selected = match args.workspace.as_deref() {
        Some(target) => Some(find_workspace(registry, target)?.id.clone()),
        None => None,
    };
    let needle = args
        .project
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_lowercase);

    let mut entries = Vec::new();
    let records = registry
        .workspaces
        .iter()
        .filter(|record| selected.as_ref().is_none_or(|id| id == &record.id))
        .collect::<Vec<_>>();
    for details in inspect_all(&records)? {
        for project in details.projects {
            if needle
                .as_ref()
                .is_some_and(|needle| !project.name.to_lowercase().contains(needle))
            {
                continue;
            }
            if args.dirty && (!project.present || project.changes == 0) {
                continue;
            }
            if args.missing && project.present {
                continue;
            }
            entries.push(Entry {
                workspace: details.reference.clone(),
                workspace_id: details.id.clone(),
                workspace_path: details.path.clone(),
                status: project.status_label(),
                name: project.name,
                source: project.source,
                worktree: project.worktree,
                base: project.base,
                branch: project.branch,
                changes: project.changes,
                present: project.present,
            });
        }
    }
    entries.sort_by_cached_key(|entry| (entry.name.to_lowercase(), entry.workspace.to_lowercase()));

    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&Output { projects: entries })?
        );
        return Ok(());
    }
    print_human(&entries, &args, needle.as_deref());
    Ok(())
}

fn inspect_all(records: &[&WorkspaceRecord]) -> Result<Vec<details::WorkspaceDetails>> {
    if records.is_empty() {
        return Ok(Vec::new());
    }
    if records.len() == 1 {
        return Ok(vec![details::build(records[0])?]);
    }
    let workers = std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .min(8)
        .min(records.len());
    let chunk_size = records.len().div_ceil(workers);
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for chunk in records.chunks(chunk_size) {
            handles.push(scope.spawn(move || {
                chunk
                    .iter()
                    .map(|record| details::build(record))
                    .collect::<Result<Vec<_>>>()
            }));
        }
        let mut output = Vec::with_capacity(records.len());
        for handle in handles {
            let inspected = handle
                .join()
                .map_err(|_| anyhow!("workspace inspection panicked"))??;
            output.extend(inspected);
        }
        Ok(output)
    })
}

fn find_workspace<'a>(registry: &'a Registry, target: &str) -> Result<&'a WorkspaceRecord> {
    let matches = registry::find(registry, target)?;
    match matches.len() {
        0 => bail!("workspace {target} does not exist"),
        1 => Ok(matches[0]),
        _ => {
            let references = matches
                .iter()
                .map(|record| record.reference())
                .collect::<Vec<_>>()
                .join(", ");
            bail!("workspace name {target} is ambiguous; use GROUP/NAME ({references})")
        }
    }
}

fn print_human(entries: &[Entry], args: &ProjectsArgs, needle: Option<&str>) {
    if entries.is_empty() {
        if let Some(needle) = needle {
            println!("No projects match {needle:?}.");
        } else if args.dirty {
            println!("No projects have uncommitted changes.");
        } else if args.missing {
            println!("No project worktrees are missing.");
        } else {
            println!("No projects in any workspace yet.");
        }
        return;
    }

    let workspace_width = entries
        .iter()
        .map(|entry| entry.workspace.chars().count())
        .chain(std::iter::once("WORKSPACE".len()))
        .max()
        .unwrap_or(0);
    let id_width = entries
        .iter()
        .map(|entry| entry.workspace_id.len())
        .chain(std::iter::once("ID".len()))
        .max()
        .unwrap_or(0);
    let name_width = entries
        .iter()
        .map(|entry| entry.name.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let branch_width = entries
        .iter()
        .map(|entry| entry.branch_label().chars().count())
        .chain(std::iter::once("BRANCH".len()))
        .max()
        .unwrap_or(0);
    let status_width = entries
        .iter()
        .map(|entry| entry.status.chars().count())
        .chain(std::iter::once("STATUS".len()))
        .max()
        .unwrap_or(0);

    println!(
        "{:<workspace_width$}  {:<id_width$}  {:<name_width$}  {:<branch_width$}  {:<status_width$}  WORKTREE",
        "WORKSPACE", "ID", "PROJECT", "BRANCH", "STATUS"
    );
    for entry in entries {
        println!(
            "{:<workspace_width$}  {:<id_width$}  {:<name_width$}  {:<branch_width$}  {:<status_width$}  {}",
            entry.workspace,
            entry.workspace_id,
            entry.name,
            entry.branch_label(),
            entry.status,
            util::display_path(Path::new(&entry.worktree))
        );
    }
    println!();

    let workspaces = entries
        .iter()
        .map(|entry| entry.workspace.as_str())
        .collect::<HashSet<_>>()
        .len();
    println!(
        "{} project{} across {} workspace{}",
        entries.len(),
        if entries.len() == 1 { "" } else { "s" },
        workspaces,
        if workspaces == 1 { "" } else { "s" }
    );
}

impl Entry {
    fn branch_label(&self) -> String {
        self.branch.clone().unwrap_or_else(|| "-".to_string())
    }
}
