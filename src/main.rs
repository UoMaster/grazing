use clap::{CommandFactory, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "grazing",
    version,
    about = "A command-line tool written in Rust.",
    propagate_version = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    #[command(about = "Say hello (example subcommand — replace it with your own).")]
    Hello {
        #[arg(default_value = "world", help = "Who to greet.")]
        name: String,
    },
}

fn main() {
    match Cli::parse().command {
        Some(Command::Hello { name }) => println!("Hello, {name}! This is grazing."),
        None => {
            Cli::command().print_help().expect("failed to print help");
            println!();
        }
    }
}
