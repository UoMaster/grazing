use crate::details;
use crate::registry::{self, Registry, WorkspaceRecord};
use crate::removal::{self, Item, Kind, Outcome, Plan};
use crate::report;
use crate::show;
use crate::util;
use anyhow::{Result, bail};
use dialoguer::{Confirm, FuzzySelect, theme::ColorfulTheme};
use serde::Serialize;
use std::collections::HashSet;

#[derive(Debug, clap::Args)]
pub struct RmArgs {
    #[arg(
        help = "Workspace ID, GROUP/NAME, name, or path; inferred from the current directory when omitted"
    )]
    pub target: Option<String>,
    #[command(flatten)]
    pub options: DeleteOptions,
}

#[derive(Debug, clap::Args)]
pub struct DeleteOptions {
    #[arg(long, help = "Keep the workspace branch in every project")]
    pub keep_branches: bool,
    #[arg(
        short = 'f',
        long,
        help = "Remove worktrees that have uncommitted changes"
    )]
    pub force: bool,
    #[arg(long, help = "Show what would be removed without changing anything")]
    pub dry_run: bool,
    #[arg(short = 'y', long, help = "Skip the confirmation prompt")]
    pub yes: bool,
}

#[derive(Debug, clap::Args)]
pub struct RemoveProjectArgs {
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "ID|GROUP/NAME|PATH",
        help = "Workspace to remove the project from; inferred from the current directory when omitted"
    )]
    pub workspace: Option<String>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Project to remove; inferred from the current worktree when omitted, prompted otherwise"
    )]
    pub project: Option<String>,
    #[command(flatten)]
    pub options: DeleteOptions,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Serialize)]
struct Output {
    workspace: String,
    id: String,
    workspace_branch: String,
    path: String,
    dry_run: bool,
    workspace_deleted: bool,
    projects: Vec<ProjectOutput>,
    blockers: Vec<String>,
    errors: Vec<String>,
}

#[derive(Serialize)]
struct ProjectOutput {
    name: String,
    worktree: String,
    branch: Option<String>,
    branch_deleted: Option<String>,
    changes: usize,
    present: bool,
    removed: bool,
}

pub fn workspace(args: RmArgs, registry: &mut Registry, json: bool) -> Result<()> {
    let theme = ColorfulTheme::default();
    let record = show::resolve(args.target.as_deref(), registry, &theme)?.clone();
    let plan = Plan::build(&record, &options(&args.options, None))?;
    finish(plan, &args.options, json, Kind::Workspace, &theme, registry)
}

pub fn project(args: RemoveProjectArgs, registry: &mut Registry) -> Result<()> {
    let theme = ColorfulTheme::default();
    registry::reconcile(registry)?;
    let inferred_workspace = args.workspace.is_none();
    let record = show::resolve(args.workspace.as_deref(), registry, &theme)?.clone();
    let name = match args.project {
        Some(name) => name,
        None => {
            let inferred = if inferred_workspace {
                project_from_cwd(&record)
            } else {
                None
            };
            match inferred {
                Some(name) => name,
                None => select_project(&record, &theme)?,
            }
        }
    };
    let plan = Plan::build(&record, &options(&args.options, Some(&name)))?;
    if plan.all_names.len() <= 1 {
        bail!(
            "cannot remove the last project from {}; use grazing ws rm {}",
            record.reference(),
            record.reference()
        );
    }
    finish(
        plan,
        &args.options,
        args.json,
        Kind::Project,
        &theme,
        registry,
    )
}

fn options<'a>(options: &'a DeleteOptions, selection: Option<&'a str>) -> removal::Options<'a> {
    removal::Options {
        keep_branches: options.keep_branches,
        force: options.force,
        selection,
    }
}

