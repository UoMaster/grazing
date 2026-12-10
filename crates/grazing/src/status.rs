use crate::git;
use crate::registry::{self, ProjectRecord, Registry};
use crate::report;
use crate::show;
use anyhow::Result;
use dialoguer::theme::ColorfulTheme;

pub(crate) mod parse;
pub(crate) mod render;

pub(crate) use self::parse::{parse_porcelain, relative_time};
pub(crate) use self::render::{CommitInfo, Output, ProjectStatus, Summary, print_human};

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

pub(crate) fn inspect_all(projects: &[ProjectRecord]) -> Vec<ProjectStatus> {
    if projects.is_empty() {
        return Vec::new();
    }
    let workers = workers(projects.len());
    let chunk_size = projects.len().div_ceil(workers);
    let mut statuses = std::thread::scope(|scope| {
        let handles: Vec<_> = projects
            .chunks(chunk_size)
            .map(|chunk| scope.spawn(move || chunk.iter().map(inspect_project).collect::<Vec<_>>()))
            .collect();
        let mut statuses = Vec::with_capacity(projects.len());
        for handle in handles {
            if let Ok(chunk) = handle.join() {
                statuses.extend(chunk);
            }
        }
        statuses
    });
    statuses.sort_by_cached_key(|status| status.name.to_lowercase());
    statuses
}

fn inspect_project(project: &ProjectRecord) -> ProjectStatus {
    let present = project.worktree.join(".git").is_file();
    let mut status = ProjectStatus {
        name: project.name.clone(),
        source: project.path.display().to_string(),
        worktree: project.worktree.display().to_string(),
        branch: None,
        base: project.base.clone(),
        present,
        dirty: 0,
        staged: 0,
        unstaged: 0,
        untracked: 0,
        conflicts: 0,
        ahead: None,
        behind: None,
        unpushed: None,
        last_commit: None,
        error: None,
        base_error: None,
    };
    if !present {
        return status;
    }
    let porcelain = match git::status_porcelain_v2(&project.worktree) {
        Ok(text) => parse_porcelain(&text),
        Err(error) => {
            status.error = Some(format!("{error:#}"));
            return status;
        }
    };
    status.branch = porcelain.branch;
    status.dirty = porcelain.dirty;
    status.staged = porcelain.staged;
    status.unstaged = porcelain.unstaged;
    status.untracked = porcelain.untracked;
    status.conflicts = porcelain.conflicts;
    status.unpushed = match (porcelain.upstream.as_deref(), porcelain.ahead) {
        (Some(_), Some(ahead)) => Some(ahead),
        _ => git::unpushed_count(&project.worktree).ok(),
    };
    status.last_commit = git::last_commit(&project.worktree)
        .ok()
        .flatten()
        .map(|commit| CommitInfo {
            hash: commit.hash,
            subject: commit.subject,
            timestamp: commit.timestamp,
        });
    if status.last_commit.is_none() {
        status.unpushed = Some(0);
    }
    if let Some(base) = &project.base {
        match git::divergence(&project.worktree, base) {
            Ok(divergence) => {
                status.ahead = Some(divergence.ahead);
                status.behind = Some(divergence.behind);
            }
            Err(error) => {
                status.base_error = Some(format!("cannot compare with {base}: {error:#}"));
            }
        }
    }
    status
}

pub(crate) fn summarize(projects: &[ProjectStatus]) -> Summary {
    let mut summary = Summary {
        projects: projects.len(),
        ..Summary::default()
    };
    for project in projects {
        if !project.present {
            summary.missing += 1;
        }
        summary.dirty += project.dirty;
        summary.conflicts += project.conflicts;
        summary.ahead += project.ahead.unwrap_or(0);
        summary.behind += project.behind.unwrap_or(0);
        summary.unpushed += project.unpushed.unwrap_or(0);
    }
    summary
}

fn workers(len: usize) -> usize {
    std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .min(8)
        .min(len.max(1))
}

#[cfg(test)]
mod tests {
    use super::{ProjectStatus, summarize};

    fn status(dirty: usize, conflicts: usize, present: bool) -> ProjectStatus {
        ProjectStatus {
            name: "api".to_string(),
            source: String::new(),
            worktree: String::new(),
            branch: None,
            base: None,
            present,
            dirty,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            conflicts,
            ahead: None,
            behind: None,
            unpushed: None,
            last_commit: None,
            error: None,
            base_error: None,
        }
    }

    #[test]
    fn summarizes_projects() {
        let mut api = status(2, 1, true);
        api.ahead = Some(3);
        api.behind = Some(1);
        api.unpushed = Some(2);
        let mut web = status(0, 0, true);
        web.ahead = Some(0);
        web.behind = Some(0);
        web.unpushed = Some(0);
        let missing = status(0, 0, false);
        let summary = summarize(&[api, web, missing]);
        assert_eq!(summary.projects, 3);
        assert_eq!(summary.dirty, 2);
        assert_eq!(summary.conflicts, 1);
        assert_eq!(summary.ahead, 3);
        assert_eq!(summary.behind, 1);
        assert_eq!(summary.unpushed, 2);
        assert_eq!(summary.missing, 1);
    }
}
