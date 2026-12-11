use crate::registry::{self, Registry};
use crate::report;
use crate::ship::checks::{self, ChecksArgs};
use crate::ship::commit::{self, CommitArgs};
use crate::ship::land::{self, LandArgs, MergeMethod};
use crate::ship::pr::{self, PrArgs};
use crate::ship::push::{self, PushArgs};
use crate::ship::{Selection, confirm};
use anyhow::{Result, bail};
use clap::Args;
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct ShipArgs {
    #[arg(
        short = 'w',
        long = "workspace",
        value_name = "ID|GROUP/NAME|PATH",
        help = "Workspace to ship; inferred from the current directory when omitted"
    )]
    pub workspace: Option<String>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Only ship this project; repeat for several projects"
    )]
    pub projects: Vec<String>,
    #[arg(
        short = 'm',
        long = "message",
        value_name = "TEXT",
        help = "Commit message for every project"
    )]
    pub message: Option<String>,
    #[arg(
        short = 'a',
        long = "all",
        help = "Stage all changes, including untracked files, before committing"
    )]
    pub all: bool,
    #[arg(long, help = "Generate a commit message per project with the model")]
    pub ai: bool,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Pull request title for every project"
    )]
    pub title: Option<String>,
    #[arg(
        long,
        value_name = "TEXT",
        conflicts_with = "body_file",
        help = "Pull request body shared by every project"
    )]
    pub body: Option<String>,
    #[arg(
        long = "body-file",
        value_name = "FILE",
        conflicts_with = "body",
        help = "Read the pull request body from a file"
    )]
    pub body_file: Option<PathBuf>,
    #[arg(long, help = "Open the pull requests as drafts")]
    pub draft: bool,
    #[arg(long = "label", value_name = "NAME", help = "Label to add; repeatable")]
    pub labels: Vec<String>,
    #[arg(
        long = "reviewer",
        value_name = "LOGIN",
        help = "Reviewer to request; repeatable"
    )]
    pub reviewers: Vec<String>,
    #[arg(
        long,
        value_enum,
        default_value = "squash",
        help = "Merge method used by --land"
    )]
    pub method: MergeMethod,
    #[arg(long, help = "Wait for checks after opening the pull requests")]
    pub wait: bool,
    #[arg(
        long,
        value_name = "SECONDS",
        default_value_t = 900,
        help = "Timeout for --wait and --land"
    )]
    pub timeout: u64,
    #[arg(
        long,
        value_name = "SECONDS",
        default_value_t = 5,
        help = "Polling interval for --wait and --land"
    )]
    pub interval: u64,
    #[arg(long, help = "Merge every pull request after checks pass")]
    pub land: bool,
    #[arg(
        long,
        requires = "land",
        help = "Remove the workspace after every pull request merges"
    )]
    pub cleanup: bool,
    #[arg(
        long,
        requires = "cleanup",
        help = "Keep local branches during --cleanup"
    )]
    pub keep_branches: bool,
    #[arg(
        long,
        requires = "land",
        help = "Merge even when checks or reviews are not ready"
    )]
    pub force: bool,
    #[arg(long, help = "Show the full plan without changing anything")]
    pub dry_run: bool,
    #[arg(short = 'y', long, help = "Skip the confirmation prompt")]
    pub yes: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Serialize)]
struct Report {
    workspace: String,
    id: String,
    branch: String,
    dry_run: bool,
    cancelled: bool,
    error: Option<String>,
    commit: Option<Value>,
    push: Option<Value>,
    pr: Option<Value>,
    checks: Option<Value>,
    land: Option<Value>,
}

