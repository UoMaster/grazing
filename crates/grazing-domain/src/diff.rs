use crate::git;
use crate::registry::ProjectRecord;
use std::path::PathBuf;

const UNTRACKED_PATCH_LIMIT: usize = 512 * 1024;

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
        warnings: Vec::new(),
    };
    if !present {
        report.error = Some("worktree is missing".to_string());
        return report;
    }
    report.branch = git::current_branch(&project.worktree);
    let extra = if options.staged {
        vec!["--cached".to_string()]
    } else if options.base {
        let Some(base) = project.base.as_deref() else {
            report.error = Some("no recorded base branch".to_string());
            return report;
        };
        match git::merge_base(&project.worktree, base) {
            Ok(hash) => vec![hash],
            Err(error) => {
                report.error = Some(format!("{error:#}"));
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
    let scan = match git::untracked_scan(&project.worktree) {
        Ok(scan) => scan,
        Err(error) => {
            report
                .warnings
                .push(format!("cannot list untracked files: {error:#}"));
            git::UntrackedScan {
                entries: Vec::new(),
                warnings: Vec::new(),
            }
        }
    };
    report.untracked = scan.entries.len();
    report.warnings.extend(scan.warnings);
    if options.base {
        for entry in &scan.entries {
            report.files.push(git::DiffFile {
                path: entry.path.clone(),
                additions: entry.additions,
                deletions: entry.deletions,
                binary: entry.binary,
            });
        }
        report
            .files
            .sort_by(|left, right| left.path.cmp(&right.path));
    }
    if options.stat {
        if !options.json {
            match git::diff_stat(&project.worktree, &extra_refs, options.color) {
                Ok(text) => {
                    if options.base && !scan.entries.is_empty() {
                        report.stat = Some(combined_stat(
                            &text,
                            &report.files,
                            &scan.entries,
                            options.color,
                        ));
                    } else if !text.is_empty() {
                        report.stat = Some(text);
                    }
                }
                Err(error) => report.error = Some(format!("{error:#}")),
            }
        }
    } else if !options.name_only {
        match git::diff_text(&project.worktree, &extra_refs, options.color) {
            Ok(mut text) => {
                if options.base && !scan.entries.is_empty() {
                    append_untracked_patches(
                        &mut text,
                        &project.worktree,
                        &scan.entries,
                        &mut report.warnings,
                    );
                }
                if !text.is_empty() {
                    report.patch = Some(text);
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
    warnings: &mut Vec<String>,
) {
    let mut added = 0usize;
    let mut truncated = false;
    for entry in entries {
        match git::untracked_patch_known(worktree, &entry.path) {
            Ok(Some(patch)) => {
                if added + patch.len() > UNTRACKED_PATCH_LIMIT {
                    truncated = true;
                    break;
                }
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&patch);
                added += patch.len();
            }
            Ok(None) => {}
            Err(error) => warnings.push(format!("{}: {error:#}", entry.path)),
        }
    }
    if truncated {
        text.push_str("\n… untracked patches truncated\n");
        warnings.push("untracked patches truncated after 512 KB".to_string());
    }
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
