use crate::forge;
use crate::registry::{self, Registry};
use crate::removal::{self, Kind, Options, Plan};
use crate::report;
use crate::ship::checks;
use crate::ship::git as ship_git;
use crate::ship::{Selection, confirm, push_remote};
use anyhow::{Result, bail};
use clap::{Args, ValueEnum};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum MergeMethod {
    Squash,
    Merge,
    Rebase,
}

impl MergeMethod {
    fn label(self) -> &'static str {
        match self {
            MergeMethod::Squash => "squash",
            MergeMethod::Merge => "merge",
            MergeMethod::Rebase => "rebase",
        }
    }
}

#[derive(Debug, Args)]
pub struct LandArgs {
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "ID|GROUP/NAME|PATH",
        help = "Workspace to land; inferred from the current directory when omitted"
    )]
    pub workspace: Option<String>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Only land this project; repeat for several projects"
    )]
    pub projects: Vec<String>,
    #[arg(
        long,
        value_enum,
        default_value = "squash",
        help = "Merge method passed to gh pr merge"
    )]
    pub method: MergeMethod,
    #[arg(long, help = "Wait for checks before merging")]
    pub wait: bool,
    #[arg(
        long,
        value_name = "SECONDS",
        default_value_t = 900,
        help = "Timeout for --wait"
    )]
    pub timeout: u64,
    #[arg(
        long,
        value_name = "SECONDS",
        default_value_t = 5,
        help = "Polling interval for --wait"
    )]
    pub interval: u64,
    #[arg(long, help = "Remove the workspace after every pull request merges")]
    pub cleanup: bool,
    #[arg(
        long,
        requires = "cleanup",
        help = "Keep local branches during --cleanup"
    )]
    pub keep_branches: bool,
    #[arg(long, help = "Merge even when checks or reviews are not ready")]
    pub force: bool,
    #[arg(long, help = "Show what would be merged without changing anything")]
    pub dry_run: bool,
    #[arg(short = 'y', long, help = "Skip the confirmation prompt")]
    pub yes: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Serialize)]
pub struct Report {
    pub workspace: String,
    pub id: String,
    pub branch: String,
    pub method: String,
    pub dry_run: bool,
    pub cleanup: bool,
    pub cancelled: bool,
    pub workspace_deleted: bool,
    pub cleanup_error: Option<String>,
    pub projects: Vec<ProjectReport>,
    pub summary: Summary,
}

#[derive(Serialize)]
pub struct ProjectReport {
    pub project: String,
    pub number: Option<u64>,
    pub url: Option<String>,
    pub state: String,
    pub error: Option<String>,
}

#[derive(Default, Serialize)]
pub struct Summary {
    pub projects: usize,
    pub merged: usize,
    pub already_merged: usize,
    pub nothing_to_land: usize,
    pub would_merge: usize,
    pub blocked: usize,
    pub errors: usize,
}

impl Report {
    pub fn failed(&self) -> bool {
        !self.cancelled
            && (self.summary.errors > 0 || self.summary.blocked > 0 || self.cleanup_error.is_some())
    }
}

pub fn run(args: LandArgs, registry: &mut Registry) -> Result<()> {
    if args.timeout == 0 {
        bail!("--timeout must be at least 1 second");
    }
    if args.interval == 0 {
        bail!("--interval must be at least 1 second");
    }
    registry::reconcile(registry)?;
    let selection = Selection::resolve(args.workspace.as_deref(), &args.projects, registry)?;
    let report = execute(&selection, &args, registry)?;
    emit(&report, args.json)?;
    if report.failed() {
        return Err(report::SilentFailure.into());
    }
    Ok(())
}

