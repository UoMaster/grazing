use crate::git;
use crate::registry::ProjectRecord;
use grazing_schema::ResolvedBase;
use std::path::PathBuf;

pub struct Options {
    pub staged: bool,
    pub base: bool,
    pub stat: bool,
    pub name_only: bool,
    pub json: bool,
    pub color: bool,
}

pub struct ProjectDiff {
    pub name: String,
    pub worktree: PathBuf,
    pub branch: Option<String>,
    pub base: Option<String>,
    pub present: bool,
    pub files: Vec<git::DiffFile>,
    pub patch: Option<String>,
    pub stat: Option<String>,
    pub error: Option<String>,
    pub untracked: usize,
    pub untracked_truncated: bool,
    pub staged: usize,
    pub resolved_base: Option<ResolvedBase>,
    pub patch_truncated: bool,
    pub patch_escaped: bool,
    pub patch_bytes: usize,
    pub patch_limit: usize,
    pub warnings: Vec<String>,
}

pub fn collect(projects: &[&ProjectRecord], options: &Options) -> Vec<ProjectDiff> {
    if projects.is_empty() {
        return Vec::new();
    }
    let workers = workers(projects.len());
    let chunk_size = projects.len().div_ceil(workers);
    std::thread::scope(|scope| {
        let handles = projects
            .chunks(chunk_size)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|project| inspect_project(project, options))
                        .collect::<Vec<_>>()
                })
            })
            .collect::<Vec<_>>();
        let mut reports = Vec::with_capacity(projects.len());
        for handle in handles {
            if let Ok(chunk) = handle.join() {
                reports.extend(chunk);
            }
        }
        reports
    })
}

fn inspect_project(project: &ProjectRecord, options: &Options) -> ProjectDiff {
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
        untracked: 0,
        untracked_truncated: false,
        staged: 0,
        resolved_base: None,
        patch_truncated: false,
        patch_escaped: false,
        patch_bytes: 0,
        patch_limit: git::PATCH_LIMIT_BYTES,
        warnings: Vec::new(),
    };
    if !present {
        report.error = Some("worktree is missing".to_string());
        return report;
    }
    report.branch = git::current_branch(&project.worktree);
    let mut extra = Vec::new();
    if options.staged {
        extra.push("--cached".to_string());
    } else if options.base {
        let Some(base) = project.base.as_deref() else {
            report.error = Some("no recorded base branch".to_string());
            return report;
        };
        match git::resolve_base(
            &project.worktree,
            base,
            project.base_oid.as_deref(),
            project.base_upstream.as_deref(),
        ) {
            Ok(resolved) => {
                if let Some(warning) = &resolved.warning {
                    report.warnings.push(warning.clone());
                }
                extra.push(resolved.merge_base.clone());
                report.resolved_base = Some(resolved);
            }
            Err(error) => {
                report.error = Some(format!("{error:#}"));
                return report;
            }
        }
    }
    let extra_refs = extra.iter().map(String::as_str).collect::<Vec<_>>();
    match git::diff_numstat(&project.worktree, &extra_refs) {
        Ok(files) => report.files = files,
        Err(error) => {
            report.error = Some(format!("{error:#}"));
            return report;
        }
    }
    let mut included = Vec::new();
    if !options.staged {
        let scan = match git::untracked_scan(&project.worktree) {
            Ok(scan) => scan,
            Err(error) => {
                report
                    .warnings
                    .push(format!("cannot list untracked files: {error:#}"));
                git::UntrackedScan {
                    entries: Vec::new(),
                    warnings: Vec::new(),
                    total: 0,
                    truncated: false,
                }
            }
        };
        report.warnings.extend(scan.warnings);
        if !options.base {
            match git::staged_count(&project.worktree) {
                Ok(count) => report.staged = count,
                Err(error) => report
                    .warnings
                    .push(format!("cannot count staged changes: {error:#}")),
            }
        }
        included = git::merge_untracked_files(&mut report.files, &scan.entries);
        report.untracked = scan.total;
        report.untracked_truncated = scan.truncated;
        report
            .files
            .sort_by(|left, right| left.path.cmp(&right.path));
    }
    if options.stat {
        match git::diff_stat(&project.worktree, &extra_refs, options.color) {
            Ok(stat) => {
                let tracked = stat.text;
                let text = if !included.is_empty() {
                    combined_stat(&tracked, &report.files, &included, options.color)
                } else {
                    tracked
                };
                if !text.is_empty() {
                    report.stat = Some(text);
                }
            }
            Err(error) => report.error = Some(format!("{error:#}")),
        }
    } else if !options.name_only {
        match git::diff_text_detailed(&project.worktree, &extra_refs, options.color) {
            Ok(diff) => {
                let mut text = diff.text;
                let mut escaped = diff.escaped;
                let git_truncated = diff.truncated;
                let untracked = if included.is_empty() {
                    (false, false)
                } else {
                    append_untracked_patches(
                        &mut text,
                        &project.worktree,
                        &included,
                        git::PATCH_LIMIT_BYTES,
                        &mut report.warnings,
                    )
                };
                escaped |= untracked.1;
                let limited = git::limit_text(text, escaped, git::PATCH_LIMIT_BYTES);
                report.patch_truncated = limited.truncated || untracked.0 || git_truncated;
                report.patch_escaped = limited.escaped;
                report.patch_bytes = limited.bytes;
                report.patch_limit = limited.limit;
                if report.patch_truncated {
                    report
                        .warnings
                        .push(format!("patch truncated after {} bytes", limited.limit));
                }
                if report.patch_escaped {
                    report
                        .warnings
                        .push("patch contains non-UTF-8 bytes escaped as \\xNN".to_string());
                }
                if !limited.text.is_empty() {
                    report.patch = Some(limited.text);
                }
            }
            Err(error) => report.error = Some(format!("{error:#}")),
        }
    }
    report
}