pub fn run(args: ShipArgs, registry: &mut Registry) -> Result<()> {
    if args.timeout == 0 {
        bail!("--timeout must be at least 1 second");
    }
    if args.interval == 0 {
        bail!("--interval must be at least 1 second");
    }
    registry::reconcile(registry)?;
    let mut selection = Selection::resolve(args.workspace.as_deref(), &args.projects, registry)?;
    if args.cleanup && selection.projects.len() != selection.record.projects.len() {
        bail!("--cleanup requires the whole workspace; omit --project or use `grazing ws rm`");
    }
    let mut output = Report {
        workspace: selection.reference(),
        id: selection.record.id.clone(),
        branch: selection.record.branch.clone(),
        dry_run: args.dry_run,
        cancelled: false,
        error: None,
        commit: None,
        push: None,
        pr: None,
        checks: None,
        land: None,
    };
    if !args.dry_run {
        if !args.json {
            println!("{}", plan(&selection, &args));
            println!();
        }
        if !confirm("Continue?", args.yes)? {
            output.cancelled = true;
            if !args.json {
                println!("cancelled");
            }
            return finish(output, args.json);
        }
    }
    let commit_args = CommitArgs {
        workspace: None,
        projects: Vec::new(),
        message: args.message.clone(),
        all: args.all,
        ai: args.ai,
        dry_run: args.dry_run,
        json: false,
    };
    let commit = match commit::execute(&selection, &commit_args) {
        Ok(report) => report,
        Err(error) => return finish_error(output, args.json, error),
    };
    if !args.json {
        commit::emit(&commit, false)?;
    }
    let commit_failed = commit.failed() && !args.dry_run;
    output.commit = Some(serde_json::to_value(&commit)?);
    if commit_failed {
        output.error = Some("commit failed".to_string());
        return finish(output, args.json);
    }
    let push_args = PushArgs {
        workspace: None,
        projects: Vec::new(),
        force_with_lease: false,
        dry_run: args.dry_run,
        json: false,
    };
    let pushed = match push::execute(&selection, &push_args) {
        Ok(report) => report,
        Err(error) => return finish_error(output, args.json, error),
    };
    if !args.json {
        push::emit(&pushed, false)?;
    }
    let push_failed = pushed.failed() && !args.dry_run;
    output.push = Some(serde_json::to_value(&pushed)?);
    if push_failed {
        output.error = Some("push failed".to_string());
        return finish(output, args.json);
    }
    let pr_args = PrArgs {
        workspace: None,
        projects: Vec::new(),
        title: args.title.clone(),
        body: args.body.clone(),
        body_file: args.body_file.clone(),
        draft: args.draft,
        labels: args.labels.clone(),
        reviewers: args.reviewers.clone(),
        dry_run: args.dry_run,
        json: false,
    };
    let pull_requests = match pr::execute(&selection, &pr_args, registry) {
        Ok(report) => report,
        Err(error) => return finish_error(output, args.json, error),
    };
    if !args.json {
        pr::emit(&pull_requests, false)?;
    }
    let pr_failed = pull_requests.failed() && !args.dry_run;
    output.pr = Some(serde_json::to_value(&pull_requests)?);
    if pr_failed {
        output.error = Some("pull request creation failed".to_string());
        return finish(output, args.json);
    }
    if args.dry_run {
        if !args.json {
            println!();
            println!(
                "dry run: would wait for checks and merge after the pull requests are created"
            );
        }
        return finish(output, args.json);
    }
    selection.reload(registry);
    if args.land {
        let land_args = LandArgs {
            workspace: None,
            projects: Vec::new(),
            method: args.method,
            wait: !args.force,
            timeout: args.timeout,
            interval: args.interval,
            cleanup: args.cleanup,
            keep_branches: args.keep_branches,
            force: args.force,
            dry_run: false,
            yes: true,
            json: false,
        };
        let landed = match land::execute(&selection, &land_args, registry) {
            Ok(report) => report,
            Err(error) => return finish_error(output, args.json, error),
        };
        if !args.json {
            land::emit(&landed, false)?;
        }
        let land_failed = landed.failed();
        output.land = Some(serde_json::to_value(&landed)?);
        if land_failed {
            output.error = Some("land failed".to_string());
        }
        return finish(output, args.json);
    }
    if args.wait {
        let check_args = ChecksArgs {
            workspace: None,
            projects: Vec::new(),
            wait: true,
            timeout: args.timeout,
            interval: args.interval,
            json: false,
        };
        let checked = match checks::execute(&selection, &check_args) {
            Ok(report) => report,
            Err(error) => return finish_error(output, args.json, error),
        };
        if !args.json {
            checks::emit(&checked, false)?;
        }
        let check_failed = checked.failed();
        output.checks = Some(serde_json::to_value(&checked)?);
        if check_failed {
            output.error = Some("checks failed".to_string());
        }
    } else if !args.json {
        println!();
        println!("next: grazing checks --wait");
        println!("      grazing land --yes");
    }
    finish(output, args.json)
}

fn plan(selection: &Selection, args: &ShipArgs) -> String {
    let mut steps = vec![
        format!("commit {} projects", selection.projects.len()),
        "push branches".to_string(),
        "open pull requests".to_string(),
    ];
    if args.land {
        steps.push("wait for checks and merge".to_string());
    } else if args.wait {
        steps.push("wait for checks".to_string());
    }
    format!(
        "ship {} as {}\n  - {}",
        selection.reference(),
        selection.record.branch,
        steps.join("\n  - ")
    )
}

fn finish(report: Report, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    }
    if report.error.is_some() {
        return Err(report::SilentFailure.into());
    }
    Ok(())
}

fn finish_error(mut report: Report, json: bool, error: anyhow::Error) -> Result<()> {
    report.error = Some(format!("{error:#}"));
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Err(report::SilentFailure.into());
    }
    Err(error)
}

impl Selection {
    fn reload(&mut self, registry: &Registry) {
        if let Some(record) = registry
            .workspaces
            .iter()
            .find(|record| record.id == self.record.id)
        {
            self.record = record.clone();
            self.projects = record.projects.clone();
        }
    }
}
