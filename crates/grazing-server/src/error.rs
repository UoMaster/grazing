use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use grazing_core::CoreError;
use serde_json::json;

pub struct ApiError(pub CoreError);

pub type ApiResult<T> = Result<T, ApiError>;

impl From<CoreError> for ApiError {
    fn from(error: CoreError) -> Self {
        Self(error)
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        Self(CoreError::internal(format!("{error:#}")))
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(error: serde_json::Error) -> Self {
        Self(CoreError::internal(error))
    }
}

impl ApiError {
    pub fn invalid_mode() -> Self {
        Self(CoreError::bad_request(
            "invalid_mode",
            "mode must be working, staged, or base",
        ))
    }

    pub fn from_cli(error: anyhow::Error) -> Self {
        let message = format!("{error:#}");
        let lower = message.to_lowercase();
        if lower.contains("unknown diff mode") || lower.contains("mode must be") {
            return Self(CoreError::bad_request("invalid_mode", message));
        }
        if lower.contains("is not in the workspace")
            || lower.contains("project") && lower.contains("does not exist")
        {
            return Self(CoreError::not_found("project_not_found", message));
        }
        if lower.contains("no recorded base branch")
            || lower.contains("base branch")
            || lower.contains("common ancestor")
            || lower.contains("merge base")
        {
            return Self(CoreError::bad_request("base_unavailable", message));
        }
        if lower.contains("workspace") && lower.contains("is ambiguous") {
            return Self(CoreError::bad_request("workspace_ambiguous", message));
        }
        if lower.contains("workspace")
            && (lower.contains("does not exist") || lower.contains("not found"))
        {
            return Self(CoreError::not_found("workspace_not_found", message));
        }
        if lower.contains("has no projects") {
            return Self(CoreError::bad_request("workspace_empty", message));
        }
        Self(CoreError::internal(message))
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status =
            StatusCode::from_u16(self.0.status.code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let body = Json(json!({
            "error": {
                "code": self.0.code,
                "message": self.0.message
            }
        }));
        (status, body).into_response()
    }
}
