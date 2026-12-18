use crate::error::ApiResult;
use crate::server::AppState;
use axum::Json;
use axum::extract::State;
use grazing_protocol::{self as protocol, AgentToolsPayload};
use grazing_schema::{AgentActivation, AgentAttachment, AgentPreview};

pub async fn tools(State(state): State<AppState>) -> ApiResult<Json<AgentToolsPayload>> {
    let value = state.cli.json(["api", "agent-tools"]).await?;
    Ok(Json(serde_json::from_value(value)?))
}

pub async fn attach(
    State(state): State<AppState>,
    Json(request): Json<protocol::AgentAttachRequest>,
) -> ApiResult<Json<AgentAttachment>> {
    let value = state
        .cli
        .json([
            "api",
            "agent-attach",
            "--tool",
            request.tool.as_str(),
            "--path",
            request.path.as_str(),
            "--name",
            request.name.as_str(),
        ])
        .await?;
    Ok(Json(serde_json::from_value(value)?))
}

pub async fn open(
    State(state): State<AppState>,
    Json(request): Json<protocol::AgentOpenRequest>,
) -> ApiResult<Json<AgentActivation>> {
    let value = state
        .cli
        .json([
            "api",
            "agent-open",
            "--tool",
            request.tool.as_str(),
            "--path",
            request.path.as_str(),
        ])
        .await?;
    Ok(Json(serde_json::from_value(value)?))
}

pub async fn preview(
    State(state): State<AppState>,
    Json(request): Json<protocol::AgentPreviewRequest>,
) -> ApiResult<Json<AgentPreview>> {
    let value = state
        .cli
        .json([
            "api",
            "agent-preview",
            "--tool",
            request.tool.as_str(),
            "--path",
            request.path.as_str(),
            "--name",
            request.name.as_str(),
        ])
        .await?;
    Ok(Json(serde_json::from_value(value)?))
}
