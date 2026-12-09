mod create;
mod doctor;
mod git;
mod project;
mod util;

use clap::{Parser, Subcommand};
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(
    name = "grazing",
    version,
    about = "Multi-project Git worktree workspaces",
    propagate_version = true,
    after_help = "Examples:\n  grazing doctor\n  grazing doctor --json\n  grazing create uo-work-tree --project A --project C --base A=main --base C=release"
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
}

fn main() -> ExitCode {
    match Cli::parse() {
        Cli {
            command: Command::Doctor(args),
        } => finish(doctor::run(args)),
        Cli {
            command: Command::Create(args),
        } => finish(create::run(args)),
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
