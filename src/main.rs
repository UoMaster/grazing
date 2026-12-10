mod add;
mod base;
mod create;
mod doctor;
mod git;
mod init;
mod metadata;
mod project;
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
    after_help = "Examples:\n  grazing doctor\n  grazing doctor --json\n  grazing create uo-work-tree --project A --project C --base A=main --base C=release\n  grazing add --workspace apps/uo-work-tree --project B --base dev\n  grazing init\n  grazing ws\n  grazing ws ls --json"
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
    #[command(about = "Initialize workspace metadata for existing workspaces")]
    Init(init::InitArgs),
    #[command(
        about = "Inspect workspaces under ~/.grazing/workspace",
        alias = "workspace"
    )]
    Ws(ws::WsArgs),
}

fn main() -> ExitCode {
    match Cli::parse() {
        Cli {
            command: Command::Doctor(args),
        } => finish(doctor::run(args)),
        Cli {
            command: Command::Create(args),
        } => finish(create::run(args)),
        Cli {
            command: Command::Add(args),
        } => finish(add::run(args)),
        Cli {
            command: Command::Init(args),
        } => finish(init::run(args)),
        Cli {
            command: Command::Ws(args),
        } => finish(ws::run(args)),
    }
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
