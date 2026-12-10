use crate::details::{self, WorkspaceDetails};
use crate::registry::{self, Registry, WorkspaceRecord};
use crate::util;
use crate::workspace;
use anyhow::{Result, bail};
use dialoguer::{FuzzySelect, theme::ColorfulTheme};
use std::path::Path;

#[derive(Debug, clap::Args)]
pub struct ShowArgs {
    #[arg(
        help = "Workspace ID, GROUP/NAME, name, or path; inferred from the current directory when omitted"
    )]
    pub target: Option<String>,
}

pub fn run(target: Option<&str>, registry: &Registry, json: bool) -> Result<()> {
    let theme = ColorfulTheme::default();
    let record = resolve(target, registry, &theme)?;
    let details = details::build(record)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&details)?);
        return Ok(());
    }
    print_human(&details);
    Ok(())
}

pub(crate) fn resolve<'a>(
    target: Option<&str>,
    registry: &'a Registry,
    theme: &ColorfulTheme,
) -> Result<&'a WorkspaceRecord> {
    if let Some(target) = target {
        let matches = registry::find(registry, target)?;
        return select_one(matches, target, theme);
    }

    if let Some(path) = workspace::from_cwd()? {
        let matches = registry::find(registry, &path.to_string_lossy())?;
        if let Some(record) = matches.into_iter().next() {
            return Ok(record);
        }
        bail!("the current directory is not inside a registered workspace");
    }

    if !util::is_interactive() {
        bail!("missing workspace; pass an ID or GROUP/NAME");
    }
    if registry.workspaces.is_empty() {
        bail!("no workspaces found; run grazing create first");
    }
    let labels: Vec<String> = registry
        .workspaces
        .iter()
        .map(|record| {
            format!(
                "{}  ({} project{})",
                record.reference(),
                record.projects.len(),
                if record.projects.len() == 1 { "" } else { "s" }
            )
        })
        .collect();
    let index = FuzzySelect::with_theme(theme)
        .with_prompt("Workspace")
        .items(&labels)
        .default(0)
        .interact()?;
    Ok(&registry.workspaces[index])
}

fn select_one<'a>(
    matches: Vec<&'a WorkspaceRecord>,
    target: &str,
    theme: &ColorfulTheme,
) -> Result<&'a WorkspaceRecord> {
    match matches.len() {
        0 => bail!("workspace {target} does not exist"),
        1 => Ok(matches[0]),
        _ => {
            if !util::is_interactive() {
                let references = matches
                    .iter()
                    .map(|record| record.reference())
                    .collect::<Vec<_>>()
                    .join(", ");
                bail!("workspace name {target} is ambiguous; use GROUP/NAME ({references})");
            }
            let labels: Vec<String> = matches.iter().map(|record| record.reference()).collect();
            let index = FuzzySelect::with_theme(theme)
                .with_prompt("Workspace")
                .items(&labels)
                .default(0)
                .interact()?;
            Ok(matches[index])
        }
    }
}

fn print_human(details: &WorkspaceDetails) {
    println!("workspace  {}", details.reference);
    println!("id         {}", details.id);
    println!("branch     {}", details.branch);
    if let Some(intent) = &details.intent {
        println!("intent     {intent}");
    }
    println!(
        "source     {}",
        util::display_path(Path::new(&details.source))
    );
    println!(
        "path       {}",
        util::display_path(Path::new(&details.path))
    );
    println!(
        "agents     {}",
        if details.agents { "present" } else { "absent" }
    );
    println!();

    let name_width = details
        .projects
        .iter()
        .map(|project| project.name.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let base_width = details
        .projects
        .iter()
        .map(|project| project.base_label().chars().count())
        .chain(std::iter::once("BASE".len()))
        .max()
        .unwrap_or(0);
    let branch_width = details
        .projects
        .iter()
        .map(|project| project.branch_label().chars().count())
        .chain(std::iter::once("BRANCH".len()))
        .max()
        .unwrap_or(0);
    let status_width = details
        .projects
        .iter()
        .map(|project| project.status_label().chars().count())
        .chain(std::iter::once("STATUS".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<base_width$}  {:<branch_width$}  {:<status_width$}  WORKTREE",
        "PROJECT", "BASE", "BRANCH", "STATUS"
    );
    for project in &details.projects {
        println!(
            "{:<name_width$}  {:<base_width$}  {:<branch_width$}  {:<status_width$}  {}",
            project.name,
            project.base_label(),
            project.branch_label(),
            project.status_label(),
            util::display_path(Path::new(&project.worktree))
        );
    }
}
