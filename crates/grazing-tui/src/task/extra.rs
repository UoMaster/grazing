use super::*;

pub fn save_settings(tx: Sender<Msg>, client: Client, request: u64, language: Language) {
    std::thread::spawn(move || {
        let message = match client.update_settings(Some(language)) {
            Ok(payload) => Msg::SettingsSaved { request, payload },
            Err(error) => Msg::SettingsSaveFailed {
                request,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_removal_plan(
    tx: Sender<Msg>,
    client: Client,
    token: u64,
    workspace: String,
    project: Option<String>,
) {
    std::thread::spawn(move || {
        let message = match client.removal_plan(&workspace, project.as_deref()) {
            Ok(plan) => Msg::RemovalPlanLoaded { token, plan },
            Err(error) => Msg::RemovalPlanFailed {
                token,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_build_preview(
    tx: Sender<Msg>,
    client: Client,
    token: u64,
    request: BuildPreviewRequest,
) {
    std::thread::spawn(move || {
        let message = match client.build_preview(&request) {
            Ok(preview) => Msg::BuildPreviewLoaded { token, preview },
            Err(error) => Msg::BuildPreviewFailed {
                token,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn load_agent_preview(
    tx: Sender<Msg>,
    client: Client,
    token: u64,
    tool: String,
    path: String,
    name: String,
) {
    std::thread::spawn(move || {
        let message = match client.agent_preview(&tool, &path, &name) {
            Ok(preview) => Msg::AgentPreviewLoaded { token, preview },
            Err(error) => Msg::AgentPreviewFailed {
                token,
                error: format!("{error:#}"),
            },
        };
        let _ = tx.send(message);
    });
}
