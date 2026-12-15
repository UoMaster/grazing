mod add;
mod agents;
mod api;
mod base;
mod branch;
mod clipboard;
mod core_data;
mod create;
mod deepseek;
mod details;
mod diff;
mod doctor;
mod exec;
mod forge;
mod git;
mod input;
mod model;
mod name;
mod path;
mod picker;
mod project;
mod projects;
mod registry;
mod removal;
mod remove;
mod report;
mod serve;
mod service;
mod ship;
mod show;
mod status;
mod sync;
mod upgrade;
mod usage;
mod util;
mod workspace;
mod worktree;
mod ws;

use clap::{CommandFactory, Parser, Subcommand, error::ErrorKind};
use std::io::Write;
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(
    name = "grazing",
    version,
    about = "Multi-project Git worktree workspaces",
    propagate_version = true,
    after_help = "Run `grazing` with no command for the interactive dashboard.\n\nExamples:\n  grazing\n  grazing doctor\n  grazing doctor --json\n  grazing serve\n  grazing service status\n  grazing upgrade\n  grazing model login\n  grazing create --describe \"add passkey login\" --project web --project api\n  grazing create uo-work-tree --project A --project C --base A=main --base C=release\n  grazing status\n  grazing status --fetch --json\n  grazing usage\n  grazing usage --json\n  grazing diff --stat\n  grazing path apps/uo-work-tree\n  grazing exec -- cargo test\n  grazing exec -p api -p web --jobs 4 -- npm run lint\n  grazing sync\n  grazing sync --dry-run\n  grazing sync --continue\n  grazing commit -a -m \"feat: add passkey login\"\n  grazing push\n  grazing pr --draft --label feature\n  grazing checks --wait\n  grazing land --yes\n  grazing ship -a -m \"feat: add passkey login\" --yes\n  grazing add --workspace apps/uo-work-tree --project B --base dev\n  grazing remove --workspace apps/uo-work-tree --project B --yes\n  grazing projects api\n  grazing ws\n  grazing ws show apps/uo-work-tree\n  grazing ws rm apps/uo-work-tree --yes\n  grazing ws ls --json"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    #[command(about = "Inspect the Git projects in a directory")]
    Doctor(doctor::DoctorArgs),
    #[command(about = "Create a workspace with worktrees of selected projects")]
    Create(create::CreateArgs),
    #[command(about = "Show the status of every project in a workspace")]
    Status(status::StatusArgs),
    #[command(about = "Show runtime memory and workspace disk usage")]
    Usage(usage::UsageArgs),
    #[command(about = "Show changes across the projects in a workspace")]
    Diff(diff::DiffArgs),
    #[command(about = "Run a command in every project of a workspace")]
    Exec(exec::ExecArgs),
    #[command(about = "Sync workspace branches with their recorded base branches")]
    Sync(sync::SyncArgs),
    #[command(about = "Commit changes across the workspace")]
    Commit(ship::commit::CommitArgs),
    #[command(about = "Push workspace branches to their remotes")]
    Push(ship::push::PushArgs),
    #[command(about = "Open pull requests for the workspace")]
    Pr(ship::pr::PrArgs),
    #[command(about = "Inspect pull request checks and merge readiness")]
    Checks(ship::checks::ChecksArgs),
    #[command(about = "Merge workspace pull requests")]
    Land(ship::land::LandArgs),
    #[command(about = "Commit, push, and open pull requests in one flow")]
    Ship(ship::run::ShipArgs),
    #[command(about = "Print a workspace or project path")]
    Path(path::PathArgs),
    #[command(about = "Configure the model used for AI branch names")]
    Model(model::ModelArgs),
    #[command(about = "Start the local core service")]
    Serve(serve::ServeArgs),
    #[command(about = "Manage the local core service")]
    Service(service::ServiceArgs),
    #[command(about = "Upgrade grazing to the latest GitHub release")]
    Upgrade(upgrade::UpgradeArgs),
    #[command(hide = true, about = "Internal JSON bridge for the core service")]
    Api(api::ApiArgs),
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

#[cfg(windows)]
fn enable_utf8_console() {
    unsafe {
        windows_sys::Win32::System::Console::SetConsoleOutputCP(65001);
        windows_sys::Win32::System::Console::SetConsoleCP(65001);
    }
}

#[cfg(not(windows))]
fn enable_utf8_console() {}

fn main() -> ExitCode {
    enable_utf8_console();
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => match error.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                let _ = error.print();
                return ExitCode::SUCCESS;
            }
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => {
                let _ = error.print();
                return ExitCode::from(2);
            }
            kind => {
                report::usage(clap_title(kind), &clap_message(&error));
                return ExitCode::FAILURE;
            }
        },
    };
    let result = match cli.command {
        None => {
            if !util::is_interactive() {
                let mut command = Cli::command();
                let mut stderr = std::io::stderr();
                let _ = command.write_help(&mut stderr);
                let _ = writeln!(stderr);
                let _ = writeln!(
                    stderr,
                    "Run grazing in a terminal for the interactive dashboard, or pass a command."
                );
                return ExitCode::from(2);
            }
            grazing_tui::run()
        }
        Some(Command::Model(args)) => model::run(args),
        Some(Command::Serve(args)) => serve::run(args),
        Some(Command::Service(args)) => service::run(args),
        Some(Command::Upgrade(args)) => upgrade::run(args),
        Some(Command::Api(args)) => api::run(args),
        Some(Command::Doctor(args)) => with_registry(|_| doctor::run(args)),
        Some(Command::Create(args)) => with_registry(|registry| create::run(args, registry)),
        Some(Command::Status(args)) => with_registry(|registry| status::run(args, registry)),
        Some(Command::Usage(args)) => with_registry(|registry| usage::run(args, registry)),
        Some(Command::Diff(args)) => with_registry(|registry| diff::run(args, registry)),
        Some(Command::Exec(args)) => with_registry(|registry| exec::run(args, registry)),
        Some(Command::Sync(args)) => with_registry(|registry| sync::run(args, registry)),
        Some(Command::Commit(args)) => with_registry(|registry| ship::commit::run(args, registry)),
        Some(Command::Push(args)) => with_registry(|registry| ship::push::run(args, registry)),
        Some(Command::Pr(args)) => with_registry(|registry| ship::pr::run(args, registry)),
        Some(Command::Checks(args)) => with_registry(|registry| ship::checks::run(args, registry)),
        Some(Command::Land(args)) => with_registry(|registry| ship::land::run(args, registry)),
        Some(Command::Ship(args)) => with_registry(|registry| ship::run::run(args, registry)),
        Some(Command::Path(args)) => with_registry(|registry| path::run(args, registry)),
        Some(Command::Add(args)) => with_registry(|registry| add::run(args, registry)),
        Some(Command::Remove(args)) => with_registry(|registry| remove::project(args, registry)),
        Some(Command::Projects(args)) => with_registry(|registry| projects::run(args, registry)),
        Some(Command::Ws(args)) => with_registry(|registry| ws::run(args, registry)),
    };
    finish(result)
}

