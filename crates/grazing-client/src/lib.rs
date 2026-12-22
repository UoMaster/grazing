use anyhow::{Context, Result, bail};
use grazing_protocol::{
    AgentPreviewRequest, AgentToolsPayload, BranchesPayload, BuildPreviewRequest, DiffPayload,
    JobsPayload, PatchPayload, RuntimeActivateRequest, RuntimeStopRequest, ScanPayload,
    SettingsUpdate, SuggestPayload,
};
pub use grazing_protocol::{RuntimeLogsPayload, RuntimePayload, SnapshotPayload};
use grazing_schema::{
    AgentActivation, AgentAttachment, AgentPreview, AgentTool, BuildPreview, DiffMode, JobRequest,
    JobSnapshot, Language, Registration, RemovalPlan, RuntimeLogEvent, RuntimeProjectStatus,
    SettingsPayload, StatusOutput, UpdateStatus, Usage,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

mod events;
mod service;

pub use events::spawn_events;
pub use service::ensure_registration;

#[derive(Clone, Debug)]
pub enum Event {
    Connected,
    Disconnected(String),
    JobQueued(JobSnapshot),
    JobStarted(JobSnapshot),
    JobOutput {
        job: String,
        client_id: u64,
        stream: String,
        line: String,
    },
    JobFinished(JobSnapshot),
    RuntimeUpdated(Box<RuntimeProjectStatus>),
    RuntimeLog(RuntimeLogEvent),
    WorkspaceUpdated(String),
    UpdateAvailable(UpdateStatus),
}

#[derive(Clone)]
pub struct Client {
    base: String,
    token: String,
    api: ureq::Agent,
    sse: ureq::Agent,
}

pub fn ensure() -> Result<Client> {
    Ok(Client::new(ensure_registration(None)?))
}

impl Client {
    pub fn new(registration: Registration) -> Self {
        let api = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .http_status_as_error(false)
            .build()
            .into();
        let sse = ureq::Agent::config_builder()
            .timeout_global(None)
            .timeout_per_read(Some(Duration::from_secs(45)))
            .http_status_as_error(false)
            .build()
            .into();
        Self {
            base: registration.url,
            token: registration.token,
            api,
            sse,
        }
    }

    pub fn snapshot(&self) -> Result<SnapshotPayload> {
        self.get_json(grazing_protocol::SNAPSHOT, &[])
    }

    pub fn status(&self, workspace: &str, fetch: bool) -> Result<StatusOutput> {
        let fetch = if fetch { "true" } else { "false" };
        self.get_json(
            &grazing_protocol::workspace_status(workspace),
            &[("fetch", fetch)],
        )
    }

    pub fn diff(&self, workspace: &str, mode: DiffMode) -> Result<DiffPayload> {
        self.get_json(
            &grazing_protocol::workspace_diff(workspace),
            &[("mode", mode.label())],
        )
    }

    pub fn patch(
        &self,
        workspace: &str,
        mode: DiffMode,
        project: &str,
        path: &str,
    ) -> Result<String> {
        let payload: PatchPayload = self.get_json(
            &grazing_protocol::workspace_patch(workspace),
            &[("mode", mode.label()), ("project", project), ("path", path)],
        )?;
        Ok(payload.text)
    }

    pub fn settings(&self) -> Result<SettingsPayload> {
        self.get_json(grazing_protocol::SETTINGS, &[])
    }

    pub fn update_settings(&self, language: Option<Language>) -> Result<SettingsPayload> {
        self.put_json(grazing_protocol::SETTINGS, &SettingsUpdate { language })
    }

    pub fn removal_plan(&self, workspace: &str, project: Option<&str>) -> Result<RemovalPlan> {
        let query = project.map(|project| ("project", project));
        let query = query.into_iter().collect::<Vec<_>>();
        self.get_json(&grazing_protocol::workspace_removal_plan(workspace), &query)
    }

    pub fn build_preview(&self, request: &BuildPreviewRequest) -> Result<BuildPreview> {
        self.post_json(grazing_protocol::BUILD_PREVIEW, request)
    }

    pub fn agent_preview(&self, tool: &str, path: &str, name: &str) -> Result<AgentPreview> {
        self.post_json(
            grazing_protocol::AGENT_PREVIEW,
            &AgentPreviewRequest {
                tool: tool.to_string(),
                path: path.to_string(),
                name: name.to_string(),
            },
        )
    }

    pub fn usage(&self, disk: bool) -> Result<Usage> {
        let disk = if disk { "true" } else { "false" };
        self.get_json(grazing_protocol::USAGE, &[("disk", disk)])
    }

    pub fn scan(&self, directory: &std::path::Path) -> Result<ScanPayload> {
        self.post_json(
            grazing_protocol::SCAN,
            &serde_json::json!({ "directory": directory }),
        )
    }

    pub fn branches(
        &self,
        directory: &std::path::Path,
        projects: &[String],
    ) -> Result<HashMap<String, Vec<String>>> {
        let payload: BranchesPayload = self.post_json(
            grazing_protocol::BRANCHES,
            &serde_json::json!({ "directory": directory, "projects": projects }),
        )?;
        Ok(payload.branches)
    }

    pub fn suggest(
        &self,
        description: &str,
        projects: &[String],
        avoid: &[String],
    ) -> Result<Vec<String>> {
        let payload: SuggestPayload = self.post_json(
            grazing_protocol::SUGGEST,
            &serde_json::json!({
                "description": description,
                "projects": projects,
                "avoid": avoid
            }),
        )?;
        Ok(payload.names)
    }

    pub fn agent_tools(&self) -> Result<Vec<AgentTool>> {
        let payload: AgentToolsPayload = self.get_json(grazing_protocol::AGENT_TOOLS, &[])?;
        Ok(payload.tools)
    }

    pub fn agent_attach(&self, tool: &str, path: &str, name: &str) -> Result<AgentAttachment> {
        self.post_json(
            grazing_protocol::AGENT_ATTACH,
            &serde_json::json!({ "tool": tool, "path": path, "name": name }),
        )
    }

    pub fn agent_open(&self, tool: &str, path: &str) -> Result<AgentActivation> {
        self.post_json(
            grazing_protocol::AGENT_OPEN,
            &serde_json::json!({ "tool": tool, "path": path }),
        )
    }

    pub fn start_job(&self, request: JobRequest) -> Result<JobSnapshot> {
        self.post_json(grazing_protocol::JOBS, &request)
    }

    pub fn jobs(&self) -> Result<Vec<JobSnapshot>> {
        let payload: JobsPayload = self.get_json(grazing_protocol::JOBS, &[])?;
        Ok(payload.jobs)
    }

    pub fn runtime(&self) -> Result<RuntimePayload> {
        self.get_json(grazing_protocol::RUNTIME, &[])
    }

    pub fn activate_runtime(
        &self,
        workspace: &str,
        params: &BTreeMap<String, String>,
    ) -> Result<RuntimeProjectStatus> {
        self.post_json(
            grazing_protocol::RUNTIME_ACTIVATE,
            &RuntimeActivateRequest {
                workspace: workspace.to_string(),
                params: params.clone(),
            },
        )
    }

    pub fn stop_runtime(&self, workspace: &str) -> Result<RuntimeProjectStatus> {
        self.post_json(
            grazing_protocol::RUNTIME_STOP,
            &RuntimeStopRequest {
                workspace: workspace.to_string(),
            },
        )
    }

    pub fn runtime_logs(
        &self,
        workspace: &str,
        limit: Option<usize>,
    ) -> Result<RuntimeLogsPayload> {
        let limit = limit.map(|value| value.to_string());
        let mut query = vec![("workspace", workspace)];
        if let Some(limit) = &limit {
            query.push(("limit", limit.as_str()));
        }
        self.get_json(grazing_protocol::RUNTIME_LOGS, &query)
    }

    pub fn update(&self) -> Result<UpdateStatus> {
        self.get_json(grazing_protocol::UPDATE, &[])
    }

    pub fn check_update(&self) -> Result<UpdateStatus> {
        self.post_json(grazing_protocol::UPDATE_CHECK, &serde_json::json!({}))
    }

    pub fn cancel_job(&self, id: &str) -> Result<()> {
        let _: JobSnapshot =
            self.post_json(&grazing_protocol::job_cancel(id), &serde_json::json!({}))?;
        Ok(())
    }

    pub fn shutdown(&self) -> Result<()> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(5)))
            .http_status_as_error(false)
            .build()
            .into();
        let response = agent
            .post(format!("{}{}", self.base, grazing_protocol::SHUTDOWN))
            .header("Authorization", self.auth())
            .send_json(serde_json::json!({}))?;
        let _: Value = decode(response)?;
        Ok(())
    }

    fn get_json<T>(&self, path: &str, query: &[(&str, &str)]) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let mut request = self
            .api
            .get(format!("{}{path}", self.base))
            .header("Authorization", &self.auth());
        for (key, value) in query {
            request = request.query(*key, *value);
        }
        decode(request.call()?)
    }

    fn post_json<T, B>(&self, path: &str, body: &B) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let response = self
            .api
            .post(format!("{}{path}", self.base))
            .header("Authorization", &self.auth())
            .send_json(body)?;
        decode(response)
    }

    fn put_json<T, B>(&self, path: &str, body: &B) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let response = self
            .api
            .put(format!("{}{path}", self.base))
            .header("Authorization", &self.auth())
            .send_json(body)?;
        decode(response)
    }

    fn auth(&self) -> String {
        format!("Bearer {}", self.token)
    }

    pub(crate) fn events(&self) -> Result<ureq::BodyReader<'static>> {
        let mut response = self
            .sse
            .get(format!("{}{}", self.base, grazing_protocol::EVENTS))
            .header("Authorization", &self.auth())
            .call()?;
        let status = response.status();
        if !status.is_success() {
            let text = response.body_mut().read_to_string().unwrap_or_default();
            bail!("core event stream failed with {status}: {text}");
        }
        Ok(response.into_body().into_reader())
    }
}

fn decode<T>(mut response: ureq::http::Response<ureq::Body>) -> Result<T>
where
    T: DeserializeOwned,
{
    let status = response.status();
    let text = response
        .body_mut()
        .read_to_string()
        .context("cannot read core response")?;
    if !status.is_success() {
        let message = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|value| {
                value
                    .pointer("/error/message")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .unwrap_or_else(|| text.trim().to_string());
        bail!("core returned {status}: {message}");
    }
    serde_json::from_str(&text).context("core returned invalid JSON")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_reports_core_errors() {
        let response = ureq::http::Response::builder()
            .status(401)
            .body(ureq::Body::builder().reader(std::io::Cursor::new(
                br#"{"error":{"code":"unauthorized","message":"missing token"}}"#.to_vec(),
            )))
            .unwrap();
        let error = decode::<Value>(response).unwrap_err();
        assert!(error.to_string().contains("missing token"));
    }
}
