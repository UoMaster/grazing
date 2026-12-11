use crate::deepseek;
use crate::git;
use crate::model;
use crate::registry::{self, ProjectRecord, Registry};
use crate::report;
use crate::ship::git as ship_git;
use crate::ship::{Selection, ensure_worktree, parallel_map};
use anyhow::{Context, Result, anyhow, bail};
use clap::Args;
use dialoguer::{Input, theme::ColorfulTheme};
use serde::Serialize;
use serde_json::Value;

const COMMIT_PROMPT: &str = r#"You write one Git commit message for a multi-project workspace.
Given the project name, the workspace intent, and the staged diff, return exactly one conventional commit subject.
Rules:
- one line, at most 72 characters
- start with feat, fix, refactor, docs, test, chore, perf, or build
- use lowercase unless a proper noun needs it
- describe the concrete change, not generic words like update or changes
- no trailing period, no quotes, no markdown, no explanation
Return JSON only in this shape: {"message":"feat(auth): add passkey login"}"#;

#[derive(Debug, Args)]
pub struct CommitArgs {
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "ID|GROUP/NAME|PATH",
        help = "Workspace to commit; inferred from the current directory when omitted"
    )]
    pub workspace: Option<String>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Only commit this project; repeat for several projects"
    )]
    pub projects: Vec<String>,
    #[arg(
        short = 'm',
        long = "message",
        value_name = "TEXT",
        help = "Commit message for every project"
    )]
    pub message: Option<String>,
    #[arg(
        short = 'a',
        long = "all",
        help = "Stage all changes, including untracked files, before committing"
    )]
    pub all: bool,
    #[arg(
        long,
        help = "Generate a commit message per project with the configured model"
    )]
    pub ai: bool,
    #[arg(long, help = "Show what would be committed without changing anything")]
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
    pub state: String,
    pub commit: Option<String>,
    pub message: Option<String>,
    pub files: Vec<String>,
    pub error: Option<String>,
}

#[derive(Default, Serialize)]
pub struct Summary {
    pub projects: usize,
    pub committed: usize,
    pub would_commit: usize,
    pub clean: usize,
    pub nothing_staged: usize,
    pub errors: usize,
}

impl Report {
    pub fn failed(&self) -> bool {
        self.summary.errors > 0 || self.summary.nothing_staged > 0
    }
}

pub fn run(args: CommitArgs, registry: &mut Registry) -> Result<()> {
    registry::reconcile(registry)?;
    let selection = Selection::resolve(args.workspace.as_deref(), &args.projects, registry)?;
    let report = execute(&selection, &args)?;
    emit(&report, args.json)?;
    if report.failed() {
        return Err(report::SilentFailure.into());
    }
    Ok(())
}

