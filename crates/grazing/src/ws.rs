use crate::git;
use crate::registry::{self, Registry};
use crate::remove;
use crate::report;
use crate::show;
use crate::util;
use crate::workspace;
use anyhow::Result;
use clap::Subcommand;
use console::{Style, truncate_str};
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, clap::Args)]
pub struct WsArgs {
    #[arg(long, global = true, help = "Print the result as JSON")]
    pub json: bool,
    #[command(subcommand)]
    pub command: Option<WsCommand>,
}

#[derive(Debug, Subcommand)]
pub enum WsCommand {
    #[command(about = "List workspaces")]
    Ls,
    #[command(about = "Show workspace details")]
    Show(show::ShowArgs),
    #[command(about = "Remove a workspace", alias = "remove")]
    Rm(remove::RmArgs),
}

#[derive(Serialize)]
struct Workspace {
    id: String,
    parent: Option<String>,
    name: String,
    path: PathBuf,
    intent: Option<String>,
    branches: Vec<String>,
    projects: Vec<String>,
    present: bool,
}

#[derive(Serialize)]
struct Output<'a> {
    directory: &'a Path,
    workspaces: &'a [Workspace],
}

pub fn run(args: WsArgs, registry: &mut Registry) -> Result<()> {
    match args.command {
        None | Some(WsCommand::Ls) => list(registry, args.json),
        Some(WsCommand::Show(show)) => {
            registry::reconcile(registry)?;
            show::run(show.target.as_deref(), registry, args.json)
        }
        Some(WsCommand::Rm(rm)) => {
            registry::reconcile(registry)?;
            remove::workspace(rm, registry, args.json)
        }
    }
}

fn list(registry: &mut Registry, json: bool) -> Result<()> {
    registry::reconcile(registry)?;
    let root = util::workspace_root()?;
    let workspaces = collect(registry);
    if json {
        let output = Output {
            directory: &root,
            workspaces: &workspaces,
        };
        println!("{}", serde_json::to_string_pretty(&output)?);
        return Ok(());
    }
    print_human(&root, &workspaces);
    Ok(())
}

fn collect(registry: &Registry) -> Vec<Workspace> {
    registry
        .workspaces
        .iter()
        .map(|record| {
            let present =
                record.path.is_dir() && workspace::is_workspace(&record.path).unwrap_or(false);
            let (branches, projects) = if present {
                inspect(&record.path).unwrap_or_else(|_| {
                    (
                        vec![record.branch.clone()],
                        record
                            .projects
                            .iter()
                            .map(|project| project.name.clone())
                            .collect(),
                    )
                })
            } else {
                (
                    Vec::new(),
                    record
                        .projects
                        .iter()
                        .map(|project| project.name.clone())
                        .collect(),
                )
            };
            Workspace {
                id: record.id.clone(),
                parent: record.group.clone(),
                name: record.name.clone(),
                path: record.path.clone(),
                intent: record
                    .intent
                    .clone()
                    .filter(|intent| !intent.trim().is_empty()),
                branches,
                projects,
                present,
            }
        })
        .collect()
}

fn inspect(path: &Path) -> Result<(Vec<String>, Vec<String>)> {
    let mut branches = HashSet::new();
    let mut projects = Vec::new();
    for worktree in workspace::worktrees(path)? {
        let fallback = worktree
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        match git::worktree_info(&worktree) {
            Ok(info) => {
                if let Some(branch) = info.branch {
                    branches.insert(branch);
                }
                if let Some(project) = info.common_dir.parent().and_then(Path::file_name) {
                    projects.push(project.to_string_lossy().to_string());
                } else {
                    projects.push(fallback);
                }
            }
            Err(_) => projects.push(fallback),
        }
    }
    projects.sort();
    projects.dedup();
    let mut branches: Vec<String> = branches.into_iter().collect();
    branches.sort();
    Ok((branches, projects))
}

