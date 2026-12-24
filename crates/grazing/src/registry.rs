use crate::report;
use anyhow::Result;

pub use grazing_domain::registry::{
    ProjectRecord, Registry, WorkspaceRecord, find, lock, now, save, upsert_projects,
};

pub fn ensure() -> Result<Registry> {
    let (registry, warnings) = grazing_domain::registry::ensure_with_warnings()?;
    for warning in warnings {
        report::warning(&warning);
    }
    Ok(registry)
}

pub fn reconcile(registry: &mut Registry) -> Result<bool> {
    let (changed, warnings) = grazing_domain::registry::reconcile_with_warnings(registry)?;
    for warning in warnings {
        report::warning(&warning);
    }
    Ok(changed)
}
