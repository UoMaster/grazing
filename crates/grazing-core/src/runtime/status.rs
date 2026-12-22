use crate::runtime::contract::{ContractState, RuntimeContract};
use crate::runtime::store::StoredProject;
use grazing_schema::{
    RuntimePhase, RuntimeProjectStatus, RuntimeServiceStatus, RuntimeWorkspaceParams,
};
use std::collections::{BTreeMap, HashSet};

pub fn build_status(
    source: &str,
    contract: &ContractState,
    stored: &StoredProject,
    workspace_ids: &[String],
) -> RuntimeProjectStatus {
    let name = std::path::Path::new(source)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| source.to_string());
    match contract {
        ContractState::Ready(contract) => {
            configured_status(source, name, contract, stored, workspace_ids)
        }
        ContractState::Invalid(error) => RuntimeProjectStatus {
            source: source.to_string(),
            name,
            workspace_ids: sorted_ids(workspace_ids, None, None),
            configured: false,
            config_error: Some(error.clone()),
            phase: RuntimePhase::Unconfigured,
            active: None,
            pending: None,
            params: Vec::new(),
            services: Vec::new(),
            verify: None,
            switched_at: None,
            last_error: None,
            workspaces: Vec::new(),
        },
        ContractState::Missing => RuntimeProjectStatus {
            source: source.to_string(),
            name,
            workspace_ids: sorted_ids(workspace_ids, None, None),
            configured: false,
            config_error: None,
            phase: RuntimePhase::Unconfigured,
            active: None,
            pending: None,
            params: Vec::new(),
            services: Vec::new(),
            verify: None,
            switched_at: None,
            last_error: None,
            workspaces: Vec::new(),
        },
    }
}

fn configured_status(
    source: &str,
    name: String,
    contract: &RuntimeContract,
    stored: &StoredProject,
    workspace_ids: &[String],
) -> RuntimeProjectStatus {
    let active_id = stored
        .active
        .as_ref()
        .map(|active| active.workspace_id.as_str());
    let pending_id = stored
        .pending
        .as_ref()
        .map(|pending| pending.workspace_id.as_str());
    let ids = sorted_ids(workspace_ids, active_id, pending_id);
    let services = merge_services(contract, stored, stored.active.is_some());
    let workspaces = ids
        .iter()
        .map(|id| RuntimeWorkspaceParams {
            workspace_id: id.clone(),
            params: resolve_params(contract, stored.workspaces.get(id)),
        })
        .collect();
    RuntimeProjectStatus {
        source: source.to_string(),
        name,
        workspace_ids: ids,
        configured: true,
        config_error: None,
        phase: stored.phase,
        active: stored.active.as_ref().map(|active| active.to_wire()),
        pending: stored.pending.clone(),
        params: contract.params.clone(),
        services,
        verify: stored.verify.clone(),
        switched_at: stored.switched_at,
        last_error: stored.last_error.clone(),
        workspaces,
    }
}

fn sorted_ids(
    workspace_ids: &[String],
    active: Option<&str>,
    pending: Option<&str>,
) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut ids = Vec::new();
    for id in workspace_ids {
        if seen.insert(id.clone()) {
            ids.push(id.clone());
        }
    }
    for extra in [active, pending].into_iter().flatten() {
        if seen.insert(extra.to_string()) {
            ids.push(extra.to_string());
        }
    }
    ids
}

pub fn merge_services(
    contract: &RuntimeContract,
    stored: &StoredProject,
    has_active: bool,
) -> Vec<RuntimeServiceStatus> {
    contract
        .service_specs()
        .into_iter()
        .map(|spec| {
            let existing = has_active.then(|| {
                stored
                    .services
                    .iter()
                    .find(|service| service.name == spec.name && service.url == spec.url)
            });
            match existing.flatten() {
                Some(status) => status.clone(),
                None => RuntimeServiceStatus {
                    name: spec.name,
                    url: spec.url,
                    healthy: None,
                    status_code: None,
                    error: None,
                    latency_ms: None,
                    checked_at: None,
                },
            }
        })
        .collect()
}

pub fn resolve_params(
    contract: &RuntimeContract,
    remembered: Option<&BTreeMap<String, String>>,
) -> BTreeMap<String, String> {
    let mut values = contract.defaults();
    if let Some(remembered) = remembered {
        for param in &contract.params {
            if let Some(value) = remembered.get(&param.name) {
                values.insert(param.name.clone(), value.clone());
            }
        }
    }
    values
}
