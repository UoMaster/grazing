use grazing_schema::{AgentTool, JobSnapshot, Language, Project, WorkspaceDetails};
pub use grazing_schema::{
    BuildPreviewProjectRequest, BuildPreviewRequest, RuntimeActiveWorkspace, RuntimeLogEvent,
    RuntimeLogLine, RuntimeParamSpec, RuntimePhase, RuntimeProjectStatus, RuntimeServiceSpec,
    RuntimeServiceStatus, RuntimeVerifyStatus, RuntimeWorkspaceParams, RuntimeWorkspaceRef,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

pub const INFO: &str = "/api/info";
pub const HEALTH: &str = "/api/health";
pub const SHUTDOWN: &str = "/api/shutdown";
pub const SNAPSHOT: &str = "/api/snapshot";
pub const USAGE: &str = "/api/usage";
pub const SCAN: &str = "/api/scan";
pub const BRANCHES: &str = "/api/branches";
pub const SUGGEST: &str = "/api/suggest";
pub const JOBS: &str = "/api/jobs";
pub const UPDATE: &str = "/api/update";
pub const UPDATE_CHECK: &str = "/api/update/check";
pub const AGENT_TOOLS: &str = "/api/agent-tools";
pub const AGENT_ATTACH: &str = "/api/agent-tools/attach";
pub const AGENT_OPEN: &str = "/api/agent-tools/open";
pub const AGENT_PREVIEW: &str = "/api/agent-tools/preview";
pub const BUILD_PREVIEW: &str = "/api/build/preview";
pub const RUNTIME: &str = "/api/runtime";
pub const RUNTIME_ACTIVATE: &str = "/api/runtime/activate";
pub const RUNTIME_STOP: &str = "/api/runtime/stop";
pub const RUNTIME_LOGS: &str = "/api/runtime/logs";
pub const SETTINGS: &str = "/api/settings";
pub const EVENTS: &str = "/api/events";
pub const WORKSPACE: &str = "/api/workspaces/{id}";
pub const WORKSPACE_STATUS: &str = "/api/workspaces/{id}/status";
pub const WORKSPACE_DIFF: &str = "/api/workspaces/{id}/diff";
pub const WORKSPACE_PATCH: &str = "/api/workspaces/{id}/diff/patch";
pub const WORKSPACE_REMOVAL_PLAN: &str = "/api/workspaces/{id}/removal-plan";
pub const JOB: &str = "/api/jobs/{id}";
pub const JOB_LOG: &str = "/api/jobs/{id}/log";
pub const JOB_CANCEL: &str = "/api/jobs/{id}/cancel";

pub fn workspace(id: &str) -> String {
    format!("/api/workspaces/{id}")
}

pub fn workspace_status(id: &str) -> String {
    format!("/api/workspaces/{id}/status")
}

pub fn workspace_diff(id: &str) -> String {
    format!("/api/workspaces/{id}/diff")
}

pub fn workspace_patch(id: &str) -> String {
    format!("/api/workspaces/{id}/diff/patch")
}

pub fn workspace_removal_plan(id: &str) -> String {
    format!("/api/workspaces/{id}/removal-plan")
}

pub fn job(id: &str) -> String {
    format!("/api/jobs/{id}")
}

pub fn job_log(id: &str) -> String {
    format!("/api/jobs/{id}/log")
}

pub fn job_cancel(id: &str) -> String {
    format!("/api/jobs/{id}/cancel")
}

pub mod event {
    pub const CONNECTED: &str = "server.connected";
    pub const JOB_QUEUED: &str = "job.queued";
    pub const JOB_STARTED: &str = "job.started";
    pub const JOB_OUTPUT: &str = "job.output";
    pub const JOB_FINISHED: &str = "job.finished";
    pub const RUNTIME_UPDATED: &str = "runtime.updated";
    pub const RUNTIME_LOG: &str = "runtime.log";
    pub const WORKSPACE_UPDATED: &str = "workspace.updated";
    pub const UPDATE_AVAILABLE: &str = "update.available";
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct JobsPayload {
    pub jobs: Vec<JobSnapshot>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SnapshotPayload {
    pub workspaces: Vec<WorkspaceDetails>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DiffPayload {
    pub files: Vec<grazing_schema::FileEntry>,
    #[serde(default)]
    pub errors: Vec<(String, String)>,
    #[serde(default)]
    pub untracked: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PatchPayload {
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ScanPayload {
    pub directory: PathBuf,
    pub projects: Vec<Project>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BranchesPayload {
    pub branches: HashMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SuggestPayload {
    pub names: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AgentToolsPayload {
    pub tools: Vec<AgentTool>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AgentAttachRequest {
    pub tool: String,
    pub path: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AgentOpenRequest {
    pub tool: String,
    pub path: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct JobOutputEvent {
    pub job: String,
    pub client_id: Option<u64>,
    pub stream: String,
    pub line: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WorkspaceEvent {
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SettingsUpdate {
    #[serde(default)]
    pub language: Option<Language>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AgentPreviewRequest {
    pub tool: String,
    pub path: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RuntimePayload {
    pub runtimes: Vec<RuntimeProjectStatus>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RuntimeActivateRequest {
    pub workspace: String,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RuntimeStopRequest {
    pub workspace: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RuntimeLogsPayload {
    pub source: String,
    pub workspace: String,
    pub lines: Vec<RuntimeLogLine>,
}
