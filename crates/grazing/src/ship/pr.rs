use crate::forge;
use crate::git;
use crate::registry::{self, PullRequestRecord, Registry};
use crate::report;
use crate::ship::{Selection, ensure_worktree, nothing_to_ship, pr_base};
use anyhow::{Context, Result};
use clap::Args;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct PrArgs {
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "ID|GROUP/NAME|PATH",
        help = "Workspace to open pull requests for; inferred from the current directory when omitted"
    )]
    pub workspace: Option<String>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Only open a pull request for this project; repeat for several projects"
    )]
    pub projects: Vec<String>,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Pull request title for every project"
    )]
    pub title: Option<String>,
    #[arg(
        long,
        value_name = "TEXT",
        conflicts_with = "body_file",
        help = "Pull request body shared by every project"
    )]
    pub body: Option<String>,
    #[arg(
        long = "body-file",
        value_name = "FILE",
        conflicts_with = "body",
        help = "Read the pull request body from a file"
    )]
    pub body_file: Option<PathBuf>,
    #[arg(long, help = "Open the pull requests as drafts")]
    pub draft: bool,
    #[arg(long = "label", value_name = "NAME", help = "Label to add; repeatable")]
    pub labels: Vec<String>,
    #[arg(
        long = "reviewer",
        value_name = "LOGIN",
        help = "Reviewer to request; repeatable"
    )]
    pub reviewers: Vec<String>,
    #[arg(long, help = "Show what would be created without calling gh")]
    pub dry_run: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Serialize)]
pub struct Report {
    pub workspace: String,
    pub id: String,
    pub branch: String,
    pub title: String,
    pub body: String,
    pub dry_run: bool,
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
    pub warning: Option<String>,
}

#[derive(Default, Serialize)]
pub struct Summary {
    pub projects: usize,
    pub created: usize,
    pub existing: usize,
    pub would_create: usize,
    pub no_commits: usize,
    pub errors: usize,
}

impl Report {
    pub fn failed(&self) -> bool {
        self.summary.errors > 0
    }
}

pub fn run(args: PrArgs, registry: &mut Registry) -> Result<()> {
    registry::reconcile(registry)?;
    let selection = Selection::resolve(args.workspace.as_deref(), &args.projects, registry)?;
    let report = execute(&selection, &args, registry)?;
    emit(&report, args.json)?;
    if report.failed() {
        return Err(report::SilentFailure.into());
    }
    Ok(())
}

