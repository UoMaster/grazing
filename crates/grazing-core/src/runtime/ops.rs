use super::command::{CommandRequest, run_shell};
use super::contract::{ContractState, RuntimeContract, read_contract};
use super::engine::{RuntimeManager, WorkspaceContext, now_millis};
use super::health::{all_healthy, outcome_error, summary_error, wait_healthy};
use super::status::resolve_params;
use super::store::{StoredActive, StoredProject};
use crate::error::CoreError;
use grazing_protocol::RuntimeActivateRequest;
use grazing_schema::{
    RuntimePhase, RuntimeProjectStatus, RuntimeServiceStatus, RuntimeVerifyStatus,
    RuntimeWorkspaceRef,
};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::OwnedSemaphorePermit;

impl RuntimeManager {
    pub async fn activate(
        &self,
        request: RuntimeActivateRequest,
    ) -> Result<RuntimeProjectStatus, CoreError> {
        self.ensure_recovered().await?;
        let context = self.resolve_workspace(&request.workspace).await?;
        let contract = read_ready_contract(&context.source_path)?;
        let known: HashSet<&str> = contract
            .params
            .iter()
            .map(|param| param.name.as_str())
            .collect();
        for key in request.params.keys() {
            if !known.contains(key.as_str()) {
                let available = contract
                    .params
                    .iter()
                    .map(|param| param.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(CoreError::bad_request(
                    "unknown_runtime_param",
                    format!("unknown runtime param {key}; available: {available}"),
                ));
            }
        }
        let lock = self.lock_for(&context.source);
        let permit = lock.try_acquire_owned().map_err(|_| {
            CoreError::conflict(
                "runtime_busy",
                format!("runtime for {} is busy", context.reference),
            )
        })?;
        self.register_workspace_id(&context.source, &context.id);
        let (previous, remembered) = {
            let inner = self.inner.lock().unwrap();
            let stored = inner
                .projects
                .get(&context.source)
                .cloned()
                .unwrap_or_default();
            let remembered = stored.workspaces.get(&context.id).cloned();
            (stored, remembered)
        };
        let effective = resolved_with_overrides(&contract, remembered.as_ref(), &request.params);
        self.logs.clear(&context.source);
        self.log_system(
            &context.source,
            format!("▸ Switch to {}", context.reference),
        );
        {
            let mut inner = self.inner.lock().unwrap();
            let stored = inner.projects.entry(context.source.clone()).or_default();
            stored.phase = RuntimePhase::Switching;
            stored.pending = Some(RuntimeWorkspaceRef {
                workspace_id: context.id.clone(),
                name: context.name.clone(),
                reference: context.reference.clone(),
            });
            stored.last_error = None;
        }
        self.save_store();
        let contract_state = ContractState::Ready(contract.clone());
        self.emit(&context.source, &contract_state);
        let status = self.status_of(&context.source, &contract_state);
        let manager = self.clone();
        tokio::spawn(async move {
            manager
                .run_switch(permit, contract, context, effective, previous)
                .await;
        });
        Ok(status)
    }

    async fn run_switch(
        &self,
        _permit: OwnedSemaphorePermit,
        contract: RuntimeContract,
        context: WorkspaceContext,
        effective: BTreeMap<String, String>,
        previous: StoredProject,
    ) {
        let source = context.source.clone();
        let timeout = Duration::from_secs(contract.command_timeout);
        let cwd = PathBuf::from(&context.path);
        self.log_system(&source, "▸ activate");
        let env = build_env(&contract, &context, &effective);
        let outcome = run_shell(
            &self.events,
            &self.logs,
            CommandRequest {
                source: source.clone(),
                command: contract.activate.clone(),
                cwd: cwd.clone(),
                env,
                timeout,
            },
        )
        .await;
        if let Some(error) = outcome_error(&outcome, "activate") {
            self.fail_switch(
                &contract,
                &context,
                &effective,
                &previous,
                error,
                Vec::new(),
                None,
            )
            .await;
            return;
        }
        self.log_system(&source, "▸ health");
        let services = wait_healthy(
            &contract.service_specs(),
            Duration::from_secs(contract.health_timeout),
        )
        .await;
        if !all_healthy(&services) {
            let error =
                summary_error(&services).unwrap_or_else(|| "services are unhealthy".to_string());
            self.log_system(&source, format!("✕ {error}"));
            self.fail_switch(
                &contract, &context, &effective, &previous, error, services, None,
            )
            .await;
            return;
        }
        self.log_system(
            &source,
            format!("✓ health {}/{}", services.len(), services.len()),
        );
        let verify = match &contract.verify {
            Some(command) => {
                self.log_system(&source, "▸ verify");
                let env = build_env(&contract, &context, &effective);
                let outcome = run_shell(
                    &self.events,
                    &self.logs,
                    CommandRequest {
                        source: source.clone(),
                        command: command.clone(),
                        cwd,
                        env,
                        timeout,
                    },
                )
                .await;
                let checked_at = Some(now_millis());
                if let Some(error) = outcome_error(&outcome, "verify") {
                    let status = RuntimeVerifyStatus {
                        ok: false,
                        exit_code: outcome.exit_code,
                        error: Some(error.clone()),
                        checked_at,
                    };
                    self.log_system(&source, format!("✕ {error}"));
                    self.fail_switch(
                        &contract,
                        &context,
                        &effective,
                        &previous,
                        error,
                        services,
                        Some(status),
                    )
                    .await;
                    return;
                }
                Some(RuntimeVerifyStatus {
                    ok: true,
                    exit_code: outcome.exit_code.or(Some(0)),
                    error: None,
                    checked_at,
                })
            }
            None => None,
        };
        let active = StoredActive {
            workspace_id: context.id.clone(),
            name: context.name.clone(),
            reference: context.reference.clone(),
            path: context.path.clone(),
            params: effective.clone(),
            repos: context.repos.clone(),
        };
        {
            let mut inner = self.inner.lock().unwrap();
            let stored = inner.projects.entry(source.clone()).or_default();
            stored.phase = RuntimePhase::Running;
            stored.active = Some(active);
            stored.pending = None;
            stored.services = services;
            stored.verify = verify;
            stored.switched_at = Some(now_millis());
            stored.last_error = None;
            stored.workspaces.insert(context.id.clone(), effective);
            stored.checked_at = Some(now_millis());
        }
        self.save_store();
        let contract_state = ContractState::Ready(contract);
        self.emit(&source, &contract_state);
        self.log_system(&source, format!("✓ Running {}", context.reference));
    }

    #[allow(clippy::too_many_arguments)]
    async fn fail_switch(
        &self,
        contract: &RuntimeContract,
        context: &WorkspaceContext,
        effective: &BTreeMap<String, String>,
        previous: &StoredProject,
        error: String,
        services: Vec<RuntimeServiceStatus>,
        failed_verify: Option<RuntimeVerifyStatus>,
    ) {
        let source = context.source.clone();
        self.log_system(&source, format!("✕ {error}"));
        if let Some(prev_active) = previous.active.clone() {
            self.log_system(
                &source,
                format!("↺ Rolling back to {}", prev_active.reference),
            );
            let prev_context = WorkspaceContext {
                id: prev_active.workspace_id.clone(),
                name: prev_active.name.clone(),
                reference: prev_active.reference.clone(),
                source: source.clone(),
                source_path: context.source_path.clone(),
                path: prev_active.path.clone(),
                repos: prev_active.repos.clone(),
            };
            let prev_params = resolve_params(contract, Some(&prev_active.params));
            let env = build_env(contract, &prev_context, &prev_params);
            let cwd = if Path::new(&prev_active.path).is_dir() {
                PathBuf::from(&prev_active.path)
            } else {
                context.source_path.clone()
            };
            self.log_system(&source, "▸ activate (rollback)");
            let outcome = run_shell(
                &self.events,
                &self.logs,
                CommandRequest {
                    source: source.clone(),
                    command: contract.activate.clone(),
                    cwd,
                    env,
                    timeout: Duration::from_secs(contract.command_timeout),
                },
            )
            .await;
            let mut rollback_error = outcome_error(&outcome, "rollback activate");
            let mut rollback_services = Vec::new();
            if rollback_error.is_none() {
                rollback_services = wait_healthy(
                    &contract.service_specs(),
                    Duration::from_secs(contract.health_timeout),
                )
                .await;
                if !all_healthy(&rollback_services) {
                    rollback_error = Some(
                        summary_error(&rollback_services)
                            .unwrap_or_else(|| "services are unhealthy".to_string()),
                    );
                }
            }
            if let Some(rollback_error) = rollback_error {
                let combined = format!(
                    "switch to {} failed: {error}; rollback failed: {rollback_error}",
                    context.reference
                );
                {
                    let mut inner = self.inner.lock().unwrap();
                    let stored = inner.projects.entry(source.clone()).or_default();
                    stored.phase = RuntimePhase::Failed;
                    stored.active = Some(prev_active);
                    stored.pending = None;
                    stored.services = if rollback_services.is_empty() {
                        previous.services.clone()
                    } else {
                        rollback_services
                    };
                    stored.verify = previous.verify.clone();
                    stored.switched_at = previous.switched_at;
                    stored.last_error = Some(combined.clone());
                    stored.checked_at = Some(now_millis());
                }
                self.save_store();
                let contract_state = ContractState::Ready(contract.clone());
                self.emit(&source, &contract_state);
                self.log_system(&source, format!("✕ {combined}"));
                return;
            }
            {
                let mut inner = self.inner.lock().unwrap();
                let stored = inner.projects.entry(source.clone()).or_default();
                stored.phase = RuntimePhase::Running;
                stored.active = Some(prev_active.clone());
                stored.pending = None;
                stored.services = rollback_services;
                stored.verify = previous.verify.clone();
                stored.switched_at = previous.switched_at;
                stored.last_error = Some(format!(
                    "switch to {} failed: {error}; rolled back",
                    context.reference
                ));
                stored.checked_at = Some(now_millis());
            }
            self.save_store();
            let contract_state = ContractState::Ready(contract.clone());
            self.emit(&source, &contract_state);
            self.log_system(
                &source,
                format!("✓ Rolled back to {}", prev_active.reference),
            );
            return;
        }
        let cleanup_timeout = Duration::from_secs(contract.command_timeout.min(15));
        let env = build_env(contract, context, effective);
        self.log_system(&source, "▸ stop (cleanup)");
        let _ = run_shell(
            &self.events,
            &self.logs,
            CommandRequest {
                source: source.clone(),
                command: contract.stop.clone(),
                cwd: PathBuf::from(&context.path),
                env,
                timeout: cleanup_timeout,
            },
        )
        .await;
        {
            let mut inner = self.inner.lock().unwrap();
            let stored = inner.projects.entry(source.clone()).or_default();
            stored.phase = RuntimePhase::Failed;
            stored.active = None;
            stored.pending = None;
            stored.services = services;
            stored.verify = failed_verify;
            stored.switched_at = None;
            stored.last_error = Some(error);
            stored.checked_at = Some(now_millis());
        }
        self.save_store();
        let contract_state = ContractState::Ready(contract.clone());
        self.emit(&source, &contract_state);
    }
}

pub(super) fn read_ready_contract(source_path: &Path) -> Result<RuntimeContract, CoreError> {
    match read_contract(source_path) {
        ContractState::Ready(contract) => Ok(contract),
        ContractState::Missing => Err(CoreError::bad_request(
            "runtime_not_configured",
            "no runtime contract at .grazing/runtime.toml",
        )),
        ContractState::Invalid(error) => {
            Err(CoreError::bad_request("runtime_invalid_config", error))
        }
    }
}

fn resolved_with_overrides(
    contract: &RuntimeContract,
    remembered: Option<&BTreeMap<String, String>>,
    overrides: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut values = resolve_params(contract, remembered);
    for param in &contract.params {
        if let Some(value) = overrides.get(&param.name) {
            values.insert(param.name.clone(), value.clone());
        }
    }
    values
}

pub(super) fn build_env(
    contract: &RuntimeContract,
    context: &WorkspaceContext,
    params: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    let repos = serde_json::to_string(&context.repos).unwrap_or_else(|_| "{}".to_string());
    let mut env = vec![
        ("GRAZING_WORKSPACE_ID".to_string(), context.id.clone()),
        ("GRAZING_WORKSPACE_NAME".to_string(), context.name.clone()),
        ("GRAZING_WORKSPACE_PATH".to_string(), context.path.clone()),
        ("GRAZING_REPOS".to_string(), repos),
    ];
    for param in &contract.params {
        let value = params
            .get(&param.name)
            .cloned()
            .unwrap_or_else(|| param.default_value().to_string());
        env.push((param.env_name(), value));
    }
    env
}
