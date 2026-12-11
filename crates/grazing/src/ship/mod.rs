use crate::registry::{ProjectRecord, Registry, WorkspaceRecord};
use crate::show;
use crate::util;
use anyhow::{Result, bail};
use dialoguer::{Confirm, theme::ColorfulTheme};
use grazing_domain::ship::select_projects;

pub use grazing_domain::ship::{
    ensure_worktree, nothing_to_ship, parallel_map, pr_base, push_remote,
};

pub mod checks;
pub mod commit;
pub mod git;
pub mod land;
pub mod pr;
pub mod push;
pub mod run;

pub struct Selection {
    pub record: WorkspaceRecord,
    pub projects: Vec<ProjectRecord>,
}

impl Selection {
    pub fn resolve(
        workspace: Option<&str>,
        requested: &[String],
        registry: &Registry,
    ) -> Result<Self> {
        let theme = ColorfulTheme::default();
        let record = show::resolve(workspace, registry, &theme)?.clone();
        let projects = select_projects(&record, requested)?;
        if projects.is_empty() {
            bail!("workspace {} has no projects", record.reference());
        }
        Ok(Self { record, projects })
    }

    pub fn reference(&self) -> String {
        self.record.reference()
    }
}

pub fn ensure_gh(selection: &Selection) -> Result<()> {
    grazing_domain::ship::ensure_gh(&selection.projects)
}

pub fn confirm(prompt: &str, yes: bool) -> Result<bool> {
    if yes {
        return Ok(true);
    }
    if !util::is_interactive() {
        bail!("refusing to continue without --yes in a non-interactive session");
    }
    Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .default(false)
        .interact()
        .map_err(Into::into)
}
