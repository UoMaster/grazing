use crate::project::{self, Project};
use crate::util;
use anyhow::Result;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, clap::Args)]
pub struct DoctorArgs {
    #[arg(
        long,
        value_name = "DIR",
        default_value = ".",
        help = "Directory to inspect"
    )]
    pub dir: PathBuf,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Serialize)]
struct Output<'a> {
    directory: &'a Path,
    projects: &'a [Project],
}

pub fn run(args: DoctorArgs) -> Result<()> {
    let directory = util::ensure_absolute_dir(&args.dir)?;
    let projects = project::scan(&directory)?;
    if args.json {
        let output = Output {
            directory: &directory,
            projects: &projects,
        };
        println!("{}", serde_json::to_string_pretty(&output)?);
        return Ok(());
    }
    print_human(&directory, &projects);
    Ok(())
}

fn print_human(directory: &Path, projects: &[Project]) {
    println!("directory  {}", directory.display());
    if projects.is_empty() {
        println!("no Git projects found");
        return;
    }
    println!();
    let name_width = projects
        .iter()
        .map(|project| project.name.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let branch_width = projects
        .iter()
        .map(|project| project.branch_label().chars().count())
        .chain(std::iter::once("BRANCH".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<branch_width$}  STATUS",
        "PROJECT", "BRANCH"
    );
    for project in projects {
        println!(
            "{:<name_width$}  {:<branch_width$}  {}",
            project.name,
            project.branch_label(),
            project.status_label()
        );
    }
    println!();
    println!(
        "{} Git {}",
        projects.len(),
        if projects.len() == 1 {
            "project"
        } else {
            "projects"
        }
    );
}
