use crate::registry::WorkspaceRecord;
use anyhow::{Result, bail};

use super::git as sync_git;
use super::output::{self, ProjectReport, Summary};
use super::state::{self, Entry, EntryState, Mode};

pub fn resume(record: &WorkspaceRecord, json: bool) -> Result<(Mode, Vec<ProjectReport>, Summary)> {
    let Some(mut state) = state::load(&record.path)? else {
        bail!("no sync in progress; run `grazing sync` first");
    };
    if state.is_empty() {
        state::remove(&record.path);
        bail!("no sync in progress; run `grazing sync` first");
    }
    let mode = state.mode;
    let branch = state.branch.clone();
    let mut reports = Vec::new();
    for entry in state.projects.clone() {
        let report = resume_entry(&entry, &branch, mode, json);
        let keep = matches!(report.state.as_str(), "conflict" | "error");
        if keep {
            state.upsert(Entry {
                name: entry.name.clone(),
                base: entry.base.clone(),
                recorded_base: entry.recorded_base.clone(),
                worktree: entry.worktree.clone(),
                state: if report.state == "conflict" {
                    EntryState::Conflict
                } else {
                    EntryState::Error
                },
                message: report.message.clone(),
            });
        } else {
            state.remove(&entry.name);
        }
        if state.is_empty() {
            state::remove(&record.path);
        } else {
            state::save(&record.path, &state)?;
        }
        reports.push(report);
    }
    let summary = output::summarize(&reports, reports.len());
    Ok((mode, reports, summary))
}

pub fn abort(record: &WorkspaceRecord, json: bool) -> Result<(Mode, Vec<ProjectReport>, Summary)> {
    let Some(mut state) = state::load(&record.path)? else {
        bail!("no sync in progress; run `grazing sync` first");
    };
    if state.is_empty() {
        state::remove(&record.path);
        bail!("no sync in progress; run `grazing sync` first");
    }
    let mode = state.mode;
    let branch = state.branch.clone();
    let mut reports = Vec::new();
    for entry in state.projects.clone() {
        let report = abort_entry(&entry, &branch, mode, json);
        let keep = report.state == "error";
        if keep {
            state.upsert(Entry {
                name: entry.name.clone(),
                base: entry.base.clone(),
                recorded_base: entry.recorded_base.clone(),
                worktree: entry.worktree.clone(),
                state: EntryState::Error,
                message: report.message.clone(),
            });
        } else {
            state.remove(&entry.name);
        }
        if state.is_empty() {
            state::remove(&record.path);
        } else {
            state::save(&record.path, &state)?;
        }
        reports.push(report);
    }
    let summary = output::summarize(&reports, reports.len());
    Ok((mode, reports, summary))
}

fn resume_entry(entry: &Entry, branch: &str, mode: Mode, json: bool) -> ProjectReport {
    let mut report = entry_report(entry, branch, "error");
    if !entry.worktree.join(".git").is_file() {
        return entry_report(entry, branch, "skipped")
            .with_message("worktree is missing".to_string());
    }
    let Some(operation) = sync_git::operation_in_progress(&entry.worktree) else {
        return entry_report(entry, branch, "skipped")
            .with_message("no rebase or merge is in progress".to_string());
    };
    if operation != mode.label() {
        return report.with_message(format!(
            "a {operation} is in progress, expected {}",
            mode.label()
        ));
    }
    let files = sync_git::conflicted_files(&entry.worktree).unwrap_or_default();
    if !files.is_empty() {
        return entry_report(entry, branch, "conflict").with_files(files);
    }
    let result = match sync_git::resume(&entry.worktree, mode, json) {
        Ok(result) => result,
        Err(error) => {
            return report.with_message(format!("cannot run git: {error:#}"));
        }
    };
    if result.success() {
        if let Some(operation) = sync_git::operation_in_progress(&entry.worktree) {
            return attach(
                entry_report(entry, branch, "conflict")
                    .with_message(format!("{operation} is still in progress")),
                &result,
                json,
            );
        }
        let files = sync_git::conflicted_files(&entry.worktree).unwrap_or_default();
        if files.is_empty() {
            return attach(entry_report(entry, branch, "continued"), &result, json);
        }
        return attach(
            entry_report(entry, branch, "conflict").with_files(files),
            &result,
            json,
        );
    }
    let files = sync_git::conflicted_files(&entry.worktree).unwrap_or_default();
    if !files.is_empty() {
        return attach(
            entry_report(entry, branch, "conflict").with_files(files),
            &result,
            json,
        );
    }
    report = report.with_message(result.message());
    attach(report, &result, json)
}

fn abort_entry(entry: &Entry, branch: &str, mode: Mode, json: bool) -> ProjectReport {
    let report = entry_report(entry, branch, "error");
    if !entry.worktree.join(".git").is_file() {
        return entry_report(entry, branch, "skipped")
            .with_message("worktree is missing".to_string());
    }
    let Some(operation) = sync_git::operation_in_progress(&entry.worktree) else {
        return entry_report(entry, branch, "skipped")
            .with_message("no rebase or merge is in progress".to_string());
    };
    if operation != mode.label() {
        return report.with_message(format!(
            "a {operation} is in progress, expected {}",
            mode.label()
        ));
    }
    match sync_git::abort(&entry.worktree, mode, json) {
        Ok(result) if result.success() => {
            if let Some(operation) = sync_git::operation_in_progress(&entry.worktree) {
                return report.with_message(format!("{operation} is still in progress"));
            }
            attach(entry_report(entry, branch, "aborted"), &result, json)
        }
        Ok(result) => report.with_message(result.message()),
        Err(error) => report.with_message(format!("cannot run git: {error:#}")),
    }
}

fn entry_report(entry: &Entry, branch: &str, state: &str) -> ProjectReport {
    ProjectReport {
        project: entry.name.clone(),
        worktree: entry.worktree.display().to_string(),
        branch: branch.to_string(),
        recorded_base: entry.recorded_base.clone(),
        base: Some(entry.base.clone()),
        state: state.to_string(),
        ahead: 0,
        behind: 0,
        files: Vec::new(),
        message: entry.message.clone(),
        stdout: None,
        stderr: None,
    }
}

fn attach(report: ProjectReport, result: &sync_git::CommandResult, json: bool) -> ProjectReport {
    if json {
        report.with_output(result.stdout.clone(), result.stderr.clone())
    } else {
        report
    }
}
