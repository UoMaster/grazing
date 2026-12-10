use crate::registry::{self, Registry};
use crate::show;
use crate::util;
use anyhow::{Result, anyhow, bail};
use dialoguer::theme::ColorfulTheme;
use serde::Serialize;

#[derive(Debug, clap::Args)]
pub struct PathArgs {
    #[arg(
        help = "Workspace ID, GROUP/NAME, name, or path; inferred from the current directory when omitted"
    )]
    pub target: Option<String>,
    #[arg(
        short = 'p',
        long = "project",
        value_name = "NAME",
        help = "Print the project worktree instead of the workspace root"
    )]
    pub project: Option<String>,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Serialize)]
struct Output {
    workspace: String,
    id: String,
    project: Option<String>,
    path: String,
    present: bool,
}

pub fn run(args: PathArgs, registry: &mut Registry) -> Result<()> {
    let theme = ColorfulTheme::default();
    registry::reconcile(registry)?;
    let record = show::resolve(args.target.as_deref(), registry, &theme)?;
    let (project, path) = match args.project.as_deref() {
        Some(name) => {
            let project = record
                .projects
                .iter()
                .find(|project| project.name == name)
                .ok_or_else(|| {
                    anyhow!(
                        "project {name} is not in workspace {}; available projects: {}",
                        record.reference(),
                        record
                            .projects
                            .iter()
                            .map(|project| project.name.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                })?;
            (Some(project.name.clone()), project.worktree.clone())
        }
        None => (None, record.path.clone()),
    };
    let present = path.is_dir();
    if args.json {
        let output = Output {
            workspace: record.reference(),
            id: record.id.clone(),
            project,
            path: path.display().to_string(),
            present,
        };
        println!("{}", serde_json::to_string_pretty(&output)?);
        return Ok(());
    }
    if !present {
        bail!("{} is missing from disk", util::display_path(&path));
    }
    println!("{}", path.display());
    Ok(())
}
