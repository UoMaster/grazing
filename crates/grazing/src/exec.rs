use crate::git;
use crate::registry::{self, ProjectRecord, Registry, WorkspaceRecord};
use crate::report;
use crate::show;
use anyhow::{Result, anyhow, bail};
use clap::Args;
use dialoguer::theme::ColorfulTheme;
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

mod process;
mod render;

use self::process::{Env, Options as ProcessOptions, Outcome, Output as ProcessOutput};
use self::render::{
    Summary, prefix, prefix_width, print_json, print_line, print_summary, summarize,
};

#[derive(Debug, Args)]
pub struct ExecArgs {
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "ID|GROUP/NAME|PATH",
        help = "Workspace to run in; inferred from the current directory when omitted"
    )]
    pub workspace: Option<String>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Only run in this project; repeat for several projects"
    )]
    pub projects: Vec<String>,
    #[arg(
        short = 'j',
        long = "jobs",
        value_name = "N",
        help = "Maximum parallel projects (default: CPU count, capped at 8)"
    )]
    pub jobs: Option<usize>,
    #[arg(long, help = "Stop starting new projects after the first failure")]
    pub fail_fast: bool,
    #[arg(
        long,
        value_name = "SECONDS",
        help = "Kill a project's command after this many seconds"
    )]
    pub timeout: Option<u64>,
    #[arg(long, help = "Run the command through a shell")]
    pub shell: bool,
    #[arg(
        long,
        help = "Only run in projects with changes relative to their base"
    )]
    pub changed: bool,
    #[arg(long, conflicts_with = "jsonl", help = "Print the result as JSON")]
    pub json: bool,
    #[arg(long, help = "Print one JSON object per project as it finishes")]
    pub jsonl: bool,
    #[arg(
        required = true,
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "COMMAND",
        help = "Command and arguments; use -- before options"
    )]
    pub command: Vec<String>,
}

pub fn run(args: ExecArgs, registry: &mut Registry) -> Result<()> {
    if args.command.is_empty() {
        bail!("missing command");
    }
    if args.jobs == Some(0) {
        bail!("--jobs must be at least 1");
    }
    if args.timeout == Some(0) {
        bail!("--timeout must be at least 1 second");
    }
    let theme = ColorfulTheme::default();
    registry::reconcile(registry)?;
    let record = show::resolve(args.workspace.as_deref(), registry, &theme)?.clone();
    let selected = select_projects(&record, &args.projects)?;
    if selected.is_empty() {
        bail!("workspace {} has no projects", record.reference());
    }
    let selected = if args.changed {
        changed_projects(selected)
    } else {
        selected
    };
    if selected.is_empty() {
        if args.json {
            let reference = record.reference();
            print_json(
                &record,
                &reference,
                &args.command,
                args.shell,
                Vec::new(),
                Summary::default(),
            )?;
        } else if !args.jsonl {
            println!("No projects have changes.");
        }
        return Ok(());
    }

    let jobs = job_count(args.jobs, selected.len());
    let timeout = args.timeout.map(Duration::from_secs);
    let inherit = jobs == 1 && !args.json && !args.jsonl;
    let outcomes = execute_all(
        &record,
        &selected,
        &args,
        jobs,
        timeout,
        inherit,
        prefix_width(&selected),
    );
    let skipped = selected.len() - outcomes.len();
    let summary = summarize(&outcomes, skipped);
    let failed = summary.failed > 0;
    if args.json {
        let reference = record.reference();
        print_json(
            &record,
            &reference,
            &args.command,
            args.shell,
            outcomes,
            summary,
        )?;
    } else if !args.jsonl {
        print_summary(&outcomes, &summary);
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

fn changed_projects(projects: Vec<&ProjectRecord>) -> Vec<&ProjectRecord> {
    projects
        .into_iter()
        .filter(|project| project_changed(project))
        .collect()
}

fn project_changed(project: &ProjectRecord) -> bool {
    if !project.worktree.join(".git").is_file() {
        return false;
    }
    match git::status_count(&project.worktree) {
        Ok(0) => {}
        Ok(_) => return true,
        Err(error) => {
            report::warning(&format!("{}: cannot read status: {error:#}", project.name));
            return true;
        }
    }
    let Some(base) = &project.base else {
        return false;
    };
    match git::resolve_base(
        &project.worktree,
        base,
        project.base_oid.as_deref(),
        project.base_upstream.as_deref(),
    ) {
        Ok(resolved) => {
            if let Some(warning) = &resolved.warning {
                report::warning(&format!("{}: {warning}", project.name));
            }
            let reference = git::comparison_ref(&resolved).to_string();
            match git::divergence(&project.worktree, &reference) {
                Ok(divergence) => divergence.ahead > 0,
                Err(error) => {
                    report::warning(&format!(
                        "{}: cannot compare with {base}: {error:#}",
                        project.name
                    ));
                    true
                }
            }
        }
        Err(error) => {
            report::warning(&format!(
                "{}: cannot compare with {base}: {error:#}",
                project.name
            ));
            true
        }
    }
}

fn execute_all(
    record: &WorkspaceRecord,
    projects: &[&ProjectRecord],
    args: &ExecArgs,
    jobs: usize,
    timeout: Option<Duration>,
    inherit: bool,
    width: usize,
) -> Vec<(usize, Outcome)> {
    let reference = record.reference();
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let results = Mutex::new(Vec::new());
    let run_one = |index: usize, project: &ProjectRecord| -> Outcome {
        let output = if args.json || args.jsonl {
            ProcessOutput::Capture
        } else if inherit {
            ProcessOutput::Inherit
        } else {
            ProcessOutput::Stream(prefix(&project.name, width, index))
        };
        let options = ProcessOptions {
            command: &args.command,
            shell: args.shell,
            timeout,
            env: Env {
                workspace: &reference,
                workspace_path: &record.path,
                branch: &record.branch,
                base: project.base.as_deref(),
            },
            output,
        };
        if inherit && projects.len() > 1 {
            eprintln!("\n== {}  {} ==", project.name, record.branch);
        }
        process::run(&project.name, &project.worktree, &options)
    };

    if jobs <= 1 {
        let mut outcomes = Vec::new();
        for (index, project) in projects.iter().enumerate() {
            if args.fail_fast && failed.load(Ordering::Relaxed) {
                break;
            }
            let outcome = run_one(index, project);
            if args.jsonl {
                print_line(&reference, &outcome);
            }
            if !outcome.success() {
                failed.store(true, Ordering::Relaxed);
            }
            outcomes.push((index, outcome));
        }
        return outcomes;
    }

    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| {
                loop {
                    if args.fail_fast && failed.load(Ordering::Relaxed) {
                        break;
                    }
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(project) = projects.get(index) else {
                        break;
                    };
                    let outcome = run_one(index, project);
                    if args.jsonl {
                        print_line(&reference, &outcome);
                    }
                    if !outcome.success() {
                        failed.store(true, Ordering::Relaxed);
                    }
                    results
                        .lock()
                        .expect("exec results are not poisoned")
                        .push((index, outcome));
                }
            });
        }
    });
    let mut outcomes = results.into_inner().expect("exec results are not poisoned");
    outcomes.sort_by_key(|(index, _)| *index);
    outcomes
}

fn job_count(requested: Option<usize>, projects: usize) -> usize {
    let default = std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .min(8);
    requested.unwrap_or(default).max(1).min(projects.max(1))
}
