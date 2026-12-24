use crate::agents;
use crate::base;
use crate::core_data as data;
use crate::deepseek;
use crate::git;
use crate::model;
use crate::preview;
use crate::project;
use crate::registry;
use crate::removal;
use crate::show;
use crate::util;
use anyhow::{Context, Result, anyhow};
use clap::{Args, Subcommand};
use dialoguer::theme::ColorfulTheme;
use grazing_schema::{DiffMode, Language};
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
        #[arg(long)]
        old_path: Option<String>,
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
    AgentPreview {
        #[arg(long)]
        tool: String,
        #[arg(long)]
        path: PathBuf,
        #[arg(long)]
        name: String,
    },
    UpdateCheck,
    Settings,
    SettingsSet {
        #[arg(long)]
        language: Option<String>,
    },
    RemovalPlan {
        workspace: String,
        #[arg(long)]
        project: Option<String>,
    },
    BuildPreview {
        #[arg(long)]
        mode: String,
        #[arg(long)]
        directory: PathBuf,
        #[arg(long)]
        workspace: Option<String>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        intent: Option<String>,
        #[arg(long)]
        project: Vec<String>,
        #[arg(long)]
        base: Vec<String>,
    },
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
            old_path,
        } => patch(&workspace, &mode, &project, &path, old_path.as_deref()),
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
        ApiCommand::AgentPreview { tool, path, name } => agent_preview(&tool, &path, &name),
        ApiCommand::UpdateCheck => update_check(),
        ApiCommand::Settings => settings(),
        ApiCommand::SettingsSet { language } => settings_set(language.as_deref()),
        ApiCommand::RemovalPlan { workspace, project } => {
            removal_plan(&workspace, project.as_deref())
        }
        ApiCommand::BuildPreview {
            mode,
            directory,
            workspace,
            name,
            intent,
            project,
            base,
        } => build_preview(
            &mode,
            &directory,
            workspace.as_deref(),
            name.as_deref(),
            intent.as_deref(),
            &project,
            &base,
        ),
    }
}

fn snapshot() -> Result<()> {
    let _lock = registry::lock()?;
    let (mut registry, mut warnings) = grazing_domain::registry::ensure_with_warnings()?;
    let (_, reconcile_warnings) = grazing_domain::registry::reconcile_with_warnings(&mut registry)?;
    warnings.extend(reconcile_warnings);
    let (workspaces, detail_warnings) = data::build_details(&registry);
    warnings.extend(detail_warnings);
    print(&json!({ "workspaces": workspaces, "warnings": warnings }))
}

fn diff(workspace: &str, mode: &str) -> Result<()> {
    let record = resolve(workspace)?;
    let snapshot = data::collect_diff(&record, parse_mode(mode)?)?;
    print(&json!({
        "files": snapshot.files,
        "errors": snapshot.errors,
        "untracked": snapshot.untracked,
        "untracked_truncated": snapshot.untracked_truncated,
        "staged": snapshot.staged,
        "bases": snapshot.bases
    }))
}

fn print_patch(text: String, escaped: bool, truncated: bool) -> Result<()> {
    let mut limited = git::limit_text(text, escaped, git::PATCH_LIMIT_BYTES);
    if truncated {
        limited.truncated = true;
    }
    print(&json!({
        "text": limited.text,
        "truncated": limited.truncated,
        "escaped": limited.escaped,
        "bytes": limited.bytes,
        "limit": limited.limit
    }))
}

fn patch(
    workspace: &str,
    mode: &str,
    project: &str,
    path: &str,
    old_path: Option<&str>,
) -> Result<()> {
    let record = resolve(workspace)?;
    let entry = record
        .projects
        .iter()
        .find(|entry| entry.name == project)
        .with_context(|| format!("project {project} is not in the workspace"))?;
    let mode = parse_mode(mode)?;
    let plan = data::mode_args(mode, entry, &entry.worktree)?;
    let refs = plan.args.iter().map(String::as_str).collect::<Vec<_>>();
    let tracked = git::diff_numstat(&entry.worktree, &refs)?;
    let matched = tracked
        .iter()
        .find(|file| {
            file.path == path && old_path.is_none_or(|old| file.old_path.as_deref() == Some(old))
        })
        .or_else(|| {
            if old_path.is_some() {
                None
            } else {
                tracked
                    .iter()
                    .find(|file| file.old_path.as_deref() == Some(path))
            }
        });
    if let Some(file) = matched {
        let mut args = plan.args;
        args.push("--".to_string());
        if let Some(old) = file.old_path.as_deref() {
            args.push(old.to_string());
        }
        args.push(file.path.clone());
        let refs = args.iter().map(String::as_str).collect::<Vec<_>>();
        let detailed = git::diff_text_detailed(&entry.worktree, &refs, false)?;
        return print_patch(detailed.text, detailed.escaped, detailed.truncated);
    }
    if mode != DiffMode::Staged
        && old_path.is_none()
        && let Some(patch) = git::untracked_patch(&entry.worktree, path, git::PATCH_LIMIT_BYTES)?
    {
        return print_patch(patch.text, patch.escaped, patch.truncated);
    }
    print_patch(String::new(), false, false)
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

fn agent_preview(tool: &str, path: &Path, name: &str) -> Result<()> {
    let preview = agents::preview(tool, path, name)?;
    print(&serde_json::to_value(preview)?)
}

fn update_check() -> Result<()> {
    let status = grazing_domain::update::check(env!("CARGO_PKG_VERSION"))?;
    print(&serde_json::to_value(status)?)
}

fn settings() -> Result<()> {
    let payload = grazing_domain::settings::load();
    print(&serde_json::to_value(payload)?)
}

fn settings_set(language: Option<&str>) -> Result<()> {
    let language = match language {
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.eq_ignore_ascii_case("system") {
                None
            } else {
                Some(
                    Language::parse(trimmed)
                        .with_context(|| format!("unknown language {value:?}"))?,
                )
            }
        }
        None => None,
    };
    let payload = grazing_domain::settings::save_language(language)?;
    print(&serde_json::to_value(payload)?)
}

fn removal_plan(workspace: &str, project: Option<&str>) -> Result<()> {
    let record = resolve(workspace)?;
    let plan = removal::Plan::build(&record, &removal::Options { selection: project })?;
    print(&serde_json::to_value(&plan.plan)?)
}

#[allow(clippy::too_many_arguments)]
fn build_preview(
    mode: &str,
    directory: &Path,
    workspace: Option<&str>,
    name: Option<&str>,
    intent: Option<&str>,
    projects: &[String],
    bases: &[String],
) -> Result<()> {
    let mut base_map = std::collections::HashMap::new();
    for value in bases {
        let (project, branch) = value
            .split_once('=')
            .with_context(|| format!("invalid --base value {value:?}; expected PROJECT=BRANCH"))?;
        base_map.insert(project.trim().to_string(), branch.trim().to_string());
    }
    let mut entries = Vec::new();
    for project in projects {
        let base = base_map
            .get(project)
            .cloned()
            .with_context(|| format!("missing --base for {project}"))?;
        entries.push((project.clone(), base));
    }
    let preview = preview::build(&preview::Request {
        mode,
        directory,
        workspace,
        name,
        intent,
        projects: &entries,
    })?;
    print(&serde_json::to_value(preview)?)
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