pub fn execute(selection: &Selection, args: &LandArgs, registry: &mut Registry) -> Result<Report> {
    if args.cleanup && selection.projects.len() != selection.record.projects.len() {
        bail!("--cleanup requires the whole workspace; omit --project or use `grazing ws rm`");
    }
    crate::ship::ensure_gh(selection)?;
    let checks = if args.wait {
        checks::wait_for(selection, args.timeout, args.interval, false)?
    } else {
        let projects = checks::snapshot(selection)?;
        checks::Report {
            workspace: selection.reference(),
            id: selection.record.id.clone(),
            branch: selection.record.branch.clone(),
            waited: false,
            timed_out: false,
            summary: checks::summarize(&projects),
            projects,
        }
    };
    let mut reports = Vec::new();
    let mut blocked = false;
    for (project, check) in selection.projects.iter().zip(checks.projects.iter()) {
        let mut report = ProjectReport {
            project: project.name.clone(),
            number: check.number,
            url: check.url.clone(),
            state: "ready".to_string(),
            error: None,
        };
        if let Some(error) = &check.error {
            report.state = "blocked".to_string();
            report.error = Some(error.clone());
            blocked = true;
        } else if check.state.eq_ignore_ascii_case("MERGED") {
            report.state = "already-merged".to_string();
        } else if check.state.eq_ignore_ascii_case("NOTHING-TO-LAND") {
            report.state = "nothing-to-land".to_string();
        } else if check.state.eq_ignore_ascii_case("CLOSED") {
            report.state = "blocked".to_string();
            report.error = Some("pull request is closed".to_string());
            blocked = true;
        } else if !check.ready && !args.force {
            report.state = "blocked".to_string();
            report.error = Some(blocked_reason(check));
            blocked = true;
        }
        reports.push(report);
    }
    if blocked {
        return Ok(finish(selection, args, reports, false, None));
    }
    if args.dry_run {
        for report in &mut reports {
            if report.state == "ready" {
                report.state = "would-merge".to_string();
            }
        }
        return Ok(finish(selection, args, reports, false, None));
    }
    if !confirm(
        &format!(
            "Merge {} pull request{}?",
            reports.len(),
            if reports.len() == 1 { "" } else { "s" }
        ),
        args.yes,
    )? {
        println!("cancelled");
        let mut report = finish(selection, args, reports, false, None);
        report.cancelled = true;
        return Ok(report);
    }
    let mut failed = false;
    for (project, report) in selection.projects.iter().zip(reports.iter_mut()) {
        if matches!(report.state.as_str(), "already-merged" | "nothing-to-land") {
            continue;
        }
        if failed {
            report.state = "skipped".to_string();
            continue;
        }
        let Some(number) = report.number else {
            report.state = "error".to_string();
            report.error = Some("no pull request number".to_string());
            failed = true;
            continue;
        };
        if let Err(error) = forge::merge(&project.worktree, number, args.method.label()) {
            report.state = "error".to_string();
            report.error = Some(format!("{error:#}"));
            failed = true;
        } else {
            report.state = "merged".to_string();
        }
    }
    let cleanup = args.cleanup
        && !failed
        && reports.iter().all(|report| {
            matches!(
                report.state.as_str(),
                "merged" | "already-merged" | "nothing-to-land"
            )
        });
    let cleanup_error = if cleanup {
        cleanup_workspace(selection, args, registry)?
    } else {
        None
    };
    let deleted = cleanup && cleanup_error.is_none();
    Ok(finish(selection, args, reports, deleted, cleanup_error))
}

fn finish(
    selection: &Selection,
    args: &LandArgs,
    projects: Vec<ProjectReport>,
    workspace_deleted: bool,
    cleanup_error: Option<String>,
) -> Report {
    let summary = summarize(&projects);
    Report {
        workspace: selection.reference(),
        id: selection.record.id.clone(),
        branch: selection.record.branch.clone(),
        method: args.method.label().to_string(),
        dry_run: args.dry_run,
        cleanup: args.cleanup,
        cancelled: false,
        workspace_deleted,
        cleanup_error,
        projects,
        summary,
    }
}

