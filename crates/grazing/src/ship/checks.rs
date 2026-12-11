use crate::registry::{self, Registry};
use crate::report;
use crate::ship::Selection;
use anyhow::{Result, bail};
use clap::Args;
use std::time::{Duration, Instant};

#[derive(Debug, Args)]
pub struct ChecksArgs {
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "ID|GROUP/NAME|PATH",
        help = "Workspace to inspect; inferred from the current directory when omitted"
    )]
    pub workspace: Option<String>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Only check this project; repeat for several projects"
    )]
    pub projects: Vec<String>,
    #[arg(long, help = "Wait until every pull request is ready or a check fails")]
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
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

pub use grazing_schema::{ProjectCheck, ShipReport as Report};

pub fn run(args: ChecksArgs, registry: &mut Registry) -> Result<()> {
    if args.timeout == 0 {
        bail!("--timeout must be at least 1 second");
    }
    if args.interval == 0 {
        bail!("--interval must be at least 1 second");
    }
    registry::reconcile(registry)?;
    let selection = Selection::resolve(args.workspace.as_deref(), &args.projects, registry)?;
    crate::ship::ensure_gh(&selection)?;
    let report = execute(&selection, &args)?;
    emit(&report, args.json)?;
    if report.failed() {
        return Err(report::SilentFailure.into());
    }
    Ok(())
}

pub fn execute(selection: &Selection, args: &ChecksArgs) -> Result<Report> {
    if args.wait {
        return wait_for(selection, args.timeout, args.interval, !args.json);
    }
    let projects = snapshot(selection)?;
    Ok(report(selection, false, false, projects))
}

pub fn wait_for(
    selection: &Selection,
    timeout: u64,
    interval: u64,
    progress: bool,
) -> Result<Report> {
    let started = Instant::now();
    loop {
        let projects = snapshot(selection)?;
        let summary = summarize(&projects);
        let finished =
            summary.ready == summary.projects || summary.failing > 0 || summary.errors > 0;
        if finished {
            return Ok(report(selection, true, false, projects));
        }
        if started.elapsed() >= Duration::from_secs(timeout) {
            return Ok(report(selection, true, true, projects));
        }
        if progress {
            eprintln!(
                "waiting for checks: {} ready, {} pending, {} failing",
                summary.ready, summary.pending, summary.failing
            );
        }
        std::thread::sleep(Duration::from_secs(interval));
    }
}

pub fn snapshot(selection: &Selection) -> Result<Vec<ProjectCheck>> {
    grazing_domain::ship::checks::snapshot(&selection.projects)
}

pub fn emit(report: &Report, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(report)?);
        return Ok(());
    }
    print_human(report);
    Ok(())
}

fn report(
    selection: &Selection,
    waited: bool,
    timed_out: bool,
    projects: Vec<ProjectCheck>,
) -> Report {
    let summary = summarize(&projects);
    Report {
        workspace: selection.reference(),
        id: selection.record.id.clone(),
        branch: selection.record.branch.clone(),
        waited,
        timed_out,
        projects,
        summary,
    }
}

pub use grazing_domain::ship::checks::summarize;

fn print_human(report: &Report) {
    println!("workspace  {}", report.workspace);
    println!("branch     {}", report.branch);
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
        .map(|project| project.check_state.chars().count())
        .chain(std::iter::once("CHECKS".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<5}  {:<state_width$}  MERGE      READY",
        "PROJECT", "PR", "CHECKS"
    );
    for project in &report.projects {
        println!(
            "{:<name_width$}  {:<5}  {:<state_width$}  {:<9}  {}{}",
            project.project,
            project
                .number
                .map(|number| format!("#{number}"))
                .unwrap_or_else(|| "-".to_string()),
            project.check_state,
            if project.merge_state.is_empty() {
                project.mergeable.as_str()
            } else {
                project.merge_state.as_str()
            },
            if project.ready { "yes" } else { "no" },
            project
                .error
                .as_deref()
                .map(|error| format!("  {error}"))
                .unwrap_or_default()
        );
    }
    let summary = &report.summary;
    println!();
    println!(
        "{} project{}  ·  {} passing  ·  {} pending  ·  {} failing  ·  {} error{}",
        summary.projects,
        if summary.projects == 1 { "" } else { "s" },
        summary.passing,
        summary.pending,
        summary.failing,
        summary.errors,
        if summary.errors == 1 { "" } else { "s" }
    );
    if report.timed_out {
        println!("timed out waiting for checks");
    }
}
