use crate::git;
use crate::registry::ProjectRecord;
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
    };
    if !present {
        report.error = Some("worktree is missing".to_string());
        return report;
    }
    report.branch = git::current_branch(&project.worktree);
    let extra = if options.staged {
        vec!["--cached".to_string()]
    } else if options.base {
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
    if options.stat {
        if !options.json {
            match git::diff_stat(&project.worktree, &extra_refs, options.color) {
                Ok(text) if !text.is_empty() => report.stat = Some(text),
                Ok(_) => {}
                Err(error) => report.error = Some(format!("{error:#}")),
            }
        }
    } else if !options.name_only {
        match git::diff_text(&project.worktree, &extra_refs, options.color) {
            Ok(text) if !text.is_empty() => report.patch = Some(text),
            Ok(_) => {}
            Err(error) => report.error = Some(format!("{error:#}")),
        }
    }
    report
}

fn workers(len: usize) -> usize {
    std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(4)
        .min(8)
        .min(len.max(1))
}
