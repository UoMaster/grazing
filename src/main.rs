mod add;
mod base;
mod create;
mod details;
mod doctor;
mod git;
mod picker;
mod project;
mod projects;
mod registry;
mod removal;
mod remove;
mod show;
mod util;
mod workspace;
mod worktree;
mod ws;

use clap::{Parser, Subcommand};
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(
    name = "grazing",
    version,
    about = "Multi-project Git worktree workspaces",
    propagate_version = true,
    after_help = "Examples:\n  grazing doctor\n  grazing doctor --json\n  grazing create uo-work-tree --project A --project C --base A=main --base C=release\n  grazing add --workspace apps/uo-work-tree --project B --base dev\n  grazing remove --workspace apps/uo-work-tree --project B --yes\n  grazing projects api\n  grazing ws\n  grazing ws show apps/uo-work-tree\n  grazing ws rm apps/uo-work-tree --yes\n  grazing ws ls --json"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    #[command(about = "Inspect the Git projects in a directory")]
    Doctor(doctor::DoctorArgs),
    #[command(about = "Create a workspace with worktrees of selected projects")]
    Create(create::CreateArgs),
    #[command(about = "Add projects to an existing workspace")]
    Add(add::AddArgs),
    #[command(about = "Remove a project from a workspace")]
    Remove(remove::RemoveProjectArgs),
    #[command(about = "Inspect projects across all workspaces")]
    Projects(projects::ProjectsArgs),
    #[command(
        about = "Inspect workspaces under ~/.grazing/workspace",
        alias = "workspace"
    )]
    Ws(ws::WsArgs),
}

fn main() -> ExitCode {
    let Cli { command } = Cli::parse();
    let result = registry::ensure().and_then(|mut registry| match command {
        Command::Doctor(args) => doctor::run(args),
        Command::Create(args) => create::run(args, &mut registry),
        Command::Add(args) => add::run(args, &mut registry),
        Command::Remove(args) => remove::project(args, &mut registry),
        Command::Projects(args) => projects::run(args, &mut registry),
        Command::Ws(args) => ws::run(args, &mut registry),
    });
    finish(result)
}

fn finish(result: anyhow::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
