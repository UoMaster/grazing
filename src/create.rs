use crate::git;
use crate::project::{self, Project};
use crate::util;
use anyhow::{Context, Result, anyhow, bail};
use dialoguer::{Confirm, FuzzySelect, Input, MultiSelect, theme::ColorfulTheme};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, clap::Args)]
pub struct CreateArgs {
    #[arg(help = "Workspace name, also used as the new branch name in every selected project")]
    pub name: Option<String>,
    #[arg(
        long,
        value_name = "DIR",
        default_value = ".",
        help = "Directory that contains the projects"
    )]
    pub dir: PathBuf,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Project to include; repeat for several projects"
    )]
    pub projects: Vec<String>,
    #[arg(
        short = 'b',
        long = "base",
        value_name = "[PROJECT=]BRANCH",
        help = "Base branch, optionally per project; repeatable"
    )]
    pub bases: Vec<String>,
    #[arg(long, help = "Do not copy AGENTS.md into the workspace")]
    pub skip_agents: bool,
    #[arg(short = 'y', long, help = "Skip the confirmation prompt")]
    pub yes: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

struct BaseArgs {
    default: Option<String>,
    per_project: HashMap<String, String>,
}

struct PlanEntry {
    name: String,
    path: PathBuf,
    base: String,
    branch: String,
    dest: PathBuf,
}

#[derive(Serialize)]
struct JsonOutput {
    workspace: String,
    agents: Option<String>,
    projects: Vec<JsonProject>,
}

#[derive(Serialize)]
struct JsonProject {
    name: String,
    path: String,
    base: String,
    branch: String,
}

pub fn run(args: CreateArgs) -> Result<()> {
    let theme = ColorfulTheme::default();
    let parent = util::ensure_absolute_dir(&args.dir)?;
    let available = project::scan(&parent)?;
    if available.is_empty() {
        bail!("no Git projects found in {}", parent.display());
    }

    let selected = select_projects(&available, &args.projects, &theme)?;
    let name = resolve_name(&args.name, &theme)?;
    let base_args = parse_bases(&args.bases)?;
    for project_name in base_args.per_project.keys() {
        if !selected.iter().any(|project| &project.name == project_name) {
            bail!("--base {project_name}=... refers to a project that is not selected");
        }
    }
    let workspace = util::workspace_root()?.join(&name);
    if workspace.exists() {
        bail!("workspace {} already exists", workspace.display());
    }

    let bases = resolve_bases(&selected, &base_args, &name, &theme)?;

    let agents = if args.skip_agents {
        None
    } else {
        find_agents_file(&parent)?
    };
    let entries: Vec<PlanEntry> = selected
        .iter()
        .map(|project| PlanEntry {
            name: project.name.clone(),
            path: project.path.clone(),
            base: bases[&project.name].clone(),
            branch: name.clone(),
            dest: workspace.join(&project.name),
        })
        .collect();

    if !args.json {
        print_plan(&workspace, agents.as_deref(), &entries);
    }

    if !args.yes && util::is_interactive() {
        let confirmed = Confirm::with_theme(&theme)
            .with_prompt("Create workspace?")
            .default(true)
            .interact()?;
        if !confirmed {
            if !args.json {
                println!("cancelled");
            }
            return Ok(());
        }
    }

    execute(&workspace, agents.as_deref(), &entries)?;

    if args.json {
        print_json(&workspace, agents.as_deref(), &entries)?;
    } else {
        print_success(&workspace, agents.as_deref(), &entries);
    }
    Ok(())
}

fn select_projects(
    available: &[Project],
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
            if !project.has_commits {
                bail!("project {name} has no commits; make an initial commit first");
            }
            selected.push(project.clone());
        }
        return Ok(selected);
    }

    let selectable: Vec<&Project> = available
        .iter()
        .filter(|project| project.has_commits)
        .collect();
    if selectable.is_empty() {
        bail!("no Git projects with commits found in this directory");
    }
    if !util::is_interactive() {
        let names = selectable
            .iter()
            .map(|project| project.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        bail!("no projects selected; pass --project NAME (available: {names})");
    }

    let labels: Vec<String> = selectable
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
        .with_prompt("Select projects (space toggles, enter confirms)")
        .items(&labels)
        .interact()?;
    if picks.is_empty() {
        bail!("no projects selected");
    }
    Ok(picks
        .into_iter()
        .map(|index| selectable[index].clone())
        .collect())
}

