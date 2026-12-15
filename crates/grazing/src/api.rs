use crate::agents;
use crate::base;
use crate::core_data::{self as data, limit_patch};
use crate::deepseek;
use crate::git;
use crate::model;
use crate::project;
use crate::registry;
use crate::ship;
use crate::show;
use crate::util;
use anyhow::{Context, Result, anyhow};
use clap::{Args, Subcommand};
use dialoguer::theme::ColorfulTheme;
use grazing_schema::DiffMode;
use serde_json::json;
use std::path::{Path, PathBuf};

#[derive(Debug, Args)]
pub struct ApiArgs {
    #[command(subcommand)]
    pub command: ApiCommand,
}

#[derive(Debug, Subcommand)]
pub enum ApiCommand {
    Snapshot,
    Diff {
        workspace: String,
        #[arg(long, default_value = "working")]
        mode: String,
    },
    Patch {
        workspace: String,
        #[arg(long, default_value = "working")]
        mode: String,
        #[arg(long)]
        project: String,
        #[arg(long)]
        path: String,
    },
    Ship {
        workspace: String,
    },
    Scan {
        directory: PathBuf,
    },
    Branches {
        directory: PathBuf,
        #[arg(long)]
        project: Vec<String>,
    },
    Suggest {
        #[arg(long)]
        description: String,
        #[arg(long)]
        project: Vec<String>,
        #[arg(long)]
        avoid: Vec<String>,
    },
    AgentTools,
    AgentAttach {
        #[arg(long)]
        tool: String,
        #[arg(long)]
        path: PathBuf,
        #[arg(long)]
        name: String,
    },
    AgentOpen {
        #[arg(long)]
        tool: String,
        #[arg(long)]
        path: PathBuf,
    },
    UpdateCheck,
}

pub fn run(args: ApiArgs) -> Result<()> {
    match args.command {
        ApiCommand::Snapshot => snapshot(),
        ApiCommand::Diff { workspace, mode } => diff(&workspace, &mode),
        ApiCommand::Patch {
            workspace,
            mode,
            project,
            path,
        } => patch(&workspace, &mode, &project, &path),
        ApiCommand::Ship { workspace } => ship(&workspace),
        ApiCommand::Scan { directory } => scan(&directory),
        ApiCommand::Branches { directory, project } => branches(&directory, &project),
        ApiCommand::Suggest {
            description,
            project,
            avoid,
        } => suggest(&description, &project, &avoid),
        ApiCommand::AgentTools => agent_tools(),
        ApiCommand::AgentAttach { tool, path, name } => agent_attach(&tool, &path, &name),
        ApiCommand::AgentOpen { tool, path } => agent_open(&tool, &path),
        ApiCommand::UpdateCheck => update_check(),
    }
}

fn snapshot() -> Result<()> {
    let _lock = registry::lock()?;
    let mut registry = registry::ensure_quiet()?;
    registry::reconcile_quiet(&mut registry)?;
    let (workspaces, warnings) = data::build_details(&registry);
    print(&json!({ "workspaces": workspaces, "warnings": warnings }))
}

fn diff(workspace: &str, mode: &str) -> Result<()> {
    let record = resolve(workspace)?;
    let snapshot = data::collect_diff(&record, parse_mode(mode)?)?;
    print(&json!({ "files": snapshot.files, "errors": snapshot.errors }))
}

fn patch(workspace: &str, mode: &str, project: &str, path: &str) -> Result<()> {
    let record = resolve(workspace)?;
    let entry = record
        .projects
        .iter()
        .find(|entry| entry.name == project)
        .with_context(|| format!("project {project} is not in the workspace"))?;
    let mut args = data::mode_args(parse_mode(mode)?, entry.base.as_deref())?;
    args.push("--".to_string());
    args.push(path.to_string());
    let refs = args.iter().map(String::as_str).collect::<Vec<_>>();
    let text = git::diff_text(&entry.worktree, &refs, false)?;
    print(&json!({ "text": limit_patch(text) }))
}

fn ship(workspace: &str) -> Result<()> {
    let record = resolve(workspace)?;
    let selection = ship::Selection {
        record: record.clone(),
        projects: record.projects.clone(),
    };
    ship::ensure_gh(&selection)?;
    let projects = ship::checks::snapshot(&selection)?;
    let summary = ship::checks::summarize(&projects);
    print(&json!({ "projects": projects, "summary": summary }))
}

fn scan(directory: &Path) -> Result<()> {
    let directory = util::ensure_absolute_dir(&data::expand(directory))?;
    let projects = project::scan(&directory)?;
    print(&json!({ "directory": directory, "projects": projects }))
}

fn branches(directory: &Path, names: &[String]) -> Result<()> {
    let directory = util::ensure_absolute_dir(&data::expand(directory))?;
    let projects = project::scan(&directory)?
        .into_iter()
        .filter(|project| names.is_empty() || names.iter().any(|name| name == &project.name))
        .collect::<Vec<_>>();
    let branches = base::load_branches(&projects)?;
    print(&json!({ "branches": branches }))
}

fn suggest(description: &str, projects: &[String], avoid: &[String]) -> Result<()> {
    let provider =
        model::active_provider()?.context("no model configured; run `grazing model login`")?;
    let client = deepseek::Client::new(&provider);
    let names = client.suggest(description, projects, avoid)?;
    print(&json!({ "names": names }))
}

fn agent_tools() -> Result<()> {
    print(&json!({ "tools": agents::tools() }))
}

fn agent_attach(tool: &str, path: &Path, name: &str) -> Result<()> {
    let attachment = agents::attach(tool, path, name)?;
    print(&serde_json::to_value(attachment)?)
}

fn agent_open(tool: &str, path: &Path) -> Result<()> {
    let activation = agents::open(tool, path)?;
    print(&serde_json::to_value(activation)?)
}

fn update_check() -> Result<()> {
    let status = grazing_domain::update::check(env!("CARGO_PKG_VERSION"))?;
    print(&serde_json::to_value(status)?)
}

fn resolve(target: &str) -> Result<registry::WorkspaceRecord> {
    let _lock = registry::lock()?;
    let mut registry = registry::ensure()?;
    registry::reconcile(&mut registry)?;
    let theme = ColorfulTheme::default();
    Ok(show::resolve(Some(target), &registry, &theme)?.clone())
}

fn parse_mode(value: &str) -> Result<DiffMode> {
    match value {
        "working" => Ok(DiffMode::Working),
        "staged" => Ok(DiffMode::Staged),
        "base" => Ok(DiffMode::Base),
        other => Err(anyhow!("unknown diff mode {other}")),
    }
}

fn print(value: &serde_json::Value) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}
