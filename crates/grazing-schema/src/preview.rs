use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BuildConflict {
    pub code: String,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    pub message: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BuildPreviewProject {
    pub name: String,
    pub base: String,
    pub branch: String,
    pub worktree: String,
    pub branch_exists: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BuildPreview {
    pub workspace: String,
    pub id: String,
    pub path: String,
    pub branch: String,
    #[serde(default)]
    pub intent: Option<String>,
    #[serde(default)]
    pub agents: Option<String>,
    pub projects: Vec<BuildPreviewProject>,
    #[serde(default)]
    pub conflicts: Vec<BuildConflict>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AgentPreview {
    pub tool: String,
    pub path: String,
    pub name: String,
    pub action: String,
    #[serde(default)]
    pub existing_id: Option<String>,
    #[serde(default)]
    pub existing_name: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BuildPreviewRequest {
    pub mode: String,
    pub directory: String,
    #[serde(default)]
    pub workspace: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub intent: Option<String>,
    #[serde(default)]
    pub projects: Vec<BuildPreviewProjectRequest>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BuildPreviewProjectRequest {
    pub name: String,
    pub base: String,
}
