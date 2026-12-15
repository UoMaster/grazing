use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Registration {
    pub version: String,
    pub url: String,
    pub pid: u32,
    pub token: String,
    pub started_at: u64,
    #[serde(default)]
    pub executable: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct UpdateStatus {
    pub current: String,
    #[serde(default)]
    pub latest: Option<String>,
    pub available: bool,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct JobRequest {
    #[serde(default)]
    pub workspace: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub client_id: Option<u64>,
    pub args: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct JobSnapshot {
    pub id: String,
    pub client_id: Option<u64>,
    pub workspace: Option<String>,
    pub title: String,
    pub status: JobStatus,
    pub pid: Option<u32>,
    pub started_at: u64,
    pub finished_at: Option<u64>,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LogLine {
    pub stream: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DiffMode {
    Working,
    Staged,
    Base,
}

impl DiffMode {
    pub fn label(self) -> &'static str {
        match self {
            DiffMode::Working => "working",
            DiffMode::Staged => "staged",
            DiffMode::Base => "base",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct FileEntry {
    pub project: String,
    pub path: String,
    pub additions: usize,
    pub deletions: usize,
    pub binary: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PullRequestRecord {
    pub number: u64,
    pub url: String,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub created_at: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Project {
    pub name: String,
    pub path: std::path::PathBuf,
    pub branch: Option<String>,
    pub changes: usize,
    pub has_commits: bool,
}

impl Project {
    pub fn branch_label(&self) -> &str {
        self.branch.as_deref().unwrap_or("detached")
    }

    pub fn status_label(&self) -> String {
        if !self.has_commits {
            "no commits".to_string()
        } else if self.changes == 0 {
            "clean".to_string()
        } else if self.changes == 1 {
            "1 change".to_string()
        } else {
            format!("{} changes", self.changes)
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WorkspaceDetails {
    pub id: String,
    pub reference: String,
    pub name: String,
    pub group: Option<String>,
    pub source: String,
    pub path: String,
    pub branch: String,
    pub intent: Option<String>,
    pub agents: bool,
    pub created_at: u64,
    pub updated_at: u64,
    pub projects: Vec<ProjectDetails>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProjectDetails {
    pub name: String,
    pub source: String,
    pub worktree: String,
    pub base: Option<String>,
    pub branch: Option<String>,
    pub changes: usize,
    pub present: bool,
    #[serde(default)]
    pub pull_request: Option<PullRequestRecord>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CommitInfo {
    pub hash: String,
    pub subject: String,
    pub timestamp: u64,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct StatusSummary {
    pub projects: usize,
    pub missing: usize,
    pub dirty: usize,
    pub conflicts: usize,
    pub ahead: usize,
    pub behind: usize,
    pub unpushed: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProjectStatus {
    pub name: String,
    pub source: String,
    pub worktree: String,
    pub branch: Option<String>,
    pub base: Option<String>,
    pub present: bool,
    pub dirty: usize,
    pub staged: usize,
    pub unstaged: usize,
    pub untracked: usize,
    pub conflicts: usize,
    pub ahead: Option<usize>,
    pub behind: Option<usize>,
    pub unpushed: Option<usize>,
    pub last_commit: Option<CommitInfo>,
    pub error: Option<String>,
    pub base_error: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StatusOutput {
    pub workspace: String,
    pub id: String,
    pub branch: String,
    pub intent: Option<String>,
    pub source: String,
    pub path: String,
    pub summary: StatusSummary,
    pub projects: Vec<ProjectStatus>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Check {
    pub name: String,
    pub state: String,
    pub link: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ProjectCheck {
    pub project: String,
    pub number: Option<u64>,
    pub url: Option<String>,
    pub state: String,
    pub is_draft: bool,
    pub mergeable: String,
    pub merge_state: String,
    pub review_decision: Option<String>,
    pub check_state: String,
    pub checks: Vec<Check>,
    pub ready: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ShipSummary {
    pub projects: usize,
    pub passing: usize,
    pub pending: usize,
    pub failing: usize,
    pub none: usize,
    pub ready: usize,
    pub errors: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ShipReport {
    pub workspace: String,
    pub id: String,
    pub branch: String,
    pub waited: bool,
    pub timed_out: bool,
    pub projects: Vec<ProjectCheck>,
    pub summary: ShipSummary,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ProcessUsage {
    pub pid: u32,
    pub rss: u64,
    pub virtual_size: u64,
    pub cpu_ms: u64,
    pub command: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct RuntimeUsage {
    pub processes: Vec<ProcessUsage>,
    pub rss: u64,
    pub virtual_size: u64,
    pub cpu_ms: u64,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct MemoryUsage {
    pub total: u64,
    pub available: u64,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct WorkspaceUsage {
    pub id: String,
    pub reference: String,
    pub path: std::path::PathBuf,
    pub projects: usize,
    pub present: bool,
    pub bytes: u64,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct DiskUsage {
    pub total: u64,
    pub registry: u64,
    pub volume_total: u64,
    pub volume_available: u64,
    pub workspaces: Vec<WorkspaceUsage>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Usage {
    pub runtime: RuntimeUsage,
    pub memory: MemoryUsage,
    pub disk: DiskUsage,
    pub workspaces: usize,
    pub projects: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AgentTool {
    pub id: String,
    pub name: String,
    pub description: String,
    pub available: bool,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AgentAttachment {
    pub tool: String,
    pub path: String,
    pub name: String,
    pub id: Option<String>,
    #[serde(default)]
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AgentActivation {
    pub tool: String,
    pub path: String,
    pub method: String,
}

impl ShipReport {
    pub fn failed(&self) -> bool {
        self.timed_out
            || self.summary.errors > 0
            || self.summary.failing > 0
            || self.summary.pending > 0
            || self.summary.ready < self.summary.projects
    }
}

impl ProjectDetails {
    pub fn base_label(&self) -> String {
        self.base.clone().unwrap_or_else(|| "-".to_string())
    }

    pub fn branch_label(&self) -> String {
        self.branch.clone().unwrap_or_else(|| "-".to_string())
    }

    pub fn status_label(&self) -> String {
        if !self.present {
            return "missing".to_string();
        }
        match self.changes {
            0 => "clean".to_string(),
            1 => "1 change".to_string(),
            count => format!("{count} changes"),
        }
    }
}
