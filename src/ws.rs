use crate::git;
use crate::metadata;
use crate::util;
use crate::workspace;
use anyhow::{Context, Result};
use clap::Subcommand;
use console::Style;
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
}

#[derive(Serialize)]
struct Workspace {
    id: String,
    parent: Option<String>,
    name: String,
    path: PathBuf,
    branches: Vec<String>,
    projects: Vec<String>,
    initialized: bool,
}

#[derive(Serialize)]
struct Output<'a> {
    directory: &'a Path,
    workspaces: &'a [Workspace],
}

pub fn run(args: WsArgs) -> Result<()> {
    match args.command {
        None | Some(WsCommand::Ls) => list(args.json),
    }
}

fn list(json: bool) -> Result<()> {
    let root = util::workspace_root()?;
    let workspaces = collect(&root)?;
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

fn collect(root: &Path) -> Result<Vec<Workspace>> {
    let mut workspaces = Vec::new();
    for entry in workspace::discover(root)? {
        let metadata = metadata::load(&entry.path).with_context(|| {
            format!(
                "cannot read metadata for {}; run `grazing init --force` to rebuild it",
                entry.reference()
            )
        })?;
        let id = metadata
            .as_ref()
            .map(|metadata| metadata.id.clone())
            .unwrap_or_else(|| workspace::id(&entry.reference()));
        let initialized = metadata.is_some();
        let (branches, projects) = inspect(&entry.path)?;
        workspaces.push(Workspace {
            id,
            parent: entry.group,
            name: entry.name,
            path: entry.path,
            branches,
            projects,
            initialized,
        });
    }
    Ok(workspaces)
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
    for workspace in workspaces {
        println!(
            "{:<id_width$}  {:<parent_width$}  {:<name_width$}  {:<branch_width$}  {}",
            workspace.id,
            workspace.parent_label(),
            workspace.name,
            workspace.branch_label(),
            workspace.projects_label()
        );
    }
    println!();
    println!(
        "{} workspace{}",
        workspaces.len(),
        if workspaces.len() == 1 { "" } else { "s" }
    );

    let uninitialized: Vec<&Workspace> = workspaces
        .iter()
        .filter(|workspace| !workspace.initialized)
        .collect();
    if !uninitialized.is_empty() {
        let references = uninitialized
            .iter()
            .map(|workspace| workspace.reference())
            .collect::<Vec<_>>()
            .join(", ");
        let warning = Style::new().bold().yellow();
        eprintln!(
            "{} {} {} not initialized: {references}; run `grazing init`",
            warning.apply_to("warning:").for_stderr(),
            uninitialized.len(),
            if uninitialized.len() == 1 {
                "workspace is"
            } else {
                "workspaces are"
            }
        );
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
        border.apply_to(display_path(root))
    );
    println!(
        "  {}",
        border.apply_to("╰──────────────────────────────────────────────────────")
    );
    println!();
}

fn display_path(path: &Path) -> String {
    if let Ok(home) = util::home_dir()
        && let Ok(relative) = path.strip_prefix(&home)
    {
        if relative.as_os_str().is_empty() {
            return "~".to_string();
        }
        return format!("~/{}", relative.display());
    }
    path.display().to_string()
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
