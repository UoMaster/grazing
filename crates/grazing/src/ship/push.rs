use crate::git;
use crate::registry::{self, ProjectRecord, Registry};
use crate::report;
use crate::ship::git as ship_git;
use crate::ship::{Selection, ensure_worktree, parallel_map, push_remote};
use anyhow::Result;
use clap::Args;
use serde::Serialize;

#[derive(Debug, Args)]
pub struct PushArgs {
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "ID|GROUP/NAME|PATH",
        help = "Workspace to push; inferred from the current directory when omitted"
    )]
    pub workspace: Option<String>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Only push this project; repeat for several projects"
    )]
    pub projects: Vec<String>,
    #[arg(
        long = "force-with-lease",
        help = "Use --force-with-lease; never implied by other options"
    )]
    pub force_with_lease: bool,
    #[arg(long, help = "Show what would be pushed without changing any remote")]
    pub dry_run: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Serialize)]
pub struct Report {
    pub workspace: String,
    pub id: String,
    pub branch: String,
    pub dry_run: bool,
    pub projects: Vec<ProjectReport>,
    pub summary: Summary,
}

#[derive(Serialize)]
pub struct ProjectReport {
    pub project: String,
    pub branch: String,
    pub remote: Option<String>,
    pub state: String,
    pub error: Option<String>,
}

#[derive(Default, Serialize)]
pub struct Summary {
    pub projects: usize,
    pub pushed: usize,
    pub would_push: usize,
    pub up_to_date: usize,
    pub errors: usize,
}

impl Report {
    pub fn failed(&self) -> bool {
        self.summary.errors > 0
    }
}

pub fn run(args: PushArgs, registry: &mut Registry) -> Result<()> {
    registry::reconcile(registry)?;
    let selection = Selection::resolve(args.workspace.as_deref(), &args.projects, registry)?;
    let report = execute(&selection, &args)?;
    emit(&report, args.json)?;
    if report.failed() {
        return Err(report::SilentFailure.into());
    }
    Ok(())
}

pub fn execute(selection: &Selection, args: &PushArgs) -> Result<Report> {
    let projects = parallel_map(&selection.projects, |project| push_project(project, args));
    let summary = summarize(&projects);
    Ok(Report {
        workspace: selection.reference(),
        id: selection.record.id.clone(),
        branch: selection.record.branch.clone(),
        dry_run: args.dry_run,
        projects,
        summary,
    })
}

pub fn emit(report: &Report, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(report)?);
        return Ok(());
    }
    print_human(report);
    Ok(())
}

fn push_project(project: &ProjectRecord, args: &PushArgs) -> ProjectReport {
    if let Err(error) = ensure_worktree(project) {
        return ProjectReport::error(project, None, None, error);
    }
    let branch = match git::current_branch(&project.worktree) {
        Some(branch) => branch,
        None => {
            return ProjectReport::error(
                project,
                None,
                None,
                anyhow::anyhow!("worktree is not on a branch"),
            );
        }
    };
    let upstream = git::upstream(&project.worktree);
    let remote = match &upstream {
        Some(upstream) => upstream
            .split_once('/')
            .map(|(remote, _)| remote.to_string()),
        None => match push_remote(project) {
            Ok(remote) => Some(remote),
            Err(error) => return ProjectReport::error(project, Some(branch), None, error),
        },
    };
    let mut command = vec!["push".to_string()];
    if args.force_with_lease {
        command.push("--force-with-lease".to_string());
    }
    if args.dry_run {
        command.push("--dry-run".to_string());
    }
    if upstream.is_none() {
        let Some(remote) = &remote else {
            return ProjectReport::error(
                project,
                Some(branch),
                None,
                anyhow::anyhow!("no remote configured"),
            );
        };
        command.push("--set-upstream".to_string());
        command.push(remote.clone());
        command.push(branch.clone());
    }
    let values = command.iter().map(String::as_str).collect::<Vec<_>>();
    let capture = match ship_git::run_capture(&project.worktree, &values) {
        Ok(capture) => capture,
        Err(error) => return ProjectReport::error(project, Some(branch), remote, error),
    };
    let output = format!("{}\n{}", capture.stdout, capture.stderr);
    let state = if args.dry_run {
        "would-push"
    } else if output.to_lowercase().contains("everything up-to-date") {
        "up-to-date"
    } else {
        "pushed"
    };
    ProjectReport {
        project: project.name.clone(),
        branch,
        remote,
        state: state.to_string(),
        error: None,
    }
}

fn summarize(projects: &[ProjectReport]) -> Summary {
    let mut summary = Summary {
        projects: projects.len(),
        ..Summary::default()
    };
    for project in projects {
        match project.state.as_str() {
            "pushed" => summary.pushed += 1,
            "would-push" => summary.would_push += 1,
            "up-to-date" => summary.up_to_date += 1,
            _ => summary.errors += 1,
        }
    }
    summary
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
    let branch_width = report
        .projects
        .iter()
        .map(|project| project.branch.chars().count())
        .chain(std::iter::once("BRANCH".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<branch_width$}  REMOTE  STATE",
        "PROJECT", "BRANCH"
    );
    for project in &report.projects {
        println!(
            "{:<name_width$}  {:<branch_width$}  {:<6}  {}{}",
            project.project,
            project.branch,
            project.remote.as_deref().unwrap_or("-"),
            project.state,
            project
                .error
                .as_deref()
                .map(|error| format!(": {error}"))
                .unwrap_or_default()
        );
    }
    let summary = &report.summary;
    println!();
    if report.dry_run {
        println!(
            "{} project{}  ·  {} would push  ·  {} up-to-date  ·  {} error{}",
            summary.projects,
            if summary.projects == 1 { "" } else { "s" },
            summary.would_push,
            summary.up_to_date,
            summary.errors,
            if summary.errors == 1 { "" } else { "s" }
        );
    } else {
        println!(
            "{} project{}  ·  {} pushed  ·  {} up-to-date  ·  {} error{}",
            summary.projects,
            if summary.projects == 1 { "" } else { "s" },
            summary.pushed,
            summary.up_to_date,
            summary.errors,
            if summary.errors == 1 { "" } else { "s" }
        );
    }
}

impl ProjectReport {
    fn error(
        project: &ProjectRecord,
        branch: Option<String>,
        remote: Option<String>,
        error: anyhow::Error,
    ) -> Self {
        ProjectReport {
            project: project.name.clone(),
            branch: branch.unwrap_or_else(|| "-".to_string()),
            remote,
            state: "error".to_string(),
            error: Some(format!("{error:#}")),
        }
    }
}
