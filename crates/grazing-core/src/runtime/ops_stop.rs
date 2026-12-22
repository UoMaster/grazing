use super::command::{CommandRequest, run_shell};
use super::contract::{ContractState, RuntimeContract};
use super::engine::{RuntimeManager, WorkspaceContext, now_millis};
use super::health::outcome_error;
use super::ops::{build_env, read_ready_contract};
use super::status::resolve_params;
use super::store::StoredActive;
use crate::error::CoreError;
use grazing_protocol::RuntimeStopRequest;
use grazing_schema::{RuntimePhase, RuntimeProjectStatus};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::OwnedSemaphorePermit;

impl RuntimeManager {
    pub async fn stop(
        &self,
        request: RuntimeStopRequest,
    ) -> Result<RuntimeProjectStatus, CoreError> {
        self.ensure_recovered().await?;
        let context = self.resolve_workspace(&request.workspace).await?;
        let contract = read_ready_contract(&context.source_path)?;
        let lock = self.lock_for(&context.source);
        let permit = lock.try_acquire_owned().map_err(|_| {
            CoreError::conflict(
                "runtime_busy",
                format!("runtime for {} is busy", context.reference),
            )
        })?;
        self.register_workspace_id(&context.source, &context.id);
        let active = {
            let inner = self.inner.lock().unwrap();
            inner
                .projects
                .get(&context.source)
                .and_then(|stored| stored.active.clone())
        };
        self.logs.clear(&context.source);
        let Some(active) = active else {
            self.log_system(&context.source, "▸ Not running");
            {
                let mut inner = self.inner.lock().unwrap();
                let stored = inner.projects.entry(context.source.clone()).or_default();
                stored.phase = RuntimePhase::Stopped;
                stored.pending = None;
                stored.active = None;
                stored.services.clear();
                stored.verify = None;
                stored.switched_at = None;
                stored.last_error = None;
                stored.checked_at = Some(now_millis());
            }
            self.save_store();
            let contract_state = ContractState::Ready(contract);
            self.emit(&context.source, &contract_state);
            let status = self.status_of(&context.source, &contract_state);
            drop(permit);
            return Ok(status);
        };
        self.log_system(&context.source, format!("▸ Stop {}", active.reference));
        {
            let mut inner = self.inner.lock().unwrap();
            let stored = inner.projects.entry(context.source.clone()).or_default();
            stored.phase = RuntimePhase::Stopping;
            stored.pending = None;
            stored.last_error = None;
        }
        self.save_store();
        let contract_state = ContractState::Ready(contract.clone());
        self.emit(&context.source, &contract_state);
        let status = self.status_of(&context.source, &contract_state);
        let manager = self.clone();
        let source = context.source.clone();
        let source_path = context.source_path.clone();
        tokio::spawn(async move {
            manager
                .run_stop(permit, contract, source, source_path, active)
                .await;
        });
        Ok(status)
    }

    async fn run_stop(
        &self,
        _permit: OwnedSemaphorePermit,
        contract: RuntimeContract,
        source: String,
        source_path: PathBuf,
        active: StoredActive,
    ) {
        let context = WorkspaceContext {
            id: active.workspace_id.clone(),
            name: active.name.clone(),
            reference: active.reference.clone(),
            source: source.clone(),
            source_path: source_path.clone(),
            path: active.path.clone(),
            repos: active.repos.clone(),
        };
        let params = resolve_params(&contract, Some(&active.params));
        let env = build_env(&contract, &context, &params);
        let cwd = if Path::new(&active.path).is_dir() {
            PathBuf::from(&active.path)
        } else {
            source_path
        };
        let outcome = run_shell(
            &self.events,
            &self.logs,
            CommandRequest {
                source: source.clone(),
                command: contract.stop.clone(),
                cwd,
                env,
                timeout: Duration::from_secs(contract.command_timeout),
            },
        )
        .await;
        let error = outcome_error(&outcome, "stop");
        {
            let mut inner = self.inner.lock().unwrap();
            let stored = inner.projects.entry(source.clone()).or_default();
            stored.active = None;
            stored.pending = None;
            stored.phase = if error.is_some() {
                RuntimePhase::Failed
            } else {
                RuntimePhase::Stopped
            };
            stored.services.clear();
            stored.verify = None;
            stored.switched_at = None;
            stored.last_error = error.clone();
            stored.checked_at = Some(now_millis());
        }
        self.save_store();
        let contract_state = ContractState::Ready(contract);
        self.emit(&source, &contract_state);
        match error {
            Some(error) => self.log_system(&source, format!("✕ {error}")),
            None => self.log_system(&source, format!("✓ Stopped {}", context.reference)),
        }
    }
}
