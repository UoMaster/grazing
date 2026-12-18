use super::AppState;
use crate::error::ApiResult;
use axum::Json;
use axum::extract::{Path, Query, State};
use grazing_protocol as protocol;
use grazing_schema::{BuildPreview, RemovalPlan, SettingsPayload};
use serde::Deserialize;

pub(super) async fn settings(State(state): State<AppState>) -> ApiResult<Json<SettingsPayload>> {
    let value = state.cli.json(["api", "settings"]).await?;
    Ok(Json(serde_json::from_value(value)?))
}

pub(super) async fn update_settings(
    State(state): State<AppState>,
    Json(request): Json<protocol::SettingsUpdate>,
) -> ApiResult<Json<SettingsPayload>> {
    let mut args = vec!["api".to_string(), "settings-set".to_string()];
    if let Some(language) = request.language {
        args.push("--language".to_string());
        args.push(language.code().to_string());
    }
    let value = state.cli.json(args).await?;
    Ok(Json(serde_json::from_value(value)?))
}

#[derive(Deserialize)]
pub(super) struct RemovalPlanQuery {
    #[serde(default)]
    project: Option<String>,
}

pub(super) async fn removal_plan(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<RemovalPlanQuery>,
) -> ApiResult<Json<RemovalPlan>> {
    let mut args = vec!["api".to_string(), "removal-plan".to_string(), id];
    if let Some(project) = query.project {
        args.push("--project".to_string());
        args.push(project);
    }
    let value = state.cli.json(args).await?;
    Ok(Json(serde_json::from_value(value)?))
}

pub(super) async fn build_preview(
    State(state): State<AppState>,
    Json(request): Json<protocol::BuildPreviewRequest>,
) -> ApiResult<Json<BuildPreview>> {
    let mut args = vec![
        "api".to_string(),
        "build-preview".to_string(),
        "--mode".to_string(),
        request.mode,
        "--directory".to_string(),
        request.directory,
    ];
    if let Some(workspace) = request.workspace {
        args.push("--workspace".to_string());
        args.push(workspace);
    }
    if let Some(name) = request.name {
        args.push("--name".to_string());
        args.push(name);
    }
    if let Some(intent) = request.intent {
        args.push("--intent".to_string());
        args.push(intent);
    }
    for project in request.projects {
        args.push("--project".to_string());
        args.push(project.name.clone());
        args.push("--base".to_string());
        args.push(format!("{}={}", project.name, project.base));
    }
    let value = state.cli.json(args).await?;
    Ok(Json(serde_json::from_value(value)?))
}
