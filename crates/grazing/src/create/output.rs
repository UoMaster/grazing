use super::*;
use serde::Serialize;

#[derive(Serialize)]
struct JsonOutput {
    workspace: String,
    id: String,
    intent: Option<String>,
    agents: Option<String>,
    projects: Vec<JsonProject>,
}

#[derive(Serialize)]
pub(super) struct JsonProject {
    name: String,
    path: String,
    base: String,
    branch: String,
}

pub(super) fn print_plan(
    workspace: &Path,
    id: &str,
    intent: Option<&str>,
    agents: Option<&Path>,
    entries: &[Spec],
) {
    println!("workspace  {}", util::display_path(workspace));
    println!("id         {id}");
    if let Some(intent) = intent {
        println!("intent     {intent}");
    }
    match agents {
        Some(agents) => println!("agents     copy {}", util::display_path(agents)),
        None => println!("agents     none"),
    }
    if let Some(entry) = entries.first() {
        println!("branch     {}", entry.branch);
    }
    println!();
    let name_width = entries
        .iter()
        .map(|entry| entry.name.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let base_width = entries
        .iter()
        .map(|entry| entry.base.chars().count())
        .chain(std::iter::once("BASE".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<name_width$}  {:<base_width$}  WORKTREE",
        "PROJECT", "BASE"
    );
    for entry in entries {
        println!(
            "{:<name_width$}  {:<base_width$}  {}",
            entry.name,
            entry.base,
            util::display_path(&entry.dest)
        );
    }
}

pub(super) fn print_success(
    workspace: &Path,
    id: &str,
    intent: Option<&str>,
    agents: Option<&Path>,
    entries: &[Spec],
) {
    println!("created {}", util::display_path(workspace));
    println!("  id {id}");
    if let Some(intent) = intent {
        println!("  intent {intent}");
    }
    match agents {
        Some(agents) => println!("  AGENTS.md copied from {}", util::display_path(agents)),
        None => println!("  AGENTS.md not copied"),
    }
    for entry in entries {
        println!(
            "  {}  branch {} from {}  -> {}",
            entry.name,
            entry.branch,
            entry.base,
            util::display_path(&entry.dest)
        );
    }
}

pub(super) fn print_json(
    workspace: &Path,
    id: &str,
    intent: Option<&str>,
    agents: Option<&Path>,
    entries: &[Spec],
) -> Result<()> {
    let output = JsonOutput {
        workspace: workspace.display().to_string(),
        id: id.to_string(),
        intent: intent.map(str::to_string),
        agents: agents.map(|path| path.display().to_string()),
        projects: entries
            .iter()
            .map(|entry| JsonProject {
                name: entry.name.clone(),
                path: entry.dest.display().to_string(),
                base: entry.base.clone(),
                branch: entry.branch.clone(),
            })
            .collect(),
    };
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
