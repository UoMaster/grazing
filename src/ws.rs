use crate::git;
use crate::util;
use anyhow::{Context, Result};
use clap::Subcommand;
use console::Style;
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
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
    name: String,
    path: PathBuf,
    branches: Vec<String>,
    projects: Vec<String>,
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
    let mut workspaces = collect(&root)?;
    assign_ids(&mut workspaces);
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
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let mut workspaces = Vec::new();
    for entry in
        fs::read_dir(root).with_context(|| format!("cannot read directory {}", root.display()))?
    {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        if let Some(workspace) = inspect(name, path)? {
            workspaces.push(workspace);
        }
    }
    workspaces.sort_by_cached_key(|workspace| workspace.name.to_lowercase());
    Ok(workspaces)
}

fn inspect(name: String, path: PathBuf) -> Result<Option<Workspace>> {
    let mut worktrees = Vec::new();
    for entry in
        fs::read_dir(&path).with_context(|| format!("cannot read directory {}", path.display()))?
    {
        let entry = entry?;
        let worktree = entry.path();
        if worktree.is_dir() && git::is_repo(&worktree) {
            worktrees.push(worktree);
        }
    }
    if worktrees.is_empty() {
        return Ok(None);
    }

    let mut branches = HashSet::new();
    let mut projects = Vec::new();
    for worktree in worktrees {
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

    Ok(Some(Workspace {
        id: String::new(),
        name,
        path,
        branches,
        projects,
    }))
}

fn assign_ids(workspaces: &mut [Workspace]) {
    let mut length = 12;
    loop {
        let mut seen = HashSet::new();
        let unique = workspaces
            .iter()
            .all(|workspace| seen.insert(workspace_id(&workspace.name, length)));
        if unique || length == 16 {
            break;
        }
        length = 16;
    }
    for workspace in workspaces.iter_mut() {
        workspace.id = workspace_id(&workspace.name, length);
    }
}

fn workspace_id(name: &str, length: usize) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in name.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")[..length].to_string()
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
        "{:<id_width$}  {:<name_width$}  {:<branch_width$}  PROJECTS",
        "ID", "WORKSPACE", "BRANCH"
    );
    for workspace in workspaces {
        println!(
            "{:<id_width$}  {:<name_width$}  {:<branch_width$}  {}",
            workspace.id,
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