fn print_human(root: &Path, workspaces: &[Workspace]) {
    if workspaces.is_empty() {
        print_empty(root);
        return;
    }
    let id_width = workspaces
        .iter()
        .map(|workspace| workspace.id.len())
        .chain(std::iter::once("ID".len()))
        .max()
        .unwrap_or(0);
    let parent_width = workspaces
        .iter()
        .map(|workspace| workspace.parent_label().chars().count())
        .chain(std::iter::once("PARENT".len()))
        .max()
        .unwrap_or(0);
    let name_width = workspaces
        .iter()
        .map(|workspace| workspace.name.chars().count())
        .chain(std::iter::once("WORKSPACE".len()))
        .max()
        .unwrap_or(0);
    let branch_width = workspaces
        .iter()
        .map(|workspace| workspace.branch_label().chars().count())
        .chain(std::iter::once("BRANCH".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<id_width$}  {:<parent_width$}  {:<name_width$}  {:<branch_width$}  PROJECTS",
        "ID", "PARENT", "WORKSPACE", "BRANCH"
    );
    let indent = id_width + 2 + parent_width + 2;
    let columns = console::Term::stdout().size().1 as usize;
    let intent_width = if columns == 0 {
        80
    } else {
        columns.saturating_sub(indent + 4).max(20)
    };
    for workspace in workspaces {
        println!(
            "{:<id_width$}  {:<parent_width$}  {:<name_width$}  {:<branch_width$}  {}",
            workspace.id,
            workspace.parent_label(),
            workspace.name,
            workspace.branch_label(),
            workspace.projects_label()
        );
        if let Some(intent) = &workspace.intent {
            println!(
                "{:indent$}↳ {}",
                "",
                truncate_str(intent, intent_width, "…")
            );
        }
    }
    println!();
    println!(
        "{} workspace{}",
        workspaces.len(),
        if workspaces.len() == 1 { "" } else { "s" }
    );

    let missing: Vec<&Workspace> = workspaces
        .iter()
        .filter(|workspace| !workspace.present)
        .collect();
    if !missing.is_empty() {
        let references = missing
            .iter()
            .map(|workspace| workspace.reference())
            .collect::<Vec<_>>()
            .join(", ");
        report::warning(&format!(
            "{} {} missing from disk: {references}",
            missing.len(),
            if missing.len() == 1 {
                "workspace is"
            } else {
                "workspaces are"
            }
        ));
    }
}

fn print_empty(root: &Path) {
    let border = Style::new().dim();
    let title = Style::new().bold().cyan();
    let command = Style::new().bold().cyan();
    println!();
    println!(
        "  {} {}",
        border.apply_to("╭─"),
        title.apply_to("No workspaces yet")
    );
    println!("  {}", border.apply_to("│"));
    println!(
        "  {}  Create a workspace from a directory of Git projects:",
        border.apply_to("│")
    );
    println!("  {}", border.apply_to("│"));
    println!(
        "  {}    {}",
        border.apply_to("│"),
        command.apply_to("grazing create uo-work-tree")
    );
    println!("  {}", border.apply_to("│"));
    println!(
        "  {}  Workspaces are stored in {}",
        border.apply_to("│"),
        border.apply_to(util::display_path(root))
    );
    println!(
        "  {}",
        border.apply_to("╰──────────────────────────────────────────────────────")
    );
    println!();
}

impl Workspace {
    fn reference(&self) -> String {
        match &self.parent {
            Some(parent) => format!("{parent}/{}", self.name),
            None => self.name.clone(),
        }
    }

    fn parent_label(&self) -> String {
        self.parent.as_deref().unwrap_or("-").to_string()
    }

    fn branch_label(&self) -> String {
        if self.branches.is_empty() {
            "-".to_string()
        } else {
            self.branches.join(", ")
        }
    }

    fn projects_label(&self) -> String {
        if self.projects.is_empty() {
            "-".to_string()
        } else {
            self.projects.join(", ")
        }
    }
}
