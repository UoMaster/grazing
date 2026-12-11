use crate::forge::{self, CheckState};
use crate::registry::{self, Registry};
use crate::report;
use crate::ship::{Selection, nothing_to_ship};
use anyhow::{Result, bail};
use clap::Args;
use serde::Serialize;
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

#[derive(Clone, Serialize)]
pub struct ProjectCheck {
    pub project: String,
    pub number: Option<u64>,
    pub url: Option<String>,
    pub state: String,
    pub is_draft: bool,
    pub mergeable: String,
    pub merge_state: String,
    pub review_decision: Option<String>,
    pub check_state: String,
    pub checks: Vec<forge::Check>,
    pub ready: bool,
    pub error: Option<String>,
}

#[derive(Clone, Default, Serialize)]
pub struct Summary {
    pub projects: usize,
    pub passing: usize,
    pub pending: usize,
    pub failing: usize,
    pub none: usize,
    pub ready: usize,
    pub errors: usize,
}

#[derive(Serialize)]
pub struct Report {
    pub workspace: String,
    pub id: String,
    pub branch: String,
    pub waited: bool,
    pub timed_out: bool,
    pub projects: Vec<ProjectCheck>,
    pub summary: Summary,
}

impl Report {
    pub fn failed(&self) -> bool {
        self.timed_out
            || self.summary.errors > 0
            || self.summary.failing > 0
            || self.summary.pending > 0
            || self.summary.ready < self.summary.projects
    }
}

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
    let projects = &selection.projects;
    let checks = crate::ship::parallel_map(projects, |project| {
        let Some(pull) = &project.pull_request else {
            if nothing_to_ship(project) {
                return ProjectCheck {
                    project: project.name.clone(),
                    number: None,
                    url: None,
                    state: "nothing-to-land".to_string(),
                    is_draft: false,
                    mergeable: "UNKNOWN".to_string(),
                    merge_state: String::new(),
                    review_decision: None,
                    check_state: "none".to_string(),
                    checks: Vec::new(),
                    ready: true,
                    error: None,
                };
            }
            return ProjectCheck {
                project: project.name.clone(),
                number: None,
                url: None,
                state: "missing".to_string(),
                is_draft: false,
                mergeable: "UNKNOWN".to_string(),
                merge_state: String::new(),
                review_decision: None,
                check_state: "none".to_string(),
                checks: Vec::new(),
                ready: false,
                error: Some("no pull request recorded; run `grazing pr`".to_string()),
            };
        };
        match forge::view(&project.worktree, pull.number) {
            Ok(value) => ProjectCheck {
                project: project.name.clone(),
                number: Some(value.number),
                url: Some(value.url),
                state: value.state,
                is_draft: value.is_draft,
                mergeable: value.mergeable,
                merge_state: value.merge_state,
                review_decision: value.review_decision,
                check_state: label(value.check_state).to_string(),
                checks: value.checks,
                ready: value.ready,
                error: None,
            },
            Err(error) => ProjectCheck {
                project: project.name.clone(),
                number: Some(pull.number),
                url: Some(pull.url.clone()),
                state: "error".to_string(),
                is_draft: false,
                mergeable: "UNKNOWN".to_string(),
                merge_state: String::new(),
                review_decision: None,
                check_state: "none".to_string(),
                checks: Vec::new(),
                ready: false,
                error: Some(format!("{error:#}")),
            },
        }
    });
    Ok(checks)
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

pub fn summarize(projects: &[ProjectCheck]) -> Summary {
    let mut summary = Summary {
        projects: projects.len(),
        ..Summary::default()
    };
    for project in projects {
        if project.error.is_some() {
            summary.errors += 1;
            continue;
        }
        match project.check_state.as_str() {
            "passing" => summary.passing += 1,
            "pending" => summary.pending += 1,
            "failing" => summary.failing += 1,
            _ => summary.none += 1,
        }
        if project.ready {
            summary.ready += 1;
        }
    }
    summary
}

fn label(state: CheckState) -> &'static str {
    match state {
        CheckState::Passing => "passing",
        CheckState::Pending => "pending",
        CheckState::Failing => "failing",
        CheckState::None => "none",
    }
}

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
