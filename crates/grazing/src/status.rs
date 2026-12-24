use crate::git;
use crate::registry::{self, ProjectRecord, Registry};
use crate::report;
use crate::show;
use anyhow::Result;
use dialoguer::theme::ColorfulTheme;
use grazing_domain::status::{inspect_all, summarize};

pub(crate) mod parse;
pub(crate) mod render;

pub(crate) use self::render::{Output, print_human};

#[derive(Debug, clap::Args)]
pub struct StatusArgs {
    #[arg(
        help = "Workspace ID, GROUP/NAME, name, or path; inferred from the current directory when omitted"
    )]
    pub target: Option<String>,
    #[arg(long, help = "Fetch each project's remote before reporting")]
    pub fetch: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

pub fn run(args: StatusArgs, registry: &mut Registry) -> Result<()> {
    let theme = ColorfulTheme::default();
    registry::reconcile(registry)?;
    let record = show::resolve(args.target.as_deref(), registry, &theme)?.clone();
    if args.fetch {
        fetch_all(&record.projects);
    }
    let projects = inspect_all(&record.projects);
    for project in &projects {
        if let Some(error) = &project.error {
            report::warning(&format!("{}: {error}", project.name));
        }
        if let Some(error) = &project.base_error {
            report::warning(&format!("{}: {error}", project.name));
        }
        if let Some(warning) = project
            .resolved_base
            .as_ref()
            .and_then(|resolved| resolved.warning.as_deref())
        {
            report::warning(&format!("{}: {warning}", project.name));
        }
    }
    let summary = summarize(&projects);
    if summary.missing > 0 {
        report::warning(&format!(
            "{} worktree{} missing from disk",
            summary.missing,
            if summary.missing == 1 { "" } else { "s" }
        ));
    }
    let output = Output {
        workspace: record.reference(),
        id: record.id.clone(),
        branch: record.branch.clone(),
        intent: record
            .intent
            .clone()
            .filter(|intent| !intent.trim().is_empty()),
        source: record.source.display().to_string(),
        path: record.path.display().to_string(),
        summary,
        projects,
    };
    if args.json {
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        print_human(&output);
    }
    Ok(())
}

fn fetch_all(projects: &[ProjectRecord]) {
    if projects.is_empty() {
        return;
    }
    let workers = workers(projects.len());
    let chunk_size = projects.len().div_ceil(workers);
    let warnings = std::thread::scope(|scope| {
        let handles: Vec<_> = projects
            .chunks(chunk_size)
            .map(|chunk| {
                scope.spawn(move || {
                    let mut warnings = Vec::new();
                    for project in chunk {
                        if let Err(error) = fetch_project(project) {
                            warnings.push(format!("{}: {error:#}", project.name));
                        }
                    }
                    warnings
                })
            })
            .collect();
        let mut warnings = Vec::new();
        for handle in handles {
            if let Ok(chunk) = handle.join() {
                warnings.extend(chunk);
            }
        }
        warnings
    });
    for warning in warnings {
        report::warning(&warning);
    }
}

fn fetch_project(project: &ProjectRecord) -> Result<()> {
    if !project.path.is_dir() || !project.worktree.is_dir() {
        return Ok(());
    }
    let remotes = git::remotes(&project.path)?;
    if remotes.is_empty() {
        return Ok(());
    }
    let remote = fetch_remote(project, &remotes);
    git::fetch(&project.path, &remote)
}

fn workers(len: usize) -> usize {
    std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .min(8)
        .min(len.max(1))
}

fn fetch_remote(project: &ProjectRecord, remotes: &[String]) -> String {
    if let Some(base) = &project.base
        && let Some((remote, _)) = base.split_once('/')
        && remotes.iter().any(|candidate| candidate == remote)
    {
        return remote.to_string();
    }
    if let Some(upstream) = git::upstream(&project.path)
        && let Some((remote, _)) = upstream.split_once('/')
        && remotes.iter().any(|candidate| candidate == remote)
    {
        return remote.to_string();
    }
    if remotes.iter().any(|remote| remote == "origin") {
        return "origin".to_string();
    }
    remotes[0].clone()
}