fn with_registry(
    action: impl FnOnce(&mut registry::Registry) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let _lock = registry::lock()?;
    let mut registry = registry::ensure()?;
    action(&mut registry)
}

fn clap_title(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::UnknownArgument => "Unknown option",
        ErrorKind::InvalidSubcommand => "Unknown command",
        ErrorKind::MissingRequiredArgument | ErrorKind::MissingSubcommand => "Missing argument",
        ErrorKind::InvalidValue | ErrorKind::ValueValidation | ErrorKind::WrongNumberOfValues => {
            "Invalid value"
        }
        ErrorKind::TooManyValues
        | ErrorKind::TooFewValues
        | ErrorKind::NoEquals
        | ErrorKind::ArgumentConflict => "Invalid arguments",
        _ => "Invalid command line",
    }
}

fn clap_message(error: &clap::Error) -> String {
    let text = console::strip_ansi_codes(&error.to_string()).to_string();
    let mut lines = text.lines().collect::<Vec<_>>();
    if let Some(first) = lines.first_mut()
        && let Some(rest) = first.strip_prefix("error: ")
    {
        *first = rest;
    }
    while lines
        .last()
        .is_some_and(|line| line.trim().is_empty() || line.starts_with("For more information"))
    {
        lines.pop();
    }
    lines.join("\n")
}

fn finish(result: anyhow::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            report::error(&error);
            ExitCode::FAILURE
        }
    }
}
