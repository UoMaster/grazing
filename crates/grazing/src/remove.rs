use crate::details;
use crate::registry::{self, Registry, WorkspaceRecord};
use crate::removal::{self, Kind, Outcome, Plan};
use crate::show;
use crate::util;
use anyhow::{Result, bail};
use dialoguer::{Confirm, FuzzySelect, theme::ColorfulTheme};

mod output;
use self::output::{emit, print_plan, prompt};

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
    #[arg(
        long,
        help = "Delete branches even when they have unpushed or unmerged commits"
    )]
    pub force_branch: bool,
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

fn options<'a>(_options: &'a DeleteOptions, selection: Option<&'a str>) -> removal::Options<'a> {
    removal::Options { selection }
}

fn finish(
    plan: Plan,
    delete: &DeleteOptions,
    json: bool,
    kind: Kind,
    theme: &ColorfulTheme,
    registry: &mut Registry,
) -> Result<()> {
    let blockers = plan.blockers(delete.keep_branches, delete.force, delete.force_branch);
    if !json {
        print_plan(&plan, delete, &blockers, kind);
    }
    if !delete.dry_run && !blockers.is_empty() {
        bail!("{}", blockers.join("; "));
    }
    if delete.dry_run {
        return emit(
            &plan,
            &Outcome::default(),
            delete,
            &blockers,
            json,
            kind,
            false,
        );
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

    let (outcome, workspace_deleted) =
        removal::execute(&plan, kind, registry, delete.keep_branches)?;
    emit(
        &plan,
        &outcome,
        delete,
        &blockers,
        json,
        kind,
        workspace_deleted,
    )?;
    if !outcome.errors.is_empty() {
        bail!(
            "{} problem(s) occurred during deletion",
            outcome.errors.len()
        );
    }
    Ok(())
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
