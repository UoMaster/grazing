use crate::base;
use crate::branch;
use crate::clipboard;
use crate::name;
use crate::project::{self, Project};
use crate::registry::{self, ProjectRecord, Registry, WorkspaceRecord};
use crate::util;
use crate::workspace;
use crate::worktree::{self, Spec};
use anyhow::{Context, Result, anyhow, bail};
use dialoguer::{Confirm, MultiSelect, theme::ColorfulTheme};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, clap::Args)]
pub struct CreateArgs {
    #[arg(help = "Workspace name, also used as the new branch name in every selected project")]
    pub name: Option<String>,
    #[arg(
        long,
        value_name = "TEXT",
        conflicts_with = "name",
        help = "Describe the work and let the model suggest branch names"
    )]
    pub describe: Option<String>,
    #[arg(
        long,
        value_name = "N",
        help = "Use suggestion N without prompting (1-3)"
    )]
    pub pick: Option<usize>,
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
    #[arg(long, help = "Do not copy the workspace path to the clipboard")]
    pub no_copy: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Serialize)]
struct JsonOutput {
    workspace: String,
    id: String,
    intent: Option<String>,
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

pub fn run(args: CreateArgs, registry: &mut Registry) -> Result<()> {
    if args.pick.is_some() && args.describe.is_none() {
        bail!("--pick can only be used with --describe");
    }
    let theme = ColorfulTheme::default();
    let parent = util::ensure_absolute_dir(&args.dir)?;
    let available = project::scan(&parent)?;
    if available.is_empty() {
        bail!("no Git projects found in {}", parent.display());
    }

    let selected = select_projects(&available, &args.projects, &theme)?;
    let base_args = base::parse_bases(&args.bases)?;
    for project_name in base_args.per_project.keys() {
        if !selected.iter().any(|project| &project.name == project_name) {
            bail!("--base {project_name}=... refers to a project that is not selected");
        }
    }
    let branch_lists = base::load_branches(&selected)?;
    let (name, intent) = resolve_name(&args, &selected, &branch_lists, &theme)?;
    let workspace_root = util::workspace_root()?;
    let group = workspace_group(&parent)?;
    let group_path = workspace_root.join(&group);
    if group_path.is_dir() && workspace::is_workspace(&group_path)? {
        bail!(
            "cannot use {} as the workspace group because it is an existing workspace",
            group_path.display()
        );
    }
    let workspace = group_path.join(&name);
    if workspace.exists() {
        bail!("workspace {} already exists", workspace.display());
    }

    let bases = base::resolve_bases(&selected, &base_args, &name, &branch_lists, &theme)
        .with_context(|| format!("cannot create workspace {name}"))?;

    let agents = if args.skip_agents {
        None
    } else {
        find_agents_file(&parent)?
    };
    let entries: Vec<Spec> = selected
        .iter()
        .map(|project| Spec {
            name: project.name.clone(),
            project: project.path.clone(),
            base: bases[&project.name].clone(),
            branch: name.clone(),
            dest: workspace.join(&project.name),
        })
        .collect();

    let timestamp = registry::now();
    let record = WorkspaceRecord {
        id: workspace::id(&format!("{group}/{name}")),
        name: name.clone(),
        group: Some(group.clone()),
        source: parent.clone(),
        branch: name.clone(),
        intent: intent.clone(),
        path: workspace.clone(),
        created_at: timestamp,
        updated_at: timestamp,
        projects: entries
            .iter()
            .map(|entry| ProjectRecord {
                name: entry.name.clone(),
                path: entry.project.clone(),
                worktree: entry.dest.clone(),
                base: Some(entry.base.clone()),
            })
            .collect(),
    };
    if registry
        .workspaces
        .iter()
        .any(|existing| existing.id == record.id)
    {
        bail!(
            "workspace id {} already exists; choose another workspace name",
            record.id
        );
    }

    if !args.json {
        print_plan(
            &workspace,
            &record.id,
            intent.as_deref(),
            agents.as_deref(),
            &entries,
        );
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

    registry.workspaces.push(record.clone());
    registry
        .workspaces
        .sort_by_cached_key(|workspace| workspace.reference().to_lowercase());
    if let Err(error) = registry::save(registry) {
        registry
            .workspaces
            .retain(|workspace| workspace.id != record.id);
        worktree::remove_all(&entries);
        let _ = fs::remove_dir_all(&workspace);
        return Err(error);
    }

    if args.json {
        print_json(
            &workspace,
            &record.id,
            intent.as_deref(),
            agents.as_deref(),
            &entries,
        )?;
    } else {
        print_success(
            &workspace,
            &record.id,
            intent.as_deref(),
            agents.as_deref(),
            &entries,
        );
        if !args.no_copy && util::is_interactive() {
            if clipboard::copy(&workspace.display().to_string()) {
                println!("clipboard  workspace path copied");
            } else {
                println!("clipboard  unavailable");
            }
        }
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

fn resolve_name(
    args: &CreateArgs,
    selected: &[Project],
    branch_lists: &HashMap<String, Vec<String>>,
    theme: &ColorfulTheme,
) -> Result<(String, Option<String>)> {
    if let Some(name) = &args.name {
        let name = name.trim().to_string();
        branch::validate(&name)?;
        return Ok((name, None));
    }
    let projects: Vec<String> = selected
        .iter()
        .map(|project| project.name.clone())
        .collect();
    let mut avoid: Vec<String> = branch_lists.values().flatten().cloned().collect();
    avoid.extend(selected.iter().filter_map(|project| project.branch.clone()));
    avoid.extend(
        [
            "main",
            "master",
            "develop",
            "development",
            "dev",
            "release",
            "staging",
            "production",
            "prod",
        ]
        .iter()
        .map(|name| name.to_string()),
    );
    avoid.sort();
    avoid.dedup();
    let context = name::Context {
        projects: &projects,
        avoid: &avoid,
    };
    if let Some(description) = &args.describe {
        let name = name::from_description(description, args.pick, &context, theme)?;
        return Ok((name, name::intent(description)));
    }
    if !util::is_interactive() {
        bail!("missing workspace name; pass it as the first argument or use --describe");
    }
    name::interactive(&context, theme)
}

fn workspace_group(parent: &Path) -> Result<String> {
    parent
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .filter(|name| !name.is_empty())
        .with_context(|| {
            format!(
                "cannot determine a workspace group for {}",
                parent.display()
            )
        })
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

fn print_plan(
    workspace: &Path,
    id: &str,
    intent: Option<&str>,
    agents: Option<&Path>,
    entries: &[Spec],
) {
    println!("workspace  {}", util::display_path(workspace));
    println!("id         {id}");
    if let Some(intent) = intent {
        println!("intent     {intent}");
    }
    match agents {
        Some(agents) => println!("agents     copy {}", util::display_path(agents)),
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
            util::display_path(&entry.dest)
        );
    }
}

fn print_success(
    workspace: &Path,
    id: &str,
    intent: Option<&str>,
    agents: Option<&Path>,
    entries: &[Spec],
) {
    println!("created {}", util::display_path(workspace));
    println!("  id {id}");
    if let Some(intent) = intent {
        println!("  intent {intent}");
    }
    match agents {
        Some(agents) => println!("  AGENTS.md copied from {}", util::display_path(agents)),
        None => println!("  AGENTS.md not copied"),
    }
    for entry in entries {
        println!(
            "  {}  branch {} from {}  -> {}",
            entry.name,
            entry.branch,
            entry.base,
            util::display_path(&entry.dest)
        );
    }
}

fn print_json(
    workspace: &Path,
    id: &str,
    intent: Option<&str>,
    agents: Option<&Path>,
    entries: &[Spec],
) -> Result<()> {
    let output = JsonOutput {
        workspace: workspace.display().to_string(),
        id: id.to_string(),
        intent: intent.map(str::to_string),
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

fn execute(workspace: &Path, agents: Option<&Path>, entries: &[Spec]) -> Result<()> {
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

    if let Err(error) = worktree::create_all(entries) {
        let _ = fs::remove_dir_all(workspace);
        return Err(error);
    }
    Ok(())
}
