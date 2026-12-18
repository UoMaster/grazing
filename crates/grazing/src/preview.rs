use crate::branch;
use crate::create;
use crate::git;
use crate::project;
use crate::registry::{self, Registry};
use crate::util;
use crate::workspace;
use anyhow::{Context, Result, bail};
use grazing_schema::{BuildConflict, BuildPreview, BuildPreviewProject};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub struct Request<'a> {
    pub mode: &'a str,
    pub directory: &'a Path,
    pub workspace: Option<&'a str>,
    pub name: Option<&'a str>,
    pub intent: Option<&'a str>,
    pub projects: &'a [(String, String)],
}

pub fn build(request: &Request<'_>) -> Result<BuildPreview> {
    match request.mode {
        "create" => create_preview(request),
        "add" => add_preview(request),
        other => bail!("unknown build mode {other}"),
    }
}

fn create_preview(request: &Request<'_>) -> Result<BuildPreview> {
    let parent = util::ensure_absolute_dir(&util::simplify_path(request.directory))?;
    let name = request
        .name
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .context("missing workspace name")?
        .to_string();
    branch::validate(&name)?;
    let group = create::workspace_group(&parent)?;
    let workspace_root = util::workspace_root()?;
    let group_path = workspace_root.join(&group);
    let path = group_path.join(&name);
    let reference = format!("{group}/{name}");
    let id = workspace::id(&reference);
    let mut conflicts = Vec::new();
    if path.exists() {
        conflicts.push(conflict(
            "workspace_exists",
            None,
            None,
            Some(&path),
            format!("workspace directory already exists: {}", path.display()),
        ));
    } else if group_path.is_dir() && workspace::is_workspace(&group_path).unwrap_or(false) {
        conflicts.push(conflict(
            "group_is_workspace",
            None,
            None,
            Some(&group_path),
            format!(
                "cannot use {} as the workspace group because it is an existing workspace",
                group_path.display()
            ),
        ));
    }
    if let Some(registry) = read_registry()
        && registry.workspaces.iter().any(|record| record.id == id)
    {
        conflicts.push(conflict(
            "workspace_id_exists",
            None,
            None,
            Some(&path),
            format!("workspace id {id} already exists; choose another workspace name"),
        ));
    }
    let scanned = project::scan(&parent)?;
    let available = scanned
        .iter()
        .map(|project| (project.name.clone(), project.clone()))
        .collect::<HashMap<_, _>>();
    let agents = create::find_agents_file(&parent)?;
    let mut projects = Vec::new();
    for (project_name, base) in request.projects {
        let Some(project) = available.get(project_name) else {
            conflicts.push(conflict(
                "project_missing",
                Some(project_name),
                None,
                None,
                format!("{project_name} is not a Git project in this directory"),
            ));
            continue;
        };
        if !project.has_commits {
            conflicts.push(conflict(
                "no_commits",
                Some(project_name),
                None,
                None,
                format!("project {project_name} has no commits; make an initial commit first"),
            ));
        }
        let branch_exists = git::branch_exists(&project.path, &name);
        if branch_exists {
            conflicts.push(conflict(
                "branch_exists",
                Some(project_name),
                Some(&name),
                None,
                format!("branch {name} already exists in {project_name}"),
            ));
        }
        check_base(project_name, base, &project.path, &mut conflicts);
        let dest = path.join(project_name);
        if dest.exists() {
            conflicts.push(conflict(
                "dest_exists",
                Some(project_name),
                None,
                Some(&dest),
                format!("{} already exists", dest.display()),
            ));
        }
        projects.push(BuildPreviewProject {
            name: project_name.clone(),
            base: base.clone(),
            branch: name.clone(),
            worktree: dest.display().to_string(),
            branch_exists,
        });
    }
    Ok(BuildPreview {
        workspace: reference,
        id,
        path: path.display().to_string(),
        branch: name,
        intent: request
            .intent
            .map(str::trim)
            .filter(|intent| !intent.is_empty())
            .map(str::to_string),
        agents: agents.map(|path| path.display().to_string()),
        projects,
        conflicts,
    })
}

fn add_preview(request: &Request<'_>) -> Result<BuildPreview> {
    let target = request
        .workspace
        .map(str::trim)
        .filter(|target| !target.is_empty())
        .context("missing workspace")?;
    let registry = read_registry().context("no workspaces found; run grazing create first")?;
    let matches = registry::find(&registry, target)?;
    let record = match matches.len() {
        0 => bail!("workspace {target} does not exist"),
        1 => matches[0].clone(),
        _ => bail!("workspace name {target} is ambiguous; use GROUP/NAME"),
    };
    let directory = util::ensure_absolute_dir(&util::simplify_path(request.directory))?;
    let scanned = project::scan(&directory)?;
    let available = scanned
        .into_iter()
        .map(|project| (project.name.clone(), project))
        .collect::<HashMap<_, _>>();
    let mut conflicts = Vec::new();
    let mut projects = Vec::new();
    for (project_name, base) in request.projects {
        if record
            .projects
            .iter()
            .any(|project| &project.name == project_name)
        {
            conflicts.push(conflict(
                "project_in_workspace",
                Some(project_name),
                None,
                None,
                format!("project {project_name} is already in the workspace"),
            ));
            continue;
        }
        let Some(project) = available.get(project_name) else {
            conflicts.push(conflict(
                "project_missing",
                Some(project_name),
                None,
                None,
                format!("{project_name} is not a Git project in this directory"),
            ));
            continue;
        };
        if !project.has_commits {
            conflicts.push(conflict(
                "no_commits",
                Some(project_name),
                None,
                None,
                format!("project {project_name} has no commits; make an initial commit first"),
            ));
        }
        let branch_exists = git::branch_exists(&project.path, &record.branch);
        if branch_exists {
            conflicts.push(conflict(
                "branch_exists",
                Some(project_name),
                Some(&record.branch),
                None,
                format!("branch {} already exists in {project_name}", record.branch),
            ));
        }
        check_base(project_name, base, &project.path, &mut conflicts);
        let dest = record.path.join(project_name);
        if dest.exists() {
            conflicts.push(conflict(
                "dest_exists",
                Some(project_name),
                None,
                Some(&dest),
                format!("{} already exists", dest.display()),
            ));
        }
        projects.push(BuildPreviewProject {
            name: project_name.clone(),
            base: base.clone(),
            branch: record.branch.clone(),
            worktree: dest.display().to_string(),
            branch_exists,
        });
    }
    Ok(BuildPreview {
        workspace: record.reference(),
        id: record.id.clone(),
        path: record.path.display().to_string(),
        branch: record.branch.clone(),
        intent: record
            .intent
            .clone()
            .filter(|intent| !intent.trim().is_empty()),
        agents: None,
        projects,
        conflicts,
    })
}

fn check_base(project: &str, base: &str, path: &Path, conflicts: &mut Vec<BuildConflict>) {
    let ok = git::branches(path)
        .map(|branches| branches.iter().any(|branch| branch == base))
        .unwrap_or(false);
    if !ok {
        conflicts.push(conflict(
            "base_missing",
            Some(project),
            Some(base),
            None,
            format!("branch {base} does not exist in {project}"),
        ));
    }
}

fn conflict(
    code: &str,
    project: Option<&str>,
    branch: Option<&str>,
    path: Option<&Path>,
    message: String,
) -> BuildConflict {
    BuildConflict {
        code: code.to_string(),
        project: project.map(str::to_string),
        branch: branch.map(str::to_string),
        path: path.map(|path| path.display().to_string()),
        message,
    }
}

fn read_registry() -> Option<Registry> {
    let path = util::registry_path().ok()?;
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}
