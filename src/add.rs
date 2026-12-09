use crate::base;
use crate::git;
use crate::project::{self, Project};
use crate::util;
use crate::worktree::{self, Spec};
use anyhow::{Context, Result, anyhow, bail};
use dialoguer::{Confirm, FuzzySelect, MultiSelect, theme::ColorfulTheme};
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, clap::Args)]
pub struct AddArgs {
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "NAME|PATH",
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

pub fn run(args: AddArgs) -> Result<()> {
    let theme = ColorfulTheme::default();
    let workspace = resolve_workspace(args.workspace.as_deref(), &theme)?;
    let info = inspect_workspace(&workspace, args.dir.as_deref())?;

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
        let dest = workspace.join(&project.name);
        if dest.exists() {
            bail!("{} already exists", dest.display());
        }
    }

    let bases = base::resolve_bases(&selected, &base_args, &info.branch, &theme)?;
    let entries: Vec<Spec> = selected
        .iter()
        .map(|project| Spec {
            name: project.name.clone(),
            project: project.path.clone(),
            base: bases[&project.name].clone(),
            branch: info.branch.clone(),
            dest: workspace.join(&project.name),
        })
        .collect();

    if !args.json {
        print_plan(&workspace, &info.branch, &entries);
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

    if args.json {
        print_json(&workspace, &info.branch, &entries)?;
    } else {
        print_success(&workspace, &entries);
    }
    Ok(())
}

fn resolve_workspace(value: Option<&Path>, theme: &ColorfulTheme) -> Result<PathBuf> {
    if let Some(value) = value {
        let text = value.to_string_lossy();
        let path_like = value.is_absolute()
            || text.contains('/')
            || text.contains('\\')
            || text == "."
            || text == "..";
        if path_like {
            return util::ensure_absolute_dir(value);
        }
        let path = util::workspace_root()?.join(value);
        if !path.is_dir() {
            bail!("workspace {} does not exist", path.display());
        }
        return fs::canonicalize(&path)
            .with_context(|| format!("cannot open workspace {}", path.display()));
    }

    if let Some(path) = workspace_from_cwd()? {
        return Ok(path);
    }

    if !util::is_interactive() {
        bail!("missing --workspace; pass --workspace NAME");
    }

    let candidates = workspace_candidates()?;
    if candidates.is_empty() {
        bail!(
            "no workspaces found in {}; run grazing create first",
            util::workspace_root()?.display()
        );
    }
    let labels: Vec<String> = candidates
        .iter()
        .map(|(name, _, count)| {
            format!(
                "{name}  ({count} project{})",
                if *count == 1 { "" } else { "s" }
            )
        })
        .collect();
    let index = FuzzySelect::with_theme(theme)
        .with_prompt("Workspace")
        .items(&labels)
        .default(0)
        .interact()?;
    Ok(candidates[index].1.clone())
}

fn workspace_from_cwd() -> Result<Option<PathBuf>> {
    let cwd = std::env::current_dir().context("cannot determine the current directory")?;
    let cwd = fs::canonicalize(&cwd).unwrap_or(cwd);
    let root = util::workspace_root()?;
    let root = match fs::canonicalize(&root) {
        Ok(root) => root,
        Err(_) => return Ok(None),
    };
    let relative = match cwd.strip_prefix(&root) {
        Ok(relative) => relative,
        Err(_) => return Ok(None),
    };
    let Some(first) = relative.components().next() else {
        return Ok(None);
    };
    let workspace = root.join(first.as_os_str());
    if workspace.is_dir() {
        Ok(Some(workspace))
    } else {
        Ok(None)
    }
}

fn workspace_candidates() -> Result<Vec<(String, PathBuf, usize)>> {
    let root = util::workspace_root()?;
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let mut candidates = Vec::new();
    for entry in
        fs::read_dir(&root).with_context(|| format!("cannot read directory {}", root.display()))?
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
        let count = count_worktrees(&path)?;
        if count > 0 {
            candidates.push((name, path, count));
        }
    }
    candidates.sort_by_cached_key(|(name, _, _)| name.to_lowercase());
    Ok(candidates)
}

fn count_worktrees(workspace: &Path) -> Result<usize> {
    let mut count = 0;
    for entry in fs::read_dir(workspace)
        .with_context(|| format!("cannot read directory {}", workspace.display()))?
    {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_dir() && git::is_repo(&path) {
            count += 1;
        }
    }
    Ok(count)
}

fn inspect_workspace(workspace: &Path, dir: Option<&Path>) -> Result<WorkspaceInfo> {
    let mut branch: Option<String> = None;
    let mut parent: Option<PathBuf> = None;
    let mut existing = HashSet::new();

    for entry in fs::read_dir(workspace)
        .with_context(|| format!("cannot read directory {}", workspace.display()))?
    {
        let entry = entry?;
        let worktree = entry.path();
        if !worktree.is_dir() || !git::is_repo(&worktree) {
            continue;
        }
        let info = git::worktree_info(&worktree)?;
        let current = info.branch.ok_or_else(|| {
            anyhow!(
                "cannot read the branch checked out in {}; the worktree may have a detached HEAD",
                worktree.display()
            )
        })?;
        if let Some(known) = &branch {
            if known != &current {
                bail!(
                    "workspace {} mixes branches {known} and {current}",
                    workspace.display()
                );
            }
        } else {
            branch = Some(current);
        }

        let project = info
            .common_dir
            .parent()
            .with_context(|| format!("cannot locate the project for {}", worktree.display()))?;
        let name = project
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .with_context(|| format!("cannot read the project name for {}", worktree.display()))?;
        existing.insert(name);
        let project_parent = project.parent().with_context(|| {
            format!(
                "cannot locate the projects directory for {}",
                worktree.display()
            )
        })?;
        if let Some(known) = &parent {
            if known != project_parent {
                bail!(
                    "workspace {} contains projects from different directories",
                    workspace.display()
                );
            }
        } else {
            parent = Some(project_parent.to_path_buf());
        }
    }

    let branch =
        branch.with_context(|| format!("{} is not a grazing workspace", workspace.display()))?;
    let parent = match dir {
        Some(dir) => util::ensure_absolute_dir(dir)?,
        None => {
            let parent = parent.with_context(|| {
                format!(
                    "cannot infer the projects directory for {}; pass --dir",
                    workspace.display()
                )
            })?;
            util::ensure_absolute_dir(&parent)?
        }
    };
    Ok(WorkspaceInfo {
        branch,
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

fn print_plan(workspace: &Path, branch: &str, entries: &[Spec]) {
    println!("workspace  {}", workspace.display());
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

fn print_success(workspace: &Path, entries: &[Spec]) {
    println!("added to {}", workspace.display());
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

fn print_json(workspace: &Path, branch: &str, entries: &[Spec]) -> Result<()> {
    let output = JsonOutput {
        workspace: workspace.display().to_string(),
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
