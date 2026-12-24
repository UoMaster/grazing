use crate::registry::{self, ProjectRecord, WorkspaceRecord};
use crate::report;
use crate::show;
use crate::util;
use anyhow::{Result, anyhow, bail};
use console::colors_enabled;
use dialoguer::theme::ColorfulTheme;
use grazing_domain::diff::{Options as DomainOptions, ProjectDiff, collect};
use grazing_schema::ResolvedBase;
use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;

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
        help = "Diff from the merge base of each project's recorded base branch and HEAD to the working tree"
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
    patch_truncated: bool,
    patch_escaped: bool,
    patch_bytes: usize,
    patch_limit: usize,
    stat: Option<String>,
    error: Option<String>,
    untracked: usize,
    untracked_truncated: bool,
    staged: usize,
    resolved_base: Option<ResolvedBase>,
    warnings: Vec<String>,
}

#[derive(Serialize)]
struct FileOutput {
    path: String,
    old_path: Option<String>,
    status: grazing_schema::FileStatus,
    additions: usize,
    deletions: usize,
    binary: bool,
    too_large: bool,
}

#[derive(Serialize, Default)]
struct Totals {
    projects: usize,
    files: usize,
    additions: usize,
    deletions: usize,
    untracked: usize,
    untracked_truncated: bool,
    staged: usize,
}

pub fn run(args: DiffArgs) -> Result<()> {
    let json = args.json;
    let output = match load_workspace(&args).and_then(|record| prepare(&args, &record)) {
        Ok(output) => output,
        Err(error) => return fail(json, error),
    };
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

fn fail(json: bool, error: anyhow::Error) -> Result<()> {
    if !json {
        return Err(error);
    }
    let payload = serde_json::json!({
        "error": {
            "code": "diff_failed",
            "message": format!("{error:#}")
        }
    });
    println!("{}", serde_json::to_string_pretty(&payload)?);
    Err(report::SilentFailure.into())
}

fn load_workspace(args: &DiffArgs) -> Result<WorkspaceRecord> {
    let _lock = registry::lock()?;
    let mut registry = registry::ensure()?;
    registry::reconcile(&mut registry)?;
    let theme = ColorfulTheme::default();
    Ok(show::resolve(args.target.as_deref(), &registry, &theme)?.clone())
}

fn prepare(args: &DiffArgs, record: &WorkspaceRecord) -> Result<Output> {
    let selected = select_projects(record, &args.projects)?;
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
    let options = DomainOptions {
        staged: args.staged,
        base: args.base,
        stat: args.stat,
        name_only: args.name_only,
        json: args.json,
        color,
    };
    let reports = collect(&selected, &options);
    for report in &reports {
        if let Some(error) = &report.error {
            report::warning(&format!("{}: {error}", report.name));
        }
        for warning in &report.warnings {
            report::warning(&format!("{}: {warning}", report.name));
        }
    }
    Ok(build_output(record, args, reports))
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

fn build_output(record: &WorkspaceRecord, args: &DiffArgs, reports: Vec<ProjectDiff>) -> Output {
    let mut totals = Totals::default();
    let projects = reports
        .into_iter()
        .map(|report| {
            if !report.files.is_empty() {
                totals.projects += 1;
            }
            totals.files += report.files.len();
            totals.untracked += report.untracked;
            totals.untracked_truncated |= report.untracked_truncated;
            totals.staged += report.staged;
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
                        old_path: file.old_path,
                        status: file.status,
                        additions: file.additions,
                        deletions: file.deletions,
                        binary: file.binary,
                        too_large: file.too_large,
                    })
                    .collect(),
                patch: report.patch,
                patch_truncated: report.patch_truncated,
                patch_escaped: report.patch_escaped,
                patch_bytes: report.patch_bytes,
                patch_limit: report.patch_limit,
                stat: report.stat,
                error: report.error,
                untracked: report.untracked,
                untracked_truncated: report.untracked_truncated,
                staged: report.staged,
                resolved_base: report.resolved_base,
                warnings: report.warnings,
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
            format!("  base {}", base_label(project))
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
                if let Some(old) = &file.old_path {
                    println!("{old} → {}", file.path);
                } else {
                    println!("{}", file.path);
                }
            }
        }
        println!();
    }
    if !any {
        if output.mode == "working" && output.totals.staged > 0 {
            println!("No unstaged changes.");
        } else {
            println!("No changes.");
        }
    } else {
        println!("{}", totals_line(&output.totals));
    }
    if output.totals.untracked_truncated {
        println!("note: untracked file lists are truncated; see warnings for total counts");
    }
    if output.mode == "working" && output.totals.staged > 0 {
        println!(
            "note: {} staged file{} not included in the working diff; use --staged to view them",
            output.totals.staged,
            if output.totals.staged == 1 { "" } else { "s" }
        );
    }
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

fn base_label(project: &ProjectOutput) -> String {
    let Some(resolved) = &project.resolved_base else {
        return project.base.clone().unwrap_or_else(|| "-".to_string());
    };
    let mut label = resolved.recorded.clone();
    if let Some(name) = &resolved.ref_name
        && name != &resolved.recorded
    {
        label.push_str(" → ");
        label.push_str(name);
    }
    let short = &resolved.merge_base[..resolved.merge_base.len().min(12)];
    label.push_str(&format!(" @{short}"));
    label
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
            untracked: 0,
            untracked_truncated: false,
            staged: 0,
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
            untracked: 0,
            untracked_truncated: false,
            staged: 0,
        };
        assert_eq!(totals_line(&totals), "1 project, 1 file, +1 -0");
    }
}