fn append_untracked_patches(
    text: &mut String,
    worktree: &std::path::Path,
    entries: &[git::UntrackedEntry],
    limit: usize,
    warnings: &mut Vec<String>,
) -> (bool, bool) {
    let mut truncated = false;
    let mut escaped = false;
    for entry in entries {
        if text.len() >= limit {
            truncated = true;
            break;
        }
        if !text.is_empty() && !text.ends_with('\n') {
            if text.len() >= limit {
                truncated = true;
                break;
            }
            text.push('\n');
        }
        let remaining = limit.saturating_sub(text.len());
        match git::untracked_patch_from_entry(worktree, entry, remaining) {
            Ok(Some(patch)) => {
                text.push_str(&patch.text);
                escaped |= patch.escaped;
                if patch.truncated {
                    truncated = true;
                    break;
                }
            }
            Ok(None) => {}
            Err(error) => warnings.push(format!("{}: {error:#}", entry.path)),
        }
    }
    (truncated, escaped)
}

fn combined_stat(
    tracked: &str,
    files: &[git::DiffFile],
    entries: &[git::UntrackedEntry],
    color: bool,
) -> String {
    let mut lines = tracked.lines().map(str::to_string).collect::<Vec<_>>();
    if lines
        .last()
        .is_some_and(|line| line.contains("file changed") || line.contains("files changed"))
    {
        lines.pop();
    }
    for entry in entries {
        let line = if entry.binary {
            format!(" {} | Bin 0 -> {} bytes", entry.path, entry.bytes)
        } else {
            let total = entry.additions + entry.deletions;
            let mut graph = "+".repeat(entry.additions.min(50));
            graph.push_str(&"-".repeat(entry.deletions.min(50)));
            if total > 0 && graph.is_empty() {
                graph.push('+');
            }
            format!(" {} | {} {}", entry.path, total, graph)
        };
        lines.push(line);
    }
    let additions = files.iter().map(|file| file.additions).sum::<usize>();
    let deletions = files.iter().map(|file| file.deletions).sum::<usize>();
    let count = files.len();
    let mut summary = format!(
        " {} file{} changed",
        count,
        if count == 1 { "" } else { "s" }
    );
    if additions > 0 {
        summary.push_str(&format!(
            ", {} insertion{}(+)",
            additions,
            if additions == 1 { "" } else { "s" }
        ));
    }
    if deletions > 0 {
        summary.push_str(&format!(
            ", {} deletion{}(-)",
            deletions,
            if deletions == 1 { "" } else { "s" }
        ));
    }
    if color {
        summary = format!("\x1b[32m{summary}\x1b[0m");
    }
    lines.push(summary);
    lines.join("\n")
}

fn workers(len: usize) -> usize {
    std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .min(8)
        .min(len.max(1))
}
