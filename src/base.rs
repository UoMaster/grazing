use crate::git;
use crate::project::Project;
use crate::util;
use anyhow::{Context, Result, bail};
use dialoguer::{FuzzySelect, theme::ColorfulTheme};
use std::collections::HashMap;

pub struct BaseArgs {
    pub default: Option<String>,
    pub per_project: HashMap<String, String>,
}

pub fn parse_bases(values: &[String]) -> Result<BaseArgs> {
    let mut parsed = BaseArgs {
        default: None,
        per_project: HashMap::new(),
    };
    for value in values {
        let value = value.trim();
        if value.is_empty() {
            bail!("--base cannot be empty");
        }
        match value.split_once('=') {
            Some((project, branch)) => {
                let project = project.trim();
                let branch = branch.trim();
                if project.is_empty() || branch.is_empty() {
                    bail!("invalid --base value {value:?}; expected [PROJECT=]BRANCH");
                }
                if parsed
                    .per_project
                    .insert(project.to_string(), branch.to_string())
                    .is_some()
                {
                    bail!("duplicate --base for project {project}");
                }
            }
            None => {
                if parsed.default.replace(value.to_string()).is_some() {
                    bail!("global --base given more than once");
                }
            }
        }
    }
    Ok(parsed)
}

pub fn resolve_bases(
    projects: &[Project],
    bases: &BaseArgs,
    reserved_branch: &str,
    theme: &ColorfulTheme,
) -> Result<HashMap<String, String>> {
    let interactive = util::is_interactive();
    let mut branch_lists = HashMap::new();
    for project in projects {
        branch_lists.insert(project.name.clone(), git::branches(&project.path)?);
    }

    let conflicts: Vec<&str> = projects
        .iter()
        .filter(|project| {
            branch_lists[&project.name]
                .iter()
                .any(|branch| branch == reserved_branch)
        })
        .map(|project| project.name.as_str())
        .collect();
    if !conflicts.is_empty() {
        bail!(
            "branch {reserved_branch} already exists in {}",
            conflicts.join(", ")
        );
    }

    let mut resolved = HashMap::new();
    for project in projects {
        let branches = &branch_lists[&project.name];
        let explicit = bases
            .per_project
            .get(&project.name)
            .or(bases.default.as_ref());
        if let Some(base) = explicit {
            ensure_branch(&project.name, base, branches)?;
            resolved.insert(project.name.clone(), base.clone());
        } else if !interactive {
            let base = project.branch.clone().with_context(|| {
                format!(
                    "cannot determine a base branch for {}; pass --base",
                    project.name
                )
            })?;
            ensure_branch(&project.name, &base, branches)?;
            resolved.insert(project.name.clone(), base);
        }
    }

    if interactive {
        for project in projects {
            if resolved.contains_key(&project.name) {
                continue;
            }
            let branches = &branch_lists[&project.name];
            if branches.is_empty() {
                bail!("{} has no branches", project.name);
            }
            let ordered = ordered_branches(branches, project.branch.as_deref());
            let labels: Vec<String> = ordered
                .iter()
                .map(|branch| {
                    if project.branch.as_deref() == Some(branch.as_str()) {
                        format!("* {branch}")
                    } else {
                        format!("  {branch}")
                    }
                })
                .collect();
            let index = FuzzySelect::with_theme(theme)
                .with_prompt(format!("{} · base branch", project.name))
                .items(&labels)
                .default(0)
                .interact()?;
            resolved.insert(project.name.clone(), ordered[index].clone());
        }
    }

    Ok(resolved)
}

fn ensure_branch(project: &str, base: &str, branches: &[String]) -> Result<()> {
    if branches.iter().any(|branch| branch == base) {
        return Ok(());
    }
    let available = if branches.is_empty() {
        "no branches found".to_string()
    } else {
        format!("available branches: {}", branches.join(", "))
    };
    bail!("branch {base} does not exist in {project}; {available}")
}

fn ordered_branches(branches: &[String], current: Option<&str>) -> Vec<String> {
    let mut ordered = branches.to_vec();
    if let Some(current) = current
        && let Some(index) = ordered.iter().position(|branch| branch == current)
    {
        let branch = ordered.remove(index);
        ordered.insert(0, branch);
    }
    ordered
}
