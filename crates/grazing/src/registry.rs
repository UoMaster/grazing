use crate::report;
use anyhow::Result;

pub use grazing_domain::registry::{
    ProjectRecord, PullRequestRecord, Registry, WorkspaceRecord, find, lock, now, save,
    upsert_projects,
};

pub fn ensure() -> Result<Registry> {
    let (registry, warnings) = grazing_domain::registry::ensure_with_warnings()?;
    for warning in warnings {
        report::warning(&warning);
    }
    Ok(registry)
}

pub fn ensure_quiet() -> Result<Registry> {
    grazing_domain::registry::ensure_quiet()
}

pub fn reconcile(registry: &mut Registry) -> Result<bool> {
    let (changed, warnings) = grazing_domain::registry::reconcile_with_warnings(registry)?;
    for warning in warnings {
        report::warning(&warning);
    }
    Ok(changed)
}

pub fn reconcile_quiet(registry: &mut Registry) -> Result<bool> {
    grazing_domain::registry::reconcile_quiet(registry)
}
