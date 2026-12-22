use super::AppState;
use crate::error::ApiResult;
use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use grazing_protocol::{
    RuntimeActivateRequest, RuntimeLogsPayload, RuntimePayload, RuntimeStopRequest,
};
use grazing_schema::RuntimeProjectStatus;
use serde::Deserialize;

pub(super) async fn runtime(State(state): State<AppState>) -> ApiResult<Json<RuntimePayload>> {
    Ok(Json(state.runtime.overview().await?))
}

pub(super) async fn activate(
    State(state): State<AppState>,
    Json(request): Json<RuntimeActivateRequest>,
) -> ApiResult<(StatusCode, Json<RuntimeProjectStatus>)> {
    let status = state.runtime.activate(request).await?;
    Ok((StatusCode::ACCEPTED, Json(status)))
}

pub(super) async fn stop(
    State(state): State<AppState>,
    Json(request): Json<RuntimeStopRequest>,
) -> ApiResult<(StatusCode, Json<RuntimeProjectStatus>)> {
    let status = state.runtime.stop(request).await?;
    Ok((StatusCode::ACCEPTED, Json(status)))
}

#[derive(Deserialize)]
pub(super) struct RuntimeLogsQuery {
    workspace: String,
    #[serde(default)]
    limit: Option<usize>,
}

pub(super) async fn logs(
    State(state): State<AppState>,
    Query(query): Query<RuntimeLogsQuery>,
) -> ApiResult<Json<RuntimeLogsPayload>> {
    Ok(Json(
        state.runtime.logs(&query.workspace, query.limit).await?,
    ))
}
