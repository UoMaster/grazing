use crate::error::ApiResult;
use crate::server::AppState;
use axum::Json;
use axum::extract::State;
use grazing_schema::UpdateStatus;

pub(crate) async fn status(State(state): State<AppState>) -> Json<UpdateStatus> {
    Json(state.updates.status())
}

pub(crate) async fn check(State(state): State<AppState>) -> ApiResult<Json<UpdateStatus>> {
    Ok(Json(state.updates.check().await?))
}