fn cleanup_workspace(
    selection: &Selection,
    args: &LandArgs,
    registry: &mut Registry,
) -> Result<Option<String>> {
    if !args.keep_branches {
        for project in &selection.projects {
            let branch = project
                .pull_request
                .as_ref()
                .and_then(|pull| pull.branch.clone())
                .unwrap_or_else(|| selection.record.branch.clone());
            let remote = match push_remote(project) {
                Ok(remote) => remote,
                Err(error) => return Ok(Some(format!("{error:#}"))),
            };
            let _ = ship_git::run_capture(
                &project.path,
                &["push", remote.as_str(), "--delete", branch.as_str()],
            );
        }
    }
    let plan = match Plan::build(
        &selection.record,
        &Options {
            keep_branches: args.keep_branches,
            force: false,
            selection: None,
        },
    ) {
        Ok(plan) => plan,
        Err(error) => return Ok(Some(format!("{error:#}"))),
    };
    if !plan.blockers.is_empty() {
        return Ok(Some(plan.blockers.join("; ")));
    }
    match removal::execute(&plan, Kind::Workspace, registry) {
        Ok(_) => Ok(None),
        Err(error) => Ok(Some(format!("{error:#}"))),
    }
}

fn blocked_reason(check: &checks::ProjectCheck) -> String {
    if check.is_draft {
        return "pull request is a draft".to_string();
    }
    if check.mergeable.eq_ignore_ascii_case("CONFLICTING")
        || check.merge_state.eq_ignore_ascii_case("DIRTY")
    {
        return "pull request has conflicts".to_string();
    }
    if check.merge_state.eq_ignore_ascii_case("BLOCKED") {
        return "branch protection is blocking the merge; pass --force to merge anyway".to_string();
    }
    if check.review_decision.as_deref() == Some("CHANGES_REQUESTED") {
        return "changes were requested".to_string();
    }
    match check.check_state.as_str() {
        "pending" => "checks are still running; pass --wait or --force".to_string(),
        "failing" => "checks failed; pass --force to merge anyway".to_string(),
        _ => "pull request is not ready; pass --force to merge anyway".to_string(),
    }
}

fn summarize(projects: &[ProjectReport]) -> Summary {
    let mut summary = Summary {
        projects: projects.len(),
        ..Summary::default()
    };
    for project in projects {
        match project.state.as_str() {
            "merged" => summary.merged += 1,
            "already-merged" => summary.already_merged += 1,
            "nothing-to-land" => summary.nothing_to_land += 1,
            "would-merge" => summary.would_merge += 1,
            "blocked" => summary.blocked += 1,
            "error" | "skipped" => summary.errors += 1,
            _ => {}
        }
    }
    summary
}

pub fn emit(report: &Report, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(report)?);
        return Ok(());
    }
    print_human(report);
    Ok(())
}

fn print_human(report: &Report) {
    println!("workspace  {}", report.workspace);
    println!("branch     {}", report.branch);
    println!("method     {}", report.method);
    println!();
    let name_width = report
        .projects
        .iter()
        .map(|project| project.project.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let state_width = report
        .projects
        .iter()
        .map(|project| project.state.chars().count())
        .chain(std::iter::once("STATE".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<state_width$}  PR    URL",
        "PROJECT", "STATE"
    );
    for project in &report.projects {
        println!(
            "{:<name_width$}  {:<state_width$}  {:<5}  {}{}",
            project.project,
            project.state,
            project
                .number
                .map(|number| format!("#{number}"))
                .unwrap_or_else(|| "-".to_string()),
            project.url.as_deref().unwrap_or("-"),
            project
                .error
                .as_deref()
                .map(|error| format!("  {error}"))
                .unwrap_or_default()
        );
    }
    if let Some(error) = &report.cleanup_error {
        println!();
        println!("cleanup: {error}");
    }
    let summary = &report.summary;
    println!();
    println!(
        "{} project{}  ·  {} merged  ·  {} already merged  ·  {} nothing to land  ·  {} would merge  ·  {} blocked  ·  {} error{}",
        summary.projects,
        if summary.projects == 1 { "" } else { "s" },
        summary.merged,
        summary.already_merged,
        summary.nothing_to_land,
        summary.would_merge,
        summary.blocked,
        summary.errors,
        if summary.errors == 1 { "" } else { "s" }
    );
    if report.workspace_deleted {
        println!("workspace removed");
    }
}