fn resolve_name(value: &Option<String>, theme: &ColorfulTheme) -> Result<String> {
    let name = match value {
        Some(name) => name.trim().to_string(),
        None => {
            if !util::is_interactive() {
                bail!("missing workspace name; pass it as the first argument");
            }
            let input: String = Input::with_theme(theme)
                .with_prompt("Workspace name")
                .validate_with(|input: &String| validate_name_basic(input))
                .interact_text()?;
            input.trim().to_string()
        }
    };
    validate_name(&name)?;
    Ok(name)
}

fn validate_name_basic(name: &str) -> Result<()> {
    if name.trim().is_empty() {
        bail!("workspace name cannot be empty");
    }
    if name.trim() != name {
        bail!("workspace name cannot start or end with whitespace");
    }
    if name == "." || name == ".." {
        bail!("workspace name cannot be {name}");
    }
    if name.starts_with('-') {
        bail!("workspace name cannot start with '-'");
    }
    if name.contains('/') || name.contains('\\') {
        bail!("workspace name cannot contain path separators");
    }
    if name.chars().any(char::is_control) {
        bail!("workspace name cannot contain control characters");
    }
    if name.contains("@{") {
        bail!("workspace name cannot contain '@{{'");
    }
    if name.ends_with('.') {
        bail!("workspace name cannot end with '.'");
    }
    if name.ends_with(".lock") {
        bail!("workspace name cannot end with '.lock'");
    }
    Ok(())
}

fn validate_name(name: &str) -> Result<()> {
    validate_name_basic(name)?;
    let output = Command::new("git")
        .args(["check-ref-format", "--branch", name])
        .output()
        .context("failed to run git")?;
    if !output.status.success() {
        bail!("invalid workspace name {name:?}: not a valid Git branch name");
    }
    Ok(())
}

fn parse_bases(values: &[String]) -> Result<BaseArgs> {
    let mut parsed = BaseArgs {
        default: None,
        per_project: HashMap::new(),
    };
    for value in values {
        let value = value.trim();
        if value.is_empty() {
            bail!("--base cannot be empty");
        }
        match value.split_once('=') {
            Some((project, branch)) => {
                let project = project.trim();
                let branch = branch.trim();
                if project.is_empty() || branch.is_empty() {
                    bail!("invalid --base value {value:?}; expected [PROJECT=]BRANCH");
                }
                if parsed
                    .per_project
                    .insert(project.to_string(), branch.to_string())
                    .is_some()
                {
                    bail!("duplicate --base for project {project}");
                }
            }
            None => {
                if parsed.default.replace(value.to_string()).is_some() {
                    bail!("global --base given more than once");
                }
            }
        }
    }
    Ok(parsed)
}

fn resolve_bases(
    projects: &[Project],
    bases: &BaseArgs,
    branch_name: &str,
    theme: &ColorfulTheme,
) -> Result<HashMap<String, String>> {
    let interactive = util::is_interactive();
    let mut branch_lists = HashMap::new();
    for project in projects {
        branch_lists.insert(project.name.clone(), git::branches(&project.path)?);
    }

    let conflicts: Vec<&str> = projects
        .iter()
        .filter(|project| {
            branch_lists[&project.name]
                .iter()
                .any(|branch| branch == branch_name)
        })
        .map(|project| project.name.as_str())
        .collect();
    if !conflicts.is_empty() {
        bail!(
            "branch {branch_name} already exists in {}; choose another workspace name",
            conflicts.join(", ")
        );
    }

    let mut resolved = HashMap::new();
    for project in projects {
        let branches = &branch_lists[&project.name];
        let explicit = bases
            .per_project
            .get(&project.name)
            .or(bases.default.as_ref());
        if let Some(base) = explicit {
            ensure_branch(&project.name, base, branches)?;
            resolved.insert(project.name.clone(), base.clone());
        } else if !interactive {
            let base = project.branch.clone().with_context(|| {
                format!(
                    "cannot determine a base branch for {}; pass --base",
                    project.name
                )
            })?;
            ensure_branch(&project.name, &base, branches)?;
            resolved.insert(project.name.clone(), base);
        }
    }

    if interactive {
        for project in projects {
            if resolved.contains_key(&project.name) {
                continue;
            }
            let branches = &branch_lists[&project.name];
            if branches.is_empty() {
                bail!("{} has no branches", project.name);
            }
            let ordered = ordered_branches(branches, project.branch.as_deref());
            let labels: Vec<String> = ordered
                .iter()
                .map(|branch| {
                    if project.branch.as_deref() == Some(branch.as_str()) {
                        format!("* {branch}")
                    } else {
                        format!("  {branch}")
                    }
                })
                .collect();
            let index = FuzzySelect::with_theme(theme)
                .with_prompt(format!("{} · base branch", project.name))
                .items(&labels)
                .default(0)
                .interact()?;
            resolved.insert(project.name.clone(), ordered[index].clone());
        }
    }

    Ok(resolved)
}

