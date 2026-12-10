use crate::registry::{self, ProjectRecord, Registry, WorkspaceRecord};
use crate::report;
use crate::show;
use anyhow::{Result, anyhow, bail};
use clap::Args;
use dialoguer::theme::ColorfulTheme;
use std::collections::HashSet;

mod git;
mod output;
mod plan;
mod recover;
mod state;

use self::git as sync_git;
use self::output::{Output, ProjectReport, Summary};
use self::plan::Plan;
use self::state::{Entry, EntryState, Mode, State};

#[derive(Debug, Args)]
pub struct SyncArgs {
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "ID|GROUP/NAME|PATH",
        help = "Workspace to sync; inferred from the current directory when omitted"
    )]
    pub workspace: Option<String>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Only sync this project; repeat for several projects"
    )]
    pub projects: Vec<String>,
    #[arg(
        long,
        help = "Merge the base into the workspace branch instead of rebasing"
    )]
    pub merge: bool,
    #[arg(long, help = "Stash tracked changes and reapply them after the sync")]
    pub autostash: bool,
    #[arg(
        long,
        help = "Use the recorded base branch literally instead of its upstream"
    )]
    pub local_base: bool,
    #[arg(long, help = "Do not fetch remotes before syncing")]
    pub no_fetch: bool,
    #[arg(long, help = "Show what would happen without changing any branch")]
    pub dry_run: bool,
    #[arg(
        long,
        help = "Stop after the first conflict instead of syncing other projects"
    )]
    pub stop_on_conflict: bool,
    #[arg(
        long = "continue",
        conflicts_with_all = [
            "abort",
            "dry_run",
            "merge",
            "projects",
            "stop_on_conflict",
            "autostash",
            "local_base",
            "no_fetch"
        ],
        help = "Continue syncs left in a conflicted state"
    )]
    pub resume: bool,
    #[arg(
        long,
        conflicts_with_all = [
            "resume",
            "dry_run",
            "merge",
            "projects",
            "stop_on_conflict",
            "autostash",
            "local_base",
            "no_fetch"
        ],
        help = "Abort syncs left in a conflicted state"
    )]
    pub abort: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

pub fn run(args: SyncArgs, registry: &mut Registry) -> Result<()> {
    let theme = ColorfulTheme::default();
    registry::reconcile(registry)?;
    let record = show::resolve(args.workspace.as_deref(), registry, &theme)?.clone();
    if args.resume {
        let (mode, reports, summary) = recover::resume(&record, args.json)?;
        return emit(
            &record, mode, "continue", false, reports, summary, args.json,
        );
    }
    if args.abort {
        let (mode, reports, summary) = recover::abort(&record, args.json)?;
        return emit(&record, mode, "abort", false, reports, summary, args.json);
    }
    if let Some(existing) = state::load(&record.path)? {
        if existing.is_empty() {
            state::remove(&record.path);
        } else {
            let busy = existing.projects.iter().any(|entry| {
                sync_git::operation_in_progress(&entry.worktree).is_some()
                    || sync_git::conflicted_files(&entry.worktree)
                        .map(|files| !files.is_empty())
                        .unwrap_or(true)
            });
            if busy {
                bail!(
                    "a previous sync is still in progress; run `grazing sync --continue` or `grazing sync --abort`"
                );
            }
            state::remove(&record.path);
        }
    }
    let selected = select_projects(&record, &args.projects)?;
    if selected.is_empty() {
        bail!("workspace {} has no projects", record.reference());
    }
    let mode = if args.merge {
        Mode::Merge
    } else {
        Mode::Rebase
    };
    let mut plans = plan::build(&record, &selected, args.local_base);
    if !args.no_fetch {
        plan::fetch(&mut plans);
    }
    plan::preflight(&mut plans, &record.branch, args.autostash);
    if args.dry_run {
        let total = plans.len();
        let reports = plans
            .iter()
            .map(|plan| dry_report(plan, mode))
            .collect::<Vec<_>>();
        let summary = output::summarize(&reports, total);
        return emit(&record, mode, "sync", true, reports, summary, args.json);
    }
    execute(&record, &args, mode, plans)
}

fn execute(record: &WorkspaceRecord, args: &SyncArgs, mode: Mode, plans: Vec<Plan>) -> Result<()> {
    let total = plans.len();
    let mut state = State::new(record, mode);
    let mut reports = Vec::new();
    for plan in plans {
        let may_run = plan.blocker.is_none() && plan.behind > 0;
        if may_run {
            state.upsert(entry_for(&plan, EntryState::Running, None));
            state::save(&record.path, &state)?;
        }
        let report = if let Some(message) = plan.blocker.clone() {
            ProjectReport::from_plan(&plan, "blocked").with_message(message)
        } else if plan.behind == 0 {
            ProjectReport::from_plan(&plan, "up-to-date")
        } else {
            run_plan(&plan, mode, args.autostash, args.json)
        };
        let conflict = report.state == "conflict";
        if conflict {
            let message = report
                .message
                .clone()
                .or_else(|| Some("resolve the conflicted files".to_string()));
            state.upsert(entry_for(&plan, EntryState::Conflict, message));
            state::save(&record.path, &state)?;
        } else if may_run {
            let operation = sync_git::operation_in_progress(&plan.worktree);
            if report.state == "error" && operation.is_some() {
                state.upsert(entry_for(&plan, EntryState::Error, report.message.clone()));
                state::save(&record.path, &state)?;
            } else {
                state.remove(&plan.name);
                if state.is_empty() {
                    state::remove(&record.path);
                } else {
                    state::save(&record.path, &state)?;
                }
            }
        }
        reports.push(report);
        if conflict && args.stop_on_conflict {
            break;
        }
    }
    if state.is_empty() {
        state::remove(&record.path);
    }
    let summary = output::summarize(&reports, total);
    emit(record, mode, "sync", false, reports, summary, args.json)
}