fn finish(
    plan: Plan,
    delete: &DeleteOptions,
    json: bool,
    kind: Kind,
    theme: &ColorfulTheme,
    registry: &mut Registry,
) -> Result<()> {
    if !json {
        print_plan(&plan, delete);
    }
    if !delete.dry_run && !plan.blockers.is_empty() {
        bail!("{}", plan.blockers.join("; "));
    }
    if delete.dry_run {
        return emit(&plan, &Outcome::default(), delete, json, kind, false);
    }
    if !delete.yes {
        if !util::is_interactive() {
            bail!("refusing to delete without --yes in a non-interactive session");
        }
        if !Confirm::with_theme(theme)
            .with_prompt(prompt(&plan, delete, kind))
            .default(false)
            .interact()?
        {
            if !json {
                println!("cancelled");
            }
            return Ok(());
        }
    }

    let (outcome, workspace_deleted) = removal::execute(&plan, kind, registry)?;
    emit(&plan, &outcome, delete, json, kind, workspace_deleted)?;
    if !outcome.errors.is_empty() {
        bail!(
            "{} problem(s) occurred during deletion",
            outcome.errors.len()
        );
    }
    Ok(())
}

fn emit(
    plan: &Plan,
    outcome: &Outcome,
    options: &DeleteOptions,
    json: bool,
    kind: Kind,
    workspace_deleted: bool,
) -> Result<()> {
    let deleted: HashSet<&str> = outcome
        .deleted_branches
        .iter()
        .map(String::as_str)
        .collect();
    let removed: HashSet<&str> = outcome
        .removed_worktrees
        .iter()
        .map(String::as_str)
        .collect();
    let projects = plan
        .items
        .iter()
        .map(|item| project_output(item, options, &deleted, &removed))
        .collect();

    if json {
        let output = Output {
            workspace: plan.record.reference(),
            id: plan.record.id.clone(),
            workspace_branch: plan.record.branch.clone(),
            path: plan.record.path.display().to_string(),
            dry_run: options.dry_run,
            workspace_deleted,
            projects,
            blockers: plan.blockers.clone(),
            errors: outcome.errors.clone(),
        };
        println!("{}", serde_json::to_string_pretty(&output)?);
        return Ok(());
    }

    if options.dry_run {
        return Ok(());
    }

    match kind {
        Kind::Workspace => {
            if plan.present {
                println!("deleted workspace {}", plan.record.reference());
            } else {
                println!(
                    "removed missing workspace {} from the registry",
                    plan.record.reference()
                );
            }
        }
        Kind::Project => {
            let names = plan
                .items
                .iter()
                .map(|item| item.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            println!("removed project {names} from {}", plan.record.reference());
        }
    }
    println!("  worktrees removed: {}", outcome.removed_worktrees.len());
    println!("  branches deleted: {}", outcome.deleted_branches.len());
    for error in &outcome.errors {
        report::warning(error);
    }
    Ok(())
}

fn project_output(
    item: &Item,
    options: &DeleteOptions,
    deleted: &HashSet<&str>,
    removed: &HashSet<&str>,
) -> ProjectOutput {
    let key = item
        .delete_branch
        .as_ref()
        .map(|branch| format!("{}/{}", item.name, branch));
    let branch_deleted = if options.dry_run {
        item.delete_branch.clone()
    } else {
        key.as_deref()
            .filter(|key| deleted.contains(key))
            .and_then(|_| item.delete_branch.clone())
    };
    let worktree_removed = if options.dry_run {
        true
    } else {
        !item.present || removed.contains(item.worktree.to_string_lossy().as_ref())
    };
    ProjectOutput {
        name: item.name.clone(),
        worktree: item.worktree.display().to_string(),
        branch: item.branch.clone(),
        branch_deleted,
        changes: item.changes,
        present: item.present,
        removed: worktree_removed,
    }
}

fn print_plan(plan: &Plan, options: &DeleteOptions) {
    println!("workspace  {}", plan.record.reference());
    println!("id         {}", plan.record.id);
    println!("branch     {}", plan.record.branch);
    println!("path       {}", util::display_path(&plan.record.path));
    if !plan.present {
        println!("state      missing from disk");
    }
    println!();

    let name_width = plan
        .items
        .iter()
        .map(|item| item.name.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let branch_width = plan
        .items
        .iter()
        .map(|item| item.branch_label().chars().count())
        .chain(std::iter::once("BRANCH".len()))
        .max()
        .unwrap_or(0);
    let delete_width = plan
        .items
        .iter()
        .map(|item| item.delete_label().chars().count())
        .chain(std::iter::once("DELETE".len()))
        .max()
        .unwrap_or(0);
    let status_width = plan
        .items
        .iter()
        .map(|item| item.status_label().chars().count())
        .chain(std::iter::once("STATUS".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<branch_width$}  {:<delete_width$}  {:<status_width$}  WORKTREE",
        "PROJECT", "BRANCH", "DELETE", "STATUS"
    );
    for item in &plan.items {
        println!(
            "{:<name_width$}  {:<branch_width$}  {:<delete_width$}  {:<status_width$}  {}",
            item.name,
            item.branch_label(),
            item.delete_label(),
            item.status_label(),
            util::display_path(&item.worktree)
        );
    }
    println!();

    let worktrees = plan.items.iter().filter(|item| item.present).count();
    let branches = plan
        .items
        .iter()
        .filter(|item| item.delete_branch.is_some())
        .count();
    println!(
        "{worktrees} worktree{} · {branches} branch{} to delete",
        if worktrees == 1 { "" } else { "s" },
        if branches == 1 { "" } else { "es" }
    );
    if options.dry_run {
        println!("dry run: nothing was changed");
        for blocker in &plan.blockers {
            report::warning(blocker);
        }
    }
}

fn prompt(plan: &Plan, options: &DeleteOptions, kind: Kind) -> String {
    let worktrees = plan.items.iter().filter(|item| item.present).count();
    let branches = if options.keep_branches {
        "keeping branches".to_string()
    } else {
        let count = plan
            .items
            .iter()
            .filter(|item| item.delete_branch.is_some())
            .count();
        format!("{count} branch{}", if count == 1 { "" } else { "es" })
    };
    match kind {
        Kind::Workspace => format!(
            "Delete workspace {} ({} worktree{}, {branches}) and all files in its directory?",
            plan.record.reference(),
            worktrees,
            if worktrees == 1 { "" } else { "s" }
        ),
        Kind::Project => {
            let name = plan
                .items
                .first()
                .map(|item| item.name.as_str())
                .unwrap_or("");
            format!(
                "Remove project {name} from {} ({branches})?",
                plan.record.reference()
            )
        }
    }
}

fn select_project(record: &WorkspaceRecord, theme: &ColorfulTheme) -> Result<String> {
    if !util::is_interactive() {
        bail!("missing --project; pass a project name");
    }
    let details = details::build(record)?;
    if details.projects.is_empty() {
        bail!("workspace {} has no projects", record.reference());
    }
    let labels = details
        .projects
        .iter()
        .map(|project| format!("{}  ({})", project.name, project.status_label()))
        .collect::<Vec<_>>();
    let index = FuzzySelect::with_theme(theme)
        .with_prompt("Project")
        .items(&labels)
        .default(0)
        .interact()?;
    Ok(details.projects[index].name.clone())
}

fn project_from_cwd(record: &WorkspaceRecord) -> Option<String> {
    let cwd = crate::util::canonical(&std::env::current_dir().ok()?).ok()?;
    let root = crate::util::canonical(&record.path)
        .unwrap_or_else(|_| crate::util::simplify_path(&record.path));
    let relative = cwd.strip_prefix(&root).ok()?;
    let name = relative
        .components()
        .next()?
        .as_os_str()
        .to_string_lossy()
        .to_string();
    if name.is_empty() { None } else { Some(name) }
}