fn ensure_branch(project: &str, base: &str, branches: &[String]) -> Result<()> {
    if branches.iter().any(|branch| branch == base) {
        return Ok(());
    }
    let available = if branches.is_empty() {
        "no branches found".to_string()
    } else {
        format!("available branches: {}", branches.join(", "))
    };
    bail!("branch {base} does not exist in {project}; {available}")
}

fn ordered_branches(branches: &[String], current: Option<&str>) -> Vec<String> {
    let mut ordered = branches.to_vec();
    if let Some(current) = current
        && let Some(index) = ordered.iter().position(|branch| branch == current)
    {
        let branch = ordered.remove(index);
        ordered.insert(0, branch);
    }
    ordered
}

fn find_agents_file(parent: &Path) -> Result<Option<PathBuf>> {
    let mut fallback = None;
    for entry in fs::read_dir(parent)
        .with_context(|| format!("cannot read directory {}", parent.display()))?
    {
        let entry = entry?;
        let file_name = entry.file_name();
        if file_name == OsStr::new("AGENTS.md") && entry.path().is_file() {
            return Ok(Some(entry.path()));
        }
        if fallback.is_none()
            && file_name
                .to_string_lossy()
                .eq_ignore_ascii_case("agents.md")
            && entry.path().is_file()
        {
            fallback = Some(entry.path());
        }
    }
    Ok(fallback)
}

fn print_plan(workspace: &Path, agents: Option<&Path>, entries: &[PlanEntry]) {
    println!("workspace  {}", workspace.display());
    match agents {
        Some(agents) => println!("agents     copy {}", agents.display()),
        None => println!("agents     none"),
    }
    if let Some(entry) = entries.first() {
        println!("branch     {}", entry.branch);
    }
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

fn print_success(workspace: &Path, agents: Option<&Path>, entries: &[PlanEntry]) {
    println!("created {}", workspace.display());
    match agents {
        Some(agents) => println!("  AGENTS.md copied from {}", agents.display()),
        None => println!("  AGENTS.md not copied"),
    }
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

fn print_json(workspace: &Path, agents: Option<&Path>, entries: &[PlanEntry]) -> Result<()> {
    let output = JsonOutput {
        workspace: workspace.display().to_string(),
        agents: agents.map(|path| path.display().to_string()),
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

fn execute(workspace: &Path, agents: Option<&Path>, entries: &[PlanEntry]) -> Result<()> {
    if let Some(parent) = workspace.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create directory {}", parent.display()))?;
    }
    fs::create_dir(workspace)
        .with_context(|| format!("cannot create workspace {}", workspace.display()))?;
    if let Some(agents) = agents
        && let Err(error) = fs::copy(agents, workspace.join("AGENTS.md"))
    {
        let _ = fs::remove_dir_all(workspace);
        return Err(error).with_context(|| format!("cannot copy {}", agents.display()));
    }

    let mut created: Vec<&PlanEntry> = Vec::new();
    for entry in entries {
        match git::create_worktree(&entry.path, &entry.dest, &entry.branch, &entry.base) {
            Ok(()) => created.push(entry),
            Err(error) => {
                let _ = git::remove_worktree(&entry.path, &entry.dest);
                let _ = git::delete_branch(&entry.path, &entry.branch);
                rollback(&created, workspace);
                return Err(error);
            }
        }
    }
    Ok(())
}

fn rollback(created: &[&PlanEntry], workspace: &Path) {
    for entry in created.iter().rev() {
        let _ = git::remove_worktree(&entry.path, &entry.dest);
        let _ = git::delete_branch(&entry.path, &entry.branch);
    }
    let _ = fs::remove_dir_all(workspace);
}
