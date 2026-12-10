use crate::metadata;
use crate::util;
use crate::workspace;
use anyhow::{Context, Result, bail};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, clap::Args)]
pub struct InitArgs {
    #[arg(help = "Workspace ID, GROUP/NAME, name, or path; all workspaces if omitted")]
    pub target: Option<String>,
    #[arg(short = 'f', long, help = "Rewrite existing metadata")]
    pub force: bool,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Serialize)]
struct Output {
    workspaces: Vec<Row>,
}

#[derive(Serialize)]
struct Row {
    reference: String,
    id: String,
    path: String,
    status: String,
}

pub fn run(args: InitArgs) -> Result<()> {
    let root = util::workspace_root()?;
    let entries = workspace::discover(&root)?;
    if entries.is_empty() {
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&Output {
                    workspaces: Vec::new()
                })?
            );
        } else {
            println!("no workspaces found in {}", root.display());
        }
        return Ok(());
    }

    let selected = match args.target.as_deref() {
        Some(target) => select_target(entries, target)?,
        None => entries,
    };

    let mut rows = Vec::new();
    for entry in selected {
        let existing = match metadata::load(&entry.path) {
            Ok(value) => value,
            Err(_) if args.force => None,
            Err(error) => {
                return Err(error)
                    .with_context(|| format!("cannot initialize {}", entry.reference()));
            }
        };
        if let Some(metadata) = &existing
            && !args.force
        {
            rows.push(Row {
                reference: entry.reference(),
                id: metadata.id.clone(),
                path: entry.path.display().to_string(),
                status: "already initialized".to_string(),
            });
            continue;
        }
        let inferred = metadata::infer(&entry, existing.as_ref())?;
        metadata::save(&entry.path, &inferred)?;
        rows.push(Row {
            reference: entry.reference(),
            id: inferred.id,
            path: entry.path.display().to_string(),
            status: "initialized".to_string(),
        });
    }

    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&Output { workspaces: rows })?
        );
        return Ok(());
    }
    for row in &rows {
        println!("{} {} ({})", row.status, row.reference, row.id);
    }
    Ok(())
}

fn select_target(entries: Vec<workspace::Entry>, target: &str) -> Result<Vec<workspace::Entry>> {
    let path_like = target.starts_with('.')
        || target.starts_with('~')
        || target.contains('\\')
        || Path::new(target).is_absolute();
    if path_like {
        let path = util::ensure_absolute_dir(Path::new(target))?;
        let entry = entries
            .into_iter()
            .find(|entry| same_path(&entry.path, &path))
            .with_context(|| format!("workspace {} is not a grazing workspace", path.display()))?;
        return Ok(vec![entry]);
    }

    if let Some(entry) = entries.iter().find(|entry| entry.reference() == target) {
        return Ok(vec![entry.clone()]);
    }

    let mut by_id = Vec::new();
    for entry in &entries {
        if let Ok(id) = metadata::entry_id(entry)
            && id == target
        {
            by_id.push(entry.clone());
        }
    }
    if by_id.len() == 1 {
        return Ok(by_id);
    }
    if by_id.len() > 1 {
        bail!("workspace id {target} is ambiguous");
    }

    if target.contains('/') {
        bail!("workspace {target} does not exist");
    }

    let matching: Vec<workspace::Entry> = entries
        .into_iter()
        .filter(|entry| entry.name == target)
        .collect();
    match matching.len() {
        0 => bail!("workspace {target} does not exist"),
        1 => Ok(matching),
        _ => {
            let references = matching
                .iter()
                .map(|entry| entry.reference())
                .collect::<Vec<_>>()
                .join(", ");
            bail!("workspace name {target} is ambiguous; use GROUP/NAME ({references})")
        }
    }
}

fn same_path(left: &Path, right: &Path) -> bool {
    let left = std::fs::canonicalize(left).unwrap_or_else(|_| left.to_path_buf());
    let right = std::fs::canonicalize(right).unwrap_or_else(|_| right.to_path_buf());
    left == right
}
