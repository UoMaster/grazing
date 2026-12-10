use crate::git;
use crate::registry::{self, ProjectRecord, Registry, WorkspaceRecord};
use crate::report;
use crate::show;
use crate::util;
use anyhow::{Result, anyhow, bail};
use console::colors_enabled;
use dialoguer::theme::ColorfulTheme;
use serde::Serialize;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, clap::Args)]
pub struct DiffArgs {
    #[arg(
        help = "Workspace ID, GROUP/NAME, name, or path; inferred from the current directory when omitted"
    )]
    pub target: Option<String>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Only diff this project; repeat for several projects"
    )]
    pub projects: Vec<String>,
    #[arg(long, conflicts_with = "base", help = "Diff staged changes")]
    pub staged: bool,
    #[arg(
        long,
        help = "Diff from each project's recorded base branch to the working tree"
    )]
    pub base: bool,
    #[arg(
        long,
        conflicts_with = "name_only",
        help = "Show a diffstat instead of patches"
    )]
    pub stat: bool,
    #[arg(
        long,
        conflicts_with = "stat",
        help = "Show only the changed file names"
    )]
    pub name_only: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Serialize)]
struct Output {
    workspace: String,
    id: String,
    branch: String,
    intent: Option<String>,
    path: String,
    mode: String,
    projects: Vec<ProjectOutput>,
    totals: Totals,
}

#[derive(Serialize)]
struct ProjectOutput {
    name: String,
    branch: Option<String>,
    base: Option<String>,
    worktree: String,
    present: bool,
    files: Vec<FileOutput>,
    patch: Option<String>,
    #[serde(skip)]
    stat: Option<String>,
    error: Option<String>,
}

#[derive(Serialize)]
struct FileOutput {
    path: String,
    additions: usize,
    deletions: usize,
    binary: bool,
}

#[derive(Serialize, Default)]
struct Totals {
    projects: usize,
    files: usize,
    additions: usize,
    deletions: usize,
}

struct ProjectDiff {
    name: String,
    worktree: PathBuf,
    branch: Option<String>,
    base: Option<String>,
    present: bool,
    files: Vec<git::DiffFile>,
    patch: Option<String>,
    stat: Option<String>,
    error: Option<String>,
}

pub fn run(args: DiffArgs, registry: &mut Registry) -> Result<()> {
    let theme = ColorfulTheme::default();
    registry::reconcile(registry)?;
    let record = show::resolve(args.target.as_deref(), registry, &theme)?.clone();
    let selected = select_projects(&record, &args.projects)?;
    if selected.is_empty() {
        bail!("workspace {} has no projects", record.reference());
    }
    if args.base {
        let missing = selected
            .iter()
            .filter(|project| project.base.is_none())
            .map(|project| project.name.as_str())
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            bail!(
                "no recorded base branch for {}; use --staged or recreate the workspace with --base",
                missing.join(", ")
            );
        }
    }

    let color = !args.json && colors_enabled();
    let reports = collect(&selected, &args, color);
    for report in &reports {
        if let Some(error) = &report.error {
            report::warning(&format!("{}: {error}", report.name));
        }
    }
    let output = build_output(&record, &args, reports);
    if args.json {
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        print_human(&output);
    }
    let failures = output
        .projects
        .iter()
        .filter(|project| project.error.is_some())
        .count();
    if failures > 0 {
        bail!(
            "{failures} project{} could not be diffed",
            if failures == 1 { "" } else { "s" }
        );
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

fn collect(projects: &[&ProjectRecord], args: &DiffArgs, color: bool) -> Vec<ProjectDiff> {
    if projects.is_empty() {
        return Vec::new();
    }
    let workers = workers(projects.len());
    let chunk_size = projects.len().div_ceil(workers);
    std::thread::scope(|scope| {
        let handles: Vec<_> = projects
            .chunks(chunk_size)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|project| inspect_project(project, args, color))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let mut reports = Vec::with_capacity(projects.len());
        for handle in handles {
            if let Ok(chunk) = handle.join() {
                reports.extend(chunk);
            }
        }
        reports
    })
}

