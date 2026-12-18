use super::{DeleteOptions, Kind, Outcome, Plan};
use crate::report;
use crate::util;
use anyhow::Result;
use grazing_schema::RemovalProject;
use serde::Serialize;
use std::collections::HashSet;

#[derive(Serialize)]
struct Output {
    workspace: String,
    id: String,
    workspace_branch: String,
    path: String,
    dry_run: bool,
    keep_branches: bool,
    force: bool,
    force_branch: bool,
    workspace_deleted: bool,
    projects: Vec<ProjectOutput>,
    blockers: Vec<String>,
    errors: Vec<String>,
}

#[derive(Serialize)]
struct ProjectOutput {
    name: String,
    source: String,
    worktree: String,
    branch: Option<String>,
    base: Option<String>,
    branch_exists: bool,
    branch_deleted: Option<String>,
    changes: usize,
    unpushed: usize,
    unmerged: Option<usize>,
    present: bool,
    removed: bool,
    branch_in_use: Option<String>,
    source_missing: bool,
}

pub(super) fn emit(
    plan: &Plan,
    outcome: &Outcome,
    options: &DeleteOptions,
    blockers: &[String],
    json: bool,
    kind: Kind,
    workspace_deleted: bool,
) -> Result<()> {
    let deleted: HashSet<&str> = outcome
        .deleted_branches
        .iter()
        .map(String::as_str)
        .collect();
    let removed: HashSet<&str> = outcome
        .removed_worktrees
        .iter()
        .map(String::as_str)
        .collect();
    let projects = plan
        .plan
        .projects
        .iter()
        .map(|item| project_output(item, options, &deleted, &removed))
        .collect();

    if json {
        let output = Output {
            workspace: plan.plan.workspace.clone(),
            id: plan.plan.id.clone(),
            workspace_branch: plan.plan.branch.clone(),
            path: plan.plan.path.clone(),
            dry_run: options.dry_run,
            keep_branches: options.keep_branches,
            force: options.force,
            force_branch: options.force_branch,
            workspace_deleted,
            projects,
            blockers: blockers.to_vec(),
            errors: outcome.errors.clone(),
        };
        println!("{}", serde_json::to_string_pretty(&output)?);
        return Ok(());
    }

    if options.dry_run {
        return Ok(());
    }

    match kind {
        Kind::Workspace => {
            if plan.plan.present {
                println!("deleted workspace {}", plan.plan.workspace);
            } else {
                println!(
                    "removed missing workspace {} from the registry",
                    plan.plan.workspace
                );
            }
        }
        Kind::Project => {
            let names = plan
                .plan
                .projects
                .iter()
                .map(|item| item.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            println!("removed project {names} from {}", plan.plan.workspace);
        }
    }
    println!("  worktrees removed: {}", outcome.removed_worktrees.len());
    println!("  branches deleted: {}", outcome.deleted_branches.len());
    for error in &outcome.errors {
        report::warning(error);
    }
    Ok(())
}

fn project_output(
    item: &RemovalProject,
    options: &DeleteOptions,
    deleted: &HashSet<&str>,
    removed: &HashSet<&str>,
) -> ProjectOutput {
    let key = item
        .delete_branch
        .as_ref()
        .map(|branch| format!("{}/{}", item.name, branch));
    let branch_deleted = if options.keep_branches {
        None
    } else if options.dry_run {
        item.delete_branch.clone()
    } else {
        key.as_deref()
            .filter(|key| deleted.contains(key))
            .and_then(|_| item.delete_branch.clone())
    };
    let worktree_removed = if options.dry_run {
        true
    } else {
        !item.present || removed.contains(item.worktree.as_str())
    };
    ProjectOutput {
        name: item.name.clone(),
        source: item.source.clone(),
        worktree: item.worktree.clone(),
        branch: item.branch.clone(),
        base: item.base.clone(),
        branch_exists: item.branch_exists,
        branch_deleted,
        changes: item.changes,
        unpushed: item.unpushed,
        unmerged: item.unmerged,
        present: item.present,
        removed: worktree_removed,
        branch_in_use: item.branch_in_use.clone(),
        source_missing: item.source_missing,
    }
}

fn delete_label(item: &RemovalProject, options: &DeleteOptions) -> String {
    if options.keep_branches {
        return "keep".to_string();
    }
    item.delete_branch
        .clone()
        .unwrap_or_else(|| "-".to_string())
}

pub(super) fn print_plan(plan: &Plan, options: &DeleteOptions, blockers: &[String], kind: Kind) {
    println!("workspace  {}", plan.plan.workspace);
    println!("id         {}", plan.plan.id);
    println!("branch     {}", plan.plan.branch);
    println!(
        "path       {}",
        util::display_path(std::path::Path::new(&plan.plan.path))
    );
    if !plan.plan.present {
        println!("state      missing from disk");
    }
    match kind {
        Kind::Workspace => println!(
            "removes    the entire workspace directory, including non-Git files (AGENTS.md, ignored files)"
        ),
        Kind::Project => println!("removes    the selected project worktree from the workspace"),
    }
    println!();

    let name_width = plan
        .plan
        .projects
        .iter()
        .map(|item| item.name.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let branch_width = plan
        .plan
        .projects
        .iter()
        .map(|item| item.branch_label().chars().count())
        .chain(std::iter::once("BRANCH".len()))
        .max()
        .unwrap_or(0);
    let delete_width = plan
        .plan
        .projects
        .iter()
        .map(|item| delete_label(item, options).chars().count())
        .chain(std::iter::once("DELETE".len()))
        .max()
        .unwrap_or(0);
    let status_width = plan
        .plan
        .projects
        .iter()
        .map(|item| item.status_label().chars().count())
        .chain(std::iter::once("STATUS".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<branch_width$}  {:<delete_width$}  {:>7}  {:>8}  {:>8}  {:<status_width$}  WORKTREE",
        "PROJECT", "BRANCH", "DELETE", "CHANGES", "UNPUSHED", "UNMERGED", "STATUS"
    );
    for item in &plan.plan.projects {
        println!(
            "{:<name_width$}  {:<branch_width$}  {:<delete_width$}  {:>7}  {:>8}  {:>8}  {:<status_width$}  {}",
            item.name,
            item.branch_label(),
            delete_label(item, options),
            item.changes,
            item.unpushed,
            item.unmerged_label(),
            item.status_label(),
            util::display_path(std::path::Path::new(&item.worktree))
        );
    }
    println!();

    let worktrees = plan
        .plan
        .projects
        .iter()
        .filter(|item| item.present)
        .count();
    let branches = plan.plan.deleted_branches(options.keep_branches).len();
    println!(
        "{worktrees} worktree{} · {branches} branch{} to delete",
        if worktrees == 1 { "" } else { "s" },
        if branches == 1 { "" } else { "es" }
    );
    if options.dry_run {
        println!("dry run: nothing was changed");
    }
    for blocker in blockers {
        report::warning(blocker);
    }
}

pub(super) fn prompt(plan: &Plan, options: &DeleteOptions, kind: Kind) -> String {
    let worktrees = plan
        .plan
        .projects
        .iter()
        .filter(|item| item.present)
        .count();
    let branches = if options.keep_branches {
        "keeping branches".to_string()
    } else {
        let count = plan.plan.deleted_branches(false).len();
        format!("{count} branch{}", if count == 1 { "" } else { "es" })
    };
    let mut lines = Vec::new();
    match kind {
        Kind::Workspace => {
            lines.push(format!(
                "Delete workspace {} ({} worktree{}, {branches}) and the entire directory {} including non-Git files?",
                plan.plan.workspace,
                worktrees,
                if worktrees == 1 { "" } else { "s" },
                util::display_path(std::path::Path::new(&plan.plan.path))
            ));
        }
        Kind::Project => {
            let name = plan
                .plan
                .projects
                .first()
                .map(|item| item.name.as_str())
                .unwrap_or("");
            lines.push(format!(
                "Remove project {name} from {} ({branches})?",
                plan.plan.workspace
            ));
        }
    }
    for item in &plan.plan.projects {
        lines.push(format!(
            "{}  branch {}  {}  changes {}  unpushed {}  unmerged {}  {}",
            item.name,
            item.branch_label(),
            item.branch_action(options.keep_branches),
            item.changes,
            item.unpushed,
            item.unmerged_label(),
            util::display_path(std::path::Path::new(&item.worktree))
        ));
    }
    lines.join("\n")
}