pub fn execute(selection: &Selection, args: &PrArgs, registry: &mut Registry) -> Result<Report> {
    let title = title_for(selection, args);
    let user_body = body_for(selection, args)?;
    if !args.dry_run {
        forge::ensure()?;
    }
    let mut reports = Vec::new();
    let mut links = Vec::new();
    for project in &selection.projects {
        let mut report = ProjectReport {
            project: project.name.clone(),
            number: None,
            url: None,
            state: "error".to_string(),
            error: None,
            warning: None,
        };
        if let Err(error) = ensure_worktree(project) {
            report.error = Some(format!("{error:#}"));
            reports.push(report);
            continue;
        }
        let existing = project
            .pull_request
            .clone()
            .or_else(|| recorded_pull_request(registry, &selection.record.id, &project.name));
        if let Some(pull) = &existing {
            report.number = Some(pull.number);
            report.url = Some(pull.url.clone());
            report.state = "existing".to_string();
            links.push((project.name.clone(), pull.url.clone(), pull.number));
            reports.push(report);
            continue;
        }
        if nothing_to_ship(project) {
            if args.dry_run {
                report.warning = Some(format!(
                    "no commits ahead of {} yet",
                    project.base.as_deref().unwrap_or("the base")
                ));
            } else {
                report.state = "no-commits".to_string();
                report.warning = Some(format!(
                    "no commits ahead of {}; skipped",
                    project.base.as_deref().unwrap_or("the base")
                ));
                reports.push(report);
                continue;
            }
        }
        let branch = match git::current_branch(&project.worktree) {
            Some(branch) => branch,
            None => {
                report.error = Some("worktree is not on a branch".to_string());
                reports.push(report);
                continue;
            }
        };
        if git::upstream(&project.worktree).is_none() {
            if args.dry_run {
                report.warning =
                    Some("branch is not pushed yet; grazing push will push it".to_string());
            } else {
                report.error = Some(format!(
                    "branch {branch} is not pushed; run `grazing push -p {}` first",
                    project.name
                ));
                reports.push(report);
                continue;
            }
        }
        if args.dry_run {
            report.state = "would-create".to_string();
            reports.push(report);
            continue;
        }
        let base = pr_base(project);
        match forge::create(
            &project.worktree,
            &title,
            &user_body,
            base.as_deref(),
            args.draft,
            &args.labels,
            &args.reviewers,
        ) {
            Ok((number, url)) => {
                report.number = Some(number);
                report.url = Some(url.clone());
                report.state = "created".to_string();
                links.push((project.name.clone(), url.clone(), number));
                if let Err(error) = remember(
                    registry,
                    &selection.record.id,
                    &project.name,
                    number,
                    &url,
                    &branch,
                ) {
                    report.warning = Some(format!("cannot save the pull request: {error:#}"));
                }
            }
            Err(error) => report.error = Some(format!("{error:#}")),
        }
        reports.push(report);
    }
    if !args.dry_run && !links.is_empty() {
        let body = linked_body(&user_body, &links);
        for (name, report) in selection.projects.iter().zip(reports.iter_mut()) {
            let Some(number) = report.number else {
                continue;
            };
            if let Err(error) = forge::edit_body(&name.worktree, number, &body) {
                report.warning = Some(format!("cannot update cross-links: {error:#}"));
            }
        }
    }
    let summary = summarize(&reports);
    Ok(Report {
        workspace: selection.reference(),
        id: selection.record.id.clone(),
        branch: selection.record.branch.clone(),
        title,
        body: linked_body(&user_body, &links),
        dry_run: args.dry_run,
        projects: reports,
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

fn title_for(selection: &Selection, args: &PrArgs) -> String {
    let title = args
        .title
        .clone()
        .or_else(|| selection.record.intent.clone())
        .unwrap_or_else(|| selection.record.branch.clone());
    title
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or(&selection.record.branch)
        .chars()
        .take(120)
        .collect()
}

fn body_for(selection: &Selection, args: &PrArgs) -> Result<String> {
    if let Some(body) = &args.body {
        return Ok(body.trim().to_string());
    }
    if let Some(path) = &args.body_file {
        return std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))
            .map(|body| body.trim().to_string());
    }
    let mut body = format!(
        "Workspace: {}\nBranch: {}\n",
        selection.reference(),
        selection.record.branch
    );
    if let Some(intent) = &selection.record.intent
        && !intent.trim().is_empty()
    {
        body.push_str(&format!("\n{}\n", intent.trim()));
    }
    body.push_str("\nProjects:\n");
    for project in &selection.projects {
        body.push_str(&format!("- {}\n", project.name));
    }
    Ok(body)
}

fn linked_body(user_body: &str, links: &[(String, String, u64)]) -> String {
    let mut body = user_body.trim().to_string();
    if links.is_empty() {
        return body;
    }
    body.push_str("\n\n## Workspace pull requests\n");
    for (name, url, number) in links {
        body.push_str(&format!("- {name}: #{number} {url}\n"));
    }
    body
}

fn remember(
    registry: &mut Registry,
    workspace_id: &str,
    project_name: &str,
    number: u64,
    url: &str,
    branch: &str,
) -> Result<()> {
    if let Some(record) = registry
        .workspaces
        .iter_mut()
        .find(|record| record.id == workspace_id)
        && let Some(project) = record
            .projects
            .iter_mut()
            .find(|project| project.name == project_name)
    {
        project.pull_request = Some(PullRequestRecord {
            number,
            url: url.to_string(),
            branch: Some(branch.to_string()),
            created_at: registry::now(),
        });
        record.updated_at = registry::now();
    }
    registry::save(registry)
}

fn recorded_pull_request(
    registry: &Registry,
    workspace_id: &str,
    project_name: &str,
) -> Option<PullRequestRecord> {
    registry
        .workspaces
        .iter()
        .find(|record| record.id == workspace_id)
        .and_then(|record| {
            record
                .projects
                .iter()
                .find(|project| project.name == project_name)
        })
        .and_then(|project| project.pull_request.clone())
}

fn summarize(projects: &[ProjectReport]) -> Summary {
    let mut summary = Summary {
        projects: projects.len(),
        ..Summary::default()
    };
    for project in projects {
        match project.state.as_str() {
            "created" => summary.created += 1,
            "existing" => summary.existing += 1,
            "would-create" => summary.would_create += 1,
            "no-commits" => summary.no_commits += 1,
            _ => summary.errors += 1,
        }
    }
    summary
}

fn print_human(report: &Report) {
    println!("workspace  {}", report.workspace);
    println!("branch     {}", report.branch);
    println!("title      {}", report.title);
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
        if let Some(warning) = &project.warning {
            println!("    warning: {warning}");
        }
    }
    let summary = &report.summary;
    println!();
    println!(
        "{} project{}  ·  {} created  ·  {} existing  ·  {} would create  ·  {} no commits  ·  {} error{}",
        summary.projects,
        if summary.projects == 1 { "" } else { "s" },
        summary.created,
        summary.existing,
        summary.would_create,
        summary.no_commits,
        summary.errors,
        if summary.errors == 1 { "" } else { "s" }
    );
}
