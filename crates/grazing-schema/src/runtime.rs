use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimePhase {
    Unconfigured,
    Stopped,
    Switching,
    Stopping,
    Running,
    Degraded,
    Failed,
}

impl RuntimePhase {
    pub fn label(self) -> &'static str {
        match self {
            RuntimePhase::Unconfigured => "unconfigured",
            RuntimePhase::Stopped => "stopped",
            RuntimePhase::Switching => "switching",
            RuntimePhase::Stopping => "stopping",
            RuntimePhase::Running => "running",
            RuntimePhase::Degraded => "degraded",
            RuntimePhase::Failed => "failed",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RuntimeServiceSpec {
    pub name: String,
    pub url: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RuntimeParamSpec {
    pub name: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub default: Option<String>,
}

impl RuntimeParamSpec {
    pub fn display_label(&self) -> &str {
        self.label
            .as_deref()
            .map(str::trim)
            .filter(|label| !label.is_empty())
            .unwrap_or(&self.name)
    }

    pub fn default_value(&self) -> &str {
        self.default.as_deref().unwrap_or("")
    }

    pub fn env_name(&self) -> String {
        format!("GRAZING_PARAM_{}", self.name.to_ascii_uppercase())
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RuntimeActiveWorkspace {
    pub workspace_id: String,
    pub name: String,
    pub reference: String,
    pub path: String,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RuntimeWorkspaceRef {
    pub workspace_id: String,
    pub name: String,
    pub reference: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RuntimeServiceStatus {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub healthy: Option<bool>,
    #[serde(default)]
    pub status_code: Option<u16>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub latency_ms: Option<u64>,
    #[serde(default)]
    pub checked_at: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RuntimeVerifyStatus {
    pub ok: bool,
    #[serde(default)]
    pub exit_code: Option<i32>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub checked_at: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RuntimeWorkspaceParams {
    pub workspace_id: String,
    pub params: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RuntimeProjectStatus {
    pub source: String,
    pub name: String,
    #[serde(default)]
    pub workspace_ids: Vec<String>,
    pub configured: bool,
    #[serde(default)]
    pub config_error: Option<String>,
    pub phase: RuntimePhase,
    #[serde(default)]
    pub active: Option<RuntimeActiveWorkspace>,
    #[serde(default)]
    pub pending: Option<RuntimeWorkspaceRef>,
    #[serde(default)]
    pub params: Vec<RuntimeParamSpec>,
    #[serde(default)]
    pub services: Vec<RuntimeServiceStatus>,
    #[serde(default)]
    pub verify: Option<RuntimeVerifyStatus>,
    #[serde(default)]
    pub switched_at: Option<u64>,
    #[serde(default)]
    pub last_error: Option<String>,
    #[serde(default)]
    pub workspaces: Vec<RuntimeWorkspaceParams>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RuntimeLogLine {
    pub seq: u64,
    pub at: u64,
    pub stream: String,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RuntimeLogEvent {
    pub source: String,
    pub line: RuntimeLogLine,
}