pub fn execute(selection: &Selection, args: &CommitArgs) -> Result<Report> {
    let shared = resolve_message(args)?;
    let provider = if args.ai {
        Some(
            model::active_provider()?
                .context("no model configured; run `grazing model login` or pass --message")?,
        )
    } else {
        None
    };
    let projects = parallel_map(&selection.projects, |project| {
        commit_project(
            project,
            args,
            shared.as_deref(),
            provider.as_ref(),
            selection.record.intent.as_deref(),
        )
    });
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

fn commit_project(
    project: &ProjectRecord,
    args: &CommitArgs,
    shared: Option<&str>,
    provider: Option<&model::Provider>,
    intent: Option<&str>,
) -> ProjectReport {
    if let Err(error) = ensure_worktree(project) {
        return ProjectReport::error(project, error);
    }
    let changes = match git::status_count(&project.worktree) {
        Ok(count) => count,
        Err(error) => return ProjectReport::error(project, error),
    };
    if args.all
        && !args.dry_run
        && let Err(error) = ship_git::add_all(&project.worktree)
    {
        return ProjectReport::error(project, error);
    }
    let files = if args.all && args.dry_run {
        status_files(&project.worktree).unwrap_or_default()
    } else {
        match ship_git::staged_files(&project.worktree) {
            Ok(files) => files,
            Err(error) => return ProjectReport::error(project, error),
        }
    };
    if files.is_empty() {
        let state = if changes == 0 {
            "clean"
        } else {
            "nothing-staged"
        };
        return ProjectReport::state(project, state);
    }
    let message = match (args.ai, shared) {
        (true, fallback) if !args.dry_run => {
            let generated = provider.and_then(|provider| {
                match generate_message(provider, project, intent, &project.worktree) {
                    Ok(message) => Some(message),
                    Err(error) => {
                        if fallback.is_none() {
                            eprintln!("  ! {}: {error:#}", project.name);
                        }
                        None
                    }
                }
            });
            generated.map(Ok).unwrap_or_else(|| {
                fallback
                    .map(|message| Ok(message.to_string()))
                    .unwrap_or_else(|| Err(anyhow!("cannot generate a commit message")))
            })
        }
        (true, fallback) => Ok(fallback
            .map(str::to_string)
            .unwrap_or_else(|| "<generated by model>".to_string())),
        (false, Some(message)) => Ok(message.to_string()),
        (false, None) => Err(anyhow!("missing commit message")),
    };
    let message = match message {
        Ok(message) => message,
        Err(error) => return ProjectReport::error(project, error),
    };
    if args.dry_run {
        return ProjectReport {
            project: project.name.clone(),
            state: "would-commit".to_string(),
            commit: None,
            message: Some(message),
            files,
            error: None,
        };
    }
    match ship_git::commit(&project.worktree, &message) {
        Ok(hash) => ProjectReport {
            project: project.name.clone(),
            state: "committed".to_string(),
            commit: Some(hash),
            message: Some(message),
            files,
            error: None,
        },
        Err(error) => ProjectReport::error(project, error),
    }
}

fn resolve_message(args: &CommitArgs) -> Result<Option<String>> {
    if let Some(message) = &args.message {
        let message = message.trim();
        if message.is_empty() {
            bail!("commit message cannot be empty");
        }
        return Ok(Some(message.to_string()));
    }
    if args.ai {
        return Ok(None);
    }
    if !crate::util::is_interactive() {
        bail!("pass --message or --ai");
    }
    let message: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Commit message")
        .interact_text()?;
    let message = message.trim();
    if message.is_empty() {
        bail!("commit message cannot be empty");
    }
    Ok(Some(message.to_string()))
}

fn generate_message(
    provider: &model::Provider,
    project: &ProjectRecord,
    intent: Option<&str>,
    worktree: &std::path::Path,
) -> Result<String> {
    let diff = ship_git::staged_diff(worktree)?;
    if diff.trim().is_empty() {
        bail!("no staged changes");
    }
    let diff = truncate(&diff, 12000);
    let mut user = format!("Project: {}\n", project.name);
    if let Some(intent) = intent {
        user.push_str(&format!("Workspace intent: {intent}\n"));
    }
    user.push_str(&format!(
        "\nStaged diff:\n```diff\n{diff}\n```\n\nReturn one commit message."
    ));
    let client = deepseek::Client::new(provider);
    let content = client.complete(COMMIT_PROMPT, &user, 120, 0.2)?;
    parse_message(&content).context("the model did not return a usable commit message")
}

fn parse_message(content: &str) -> Option<String> {
    let text = strip_fences(content.trim());
    let raw = serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|value| {
            value
                .get("message")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or(text);
    let line = raw.lines().map(str::trim).find(|line| !line.is_empty())?;
    let line = line
        .trim_matches('"')
        .trim_matches('`')
        .trim_end_matches('.')
        .trim();
    if line.is_empty() {
        return None;
    }
    Some(line.chars().take(100).collect())
}

fn strip_fences(text: &str) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    if lines
        .first()
        .is_some_and(|line| line.trim_start().starts_with("```"))
    {
        lines.remove(0);
    }
    if lines
        .last()
        .is_some_and(|line| line.trim_start().starts_with("```"))
    {
        lines.pop();
    }
    lines.join("\n")
}

fn truncate(text: &str, limit: usize) -> String {
    let mut result = text.chars().take(limit).collect::<String>();
    if text.chars().count() > limit {
        result.push_str("\n... (truncated)");
    }
    result
}

fn status_files(worktree: &std::path::Path) -> Result<Vec<String>> {
    let capture = ship_git::run_capture(worktree, &["status", "--porcelain"])?;
    Ok(capture
        .stdout
        .lines()
        .filter_map(|line| line.get(3..).map(str::trim))
        .filter(|path| !path.is_empty())
        .map(str::to_string)
        .collect())
}

fn summarize(projects: &[ProjectReport]) -> Summary {
    let mut summary = Summary {
        projects: projects.len(),
        ..Summary::default()
    };
    for project in projects {
        match project.state.as_str() {
            "committed" => summary.committed += 1,
            "would-commit" => summary.would_commit += 1,
            "clean" => summary.clean += 1,
            "nothing-staged" => summary.nothing_staged += 1,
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
    let state_width = report
        .projects
        .iter()
        .map(|project| project.state.chars().count())
        .chain(std::iter::once("STATE".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<state_width$}  COMMIT  MESSAGE",
        "PROJECT", "STATE"
    );
    for project in &report.projects {
        println!(
            "{:<name_width$}  {:<state_width$}  {:<6}  {}",
            project.project,
            project.state,
            project.commit.as_deref().unwrap_or("-"),
            project
                .message
                .as_deref()
                .or(project.error.as_deref())
                .unwrap_or("-")
        );
    }
    let summary = &report.summary;
    println!();
    if report.dry_run {
        println!(
            "{} project{}  ·  {} would commit  ·  {} clean  ·  {} nothing staged  ·  {} error{}",
            summary.projects,
            if summary.projects == 1 { "" } else { "s" },
            summary.would_commit,
            summary.clean,
            summary.nothing_staged,
            summary.errors,
            if summary.errors == 1 { "" } else { "s" }
        );
    } else {
        println!(
            "{} project{}  ·  {} committed  ·  {} clean  ·  {} nothing staged  ·  {} error{}",
            summary.projects,
            if summary.projects == 1 { "" } else { "s" },
            summary.committed,
            summary.clean,
            summary.nothing_staged,
            summary.errors,
            if summary.errors == 1 { "" } else { "s" }
        );
    }
}

impl ProjectReport {
    fn state(project: &ProjectRecord, state: &str) -> Self {
        ProjectReport {
            project: project.name.clone(),
            state: state.to_string(),
            commit: None,
            message: None,
            files: Vec::new(),
            error: None,
        }
    }

    fn error(project: &ProjectRecord, error: anyhow::Error) -> Self {
        ProjectReport {
            project: project.name.clone(),
            state: "error".to_string(),
            commit: None,
            message: None,
            files: Vec::new(),
            error: Some(format!("{error:#}")),
        }
    }
}