fn inspect_project(project: &ProjectRecord, args: &DiffArgs, color: bool) -> ProjectDiff {
    let present = project.worktree.join(".git").is_file();
    let mut report = ProjectDiff {
        name: project.name.clone(),
        worktree: project.worktree.clone(),
        branch: None,
        base: project.base.clone(),
        present,
        files: Vec::new(),
        patch: None,
        stat: None,
        error: None,
    };
    if !present {
        report.error = Some("worktree is missing".to_string());
        return report;
    }
    report.branch = git::current_branch(&project.worktree);
    let extra = if args.staged {
        vec!["--cached".to_string()]
    } else if args.base {
        match &project.base {
            Some(base) => vec![base.clone()],
            None => {
                report.error = Some("no recorded base branch".to_string());
                return report;
            }
        }
    } else {
        Vec::new()
    };
    let extra_refs = extra.iter().map(String::as_str).collect::<Vec<_>>();
    match git::diff_numstat(&project.worktree, &extra_refs) {
        Ok(files) => report.files = files,
        Err(error) => {
            report.error = Some(format!("{error:#}"));
            return report;
        }
    }
    if args.stat {
        if !args.json {
            match git::diff_stat(&project.worktree, &extra_refs, color) {
                Ok(text) if !text.is_empty() => report.stat = Some(text),
                Ok(_) => {}
                Err(error) => report.error = Some(format!("{error:#}")),
            }
        }
    } else if !args.name_only {
        match git::diff_text(&project.worktree, &extra_refs, color) {
            Ok(text) if !text.is_empty() => report.patch = Some(text),
            Ok(_) => {}
            Err(error) => report.error = Some(format!("{error:#}")),
        }
    }
    report
}

fn build_output(record: &WorkspaceRecord, args: &DiffArgs, reports: Vec<ProjectDiff>) -> Output {
    let mut totals = Totals::default();
    let projects = reports
        .into_iter()
        .map(|report| {
            if !report.files.is_empty() {
                totals.projects += 1;
            }
            totals.files += report.files.len();
            for file in &report.files {
                totals.additions += file.additions;
                totals.deletions += file.deletions;
            }
            ProjectOutput {
                name: report.name,
                branch: report.branch,
                base: report.base,
                worktree: report.worktree.display().to_string(),
                present: report.present,
                files: report
                    .files
                    .into_iter()
                    .map(|file| FileOutput {
                        path: file.path,
                        additions: file.additions,
                        deletions: file.deletions,
                        binary: file.binary,
                    })
                    .collect(),
                patch: report.patch,
                stat: report.stat,
                error: report.error,
            }
        })
        .collect();
    Output {
        workspace: record.reference(),
        id: record.id.clone(),
        branch: record.branch.clone(),
        intent: record
            .intent
            .clone()
            .filter(|intent| !intent.trim().is_empty()),
        path: record.path.display().to_string(),
        mode: mode_label(args).to_string(),
        projects,
        totals,
    }
}

fn mode_label(args: &DiffArgs) -> &'static str {
    if args.staged {
        "staged"
    } else if args.base {
        "base"
    } else {
        "working"
    }
}

fn print_human(output: &Output) {
    println!("workspace  {}", output.workspace);
    println!("mode       {}", output.mode);
    if let Some(intent) = &output.intent {
        println!("intent     {intent}");
    }
    println!("path       {}", util::display_path(Path::new(&output.path)));
    println!();

    let mut any = false;
    for project in &output.projects {
        if project.files.is_empty() && project.error.is_none() {
            continue;
        }
        any = true;
        let base = if output.mode == "base" {
            format!("  base {}", base_label(project.base.as_deref()))
        } else {
            String::new()
        };
        println!(
            "== {}  {}{} ==",
            project.name,
            branch_label(project.branch.as_deref(), project.present),
            base
        );
        if let Some(error) = &project.error {
            println!("{error}");
        } else if let Some(patch) = &project.patch {
            println!("{patch}");
        } else if let Some(stat) = &project.stat {
            println!("{stat}");
        } else {
            for file in &project.files {
                println!("{}", file.path);
            }
        }
        println!();
    }
    if !any {
        println!("No changes.");
        return;
    }
    println!("{}", totals_line(&output.totals));
}

fn totals_line(totals: &Totals) -> String {
    format!(
        "{} project{}, {} file{}, +{} -{}",
        totals.projects,
        plural_suffix(totals.projects),
        totals.files,
        plural_suffix(totals.files),
        totals.additions,
        totals.deletions
    )
}

fn plural_suffix(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

fn branch_label(branch: Option<&str>, present: bool) -> String {
    if !present {
        return "-".to_string();
    }
    branch.unwrap_or("detached").to_string()
}

fn base_label(base: Option<&str>) -> String {
    base.unwrap_or("-").to_string()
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
    use super::{Totals, totals_line};

    #[test]
    fn formats_totals() {
        let totals = Totals {
            projects: 2,
            files: 3,
            additions: 12,
            deletions: 4,
        };
        assert_eq!(totals_line(&totals), "2 projects, 3 files, +12 -4");
    }

    #[test]
    fn uses_singular_words() {
        let totals = Totals {
            projects: 1,
            files: 1,
            additions: 1,
            deletions: 0,
        };
        assert_eq!(totals_line(&totals), "1 project, 1 file, +1 -0");
    }
}