fn entry_for(plan: &Plan, state: EntryState, message: Option<String>) -> Entry {
    Entry {
        name: plan.name.clone(),
        base: plan.base.clone().unwrap_or_default(),
        recorded_base: plan.recorded_base.clone(),
        worktree: plan.worktree.clone(),
        state,
        message,
    }
}

fn run_plan(plan: &Plan, mode: Mode, autostash: bool, json: bool) -> ProjectReport {
    let result = match sync_git::run_action(
        &plan.worktree,
        mode,
        plan.base.as_deref().unwrap_or_default(),
        autostash,
        json,
    ) {
        Ok(result) => result,
        Err(error) => {
            return ProjectReport::from_plan(plan, "error")
                .with_message(format!("cannot run git: {error:#}"));
        }
    };
    if result.success() {
        if let Some(operation) = sync_git::operation_in_progress(&plan.worktree) {
            let report = ProjectReport::from_plan(plan, "conflict")
                .with_message(format!("{operation} stopped; continue it"));
            return attach(report, &result, json);
        }
        let files = sync_git::conflicted_files(&plan.worktree).unwrap_or_default();
        if files.is_empty() {
            let report = ProjectReport::from_plan(
                plan,
                if mode == Mode::Merge {
                    "merged"
                } else {
                    "rebased"
                },
            );
            return attach(report, &result, json);
        }
        let report = ProjectReport::from_plan(plan, "error")
            .with_files(files)
            .with_message(
                "autostash reapply left conflicts; resolve them and drop the stash".to_string(),
            );
        return attach(report, &result, json);
    }
    let files = sync_git::conflicted_files(&plan.worktree).unwrap_or_default();
    let operation = sync_git::operation_in_progress(&plan.worktree);
    if operation.as_deref() == Some(mode.label()) {
        let report = ProjectReport::from_plan(plan, "conflict").with_files(files);
        let report = if report.files.is_empty() {
            report.with_message(format!("{} stopped; resolve it and continue", mode.label()))
        } else {
            report
        };
        return attach(report, &result, json);
    }
    if !files.is_empty() {
        let report = ProjectReport::from_plan(plan, "error")
            .with_files(files)
            .with_message(
                "conflicts were left behind, but no rebase or merge is in progress; resolve them manually"
                    .to_string(),
            );
        return attach(report, &result, json);
    }
    let report = ProjectReport::from_plan(plan, "error").with_message(result.message());
    attach(report, &result, json)
}

fn attach(report: ProjectReport, result: &sync_git::CommandResult, json: bool) -> ProjectReport {
    if json {
        report.with_output(result.stdout.clone(), result.stderr.clone())
    } else {
        report
    }
}

fn dry_report(plan: &Plan, mode: Mode) -> ProjectReport {
    if plan.blocker.is_some() {
        return ProjectReport::from_plan(plan, "blocked");
    }
    if plan.behind == 0 {
        return ProjectReport::from_plan(plan, "up-to-date");
    }
    ProjectReport::from_plan(
        plan,
        if mode == Mode::Merge {
            "would-merge"
        } else {
            "would-rebase"
        },
    )
}

fn emit(
    record: &WorkspaceRecord,
    mode: Mode,
    action: &str,
    dry_run: bool,
    reports: Vec<ProjectReport>,
    summary: Summary,
    json: bool,
) -> Result<()> {
    let failed = summary.errors + summary.blocked > 0 || (!dry_run && summary.conflicts > 0);
    let output = Output {
        workspace: record.reference(),
        id: record.id.clone(),
        branch: record.branch.clone(),
        action: action.to_string(),
        mode: mode.label().to_string(),
        dry_run,
        projects: reports,
        summary,
    };
    if json {
        output::print_json(&output)?;
    } else {
        output::print_human(&output);
    }
    if failed {
        return Err(report::SilentFailure.into());
    }
    Ok(())
}

fn select_projects<'a>(
    record: &'a WorkspaceRecord,
    requested: &[String],
) -> Result<Vec<&'a ProjectRecord>> {
    if requested.is_empty() {
        return Ok(record.projects.iter().collect());
    }
    let mut seen = HashSet::new();
    let mut selected = Vec::new();
    for name in requested {
        if !seen.insert(name.clone()) {
            bail!("project {name} selected more than once");
        }
        let project = record
            .projects
            .iter()
            .find(|project| &project.name == name)
            .ok_or_else(|| {
                anyhow!(
                    "project {name} is not in workspace {}; available projects: {}",
                    record.reference(),
                    record
                        .projects
                        .iter()
                        .map(|project| project.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?;
        selected.push(project);
    }
    Ok(selected)
}
