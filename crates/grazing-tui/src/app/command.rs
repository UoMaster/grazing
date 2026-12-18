use crate::data::DiffMode;

#[derive(Clone, PartialEq, Eq)]
pub enum Command {
    NewWorkspace,
    AddProject,
    AgentTools,
    RemoveWorkspace,
    RemoveProject(String),
    Run,
    RunInProject(String),
    OpenChanges(Option<String>),
    OpenOverview,
    OpenActivity,
    Refresh,
    Upgrade,
    CopyWorkspacePath,
    CopyProjectPath(String),
    OpenWorkspacePath,
    OpenProjectPath(String),
    Help,
    Palette,
    Theme,
    Quit,
    SelectWorkspace(String),
    SelectProject { workspace: String, project: String },
    SetDiffMode(DiffMode),
    CancelJob,
}
