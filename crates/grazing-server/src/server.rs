use crate::auth::{bearer, origin_allowed, public_path};
use crate::config::Config;
use crate::error::{ApiError, ApiResult};
use crate::service::{self, Lock};

mod handlers;
mod runtime_api;
use self::handlers::{build_preview, removal_plan, settings, update_settings};
use anyhow::{Context, Result};
use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use futures_util::StreamExt;
use grazing_core::{Cli, CoreError, EventBus, JobManager, RuntimeManager, UpdateManager};
use grazing_protocol::{
    self as protocol, BranchesPayload, DiffPayload, JobsPayload, PatchPayload, ScanPayload,
    SnapshotPayload, SuggestPayload,
};
use grazing_schema::{JobRequest, JobSnapshot, Registration};
use serde::Deserialize;
use serde_json::{Value, json};
use std::convert::Infallible;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::TcpListener;
use tokio::sync::Notify;

#[derive(Clone)]
pub(crate) struct AppState {
    token: Arc<str>,
    version: Arc<str>,
    started: Instant,
    pub(crate) cli: Cli,
    events: EventBus,
    jobs: JobManager,
    pub(crate) updates: UpdateManager,
    pub(crate) runtime: RuntimeManager,
    shutdown: Arc<Notify>,
}

pub fn serve(config: Config) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(run(config))
}

async fn run(config: Config) -> Result<()> {
    let _lock = Lock::acquire()?;
    let listener = TcpListener::bind((config.host.as_str(), config.port))
        .await
        .with_context(|| format!("cannot bind {}:{}", config.host, config.port))?;
    let address = listener.local_addr()?;
    let url = service::advertise_url(address);
    let token = service::new_token();
    let executable = std::fs::canonicalize(&config.cli).unwrap_or_else(|_| config.cli.clone());
    let registration = Registration {
        version: config.version.clone(),
        url: url.clone(),
        pid: std::process::id(),
        token: token.clone(),
        started_at: service::now(),
        executable: Some(executable.to_string_lossy().to_string()),
    };
    let registration_path = service::registration_path()?;
    service::write(&registration_path, &registration)?;
    let events = EventBus::new(4096);
    let cli = Cli::new(config.cli);
    let jobs = JobManager::new(cli.clone(), events.clone());
    let updates = UpdateManager::new(cli.clone(), events.clone(), config.version.clone());
    let update_task = tokio::spawn(updates.clone().run());
    let runtime = RuntimeManager::new(cli.clone(), events.clone())?;
    let runtime_recover = runtime.clone();
    let runtime_recover_task = tokio::spawn(async move {
        let _ = runtime_recover.recover().await;
    });
    let runtime_health = runtime.clone();
    let runtime_health_task = tokio::spawn(runtime_health.health_loop());
    let shutdown = Arc::new(Notify::new());
    let state = AppState {
        token: Arc::from(token),
        version: Arc::from(config.version),
        started: Instant::now(),
        cli,
        events: events.clone(),
        jobs,
        updates,
        runtime,
        shutdown: shutdown.clone(),
    };
    if config.service {
        eprintln!("grazing core service listening on {url}");
    } else {
        eprintln!("grazing core listening on {url}");
    }
    let shutdown_signal = {
        let shutdown = shutdown.clone();
        async move {
            tokio::select! {
                _ = wait_for_signal() => {}
                _ = shutdown.notified() => {}
            }
            shutdown.notify_waiters();
        }
    };
    let result = axum::serve(listener, router(state))
        .with_graceful_shutdown(shutdown_signal)
        .await;
    update_task.abort();
    runtime_recover_task.abort();
    runtime_health_task.abort();
    service::remove_if_ours(&registration_path, &registration);
    result.map_err(|error| anyhow::anyhow!(error))
}

fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route(protocol::INFO, get(info))
        .route(protocol::HEALTH, get(health))
        .route(protocol::SHUTDOWN, post(shutdown))
        .route(protocol::SNAPSHOT, get(snapshot))
        .route(protocol::WORKSPACE, get(workspace))
        .route(protocol::WORKSPACE_STATUS, get(status))
        .route(protocol::WORKSPACE_DIFF, get(diff))
        .route(protocol::WORKSPACE_PATCH, get(patch))
        .route(protocol::USAGE, get(usage))
        .route(protocol::SCAN, post(scan))
        .route(protocol::BRANCHES, post(branches))
        .route(protocol::SUGGEST, post(suggest))
        .route(protocol::AGENT_TOOLS, get(crate::agents::tools))
        .route(protocol::AGENT_ATTACH, post(crate::agents::attach))
        .route(protocol::AGENT_OPEN, post(crate::agents::open))
        .route(protocol::AGENT_PREVIEW, post(crate::agents::preview))
        .route(protocol::BUILD_PREVIEW, post(build_preview))
        .route(protocol::SETTINGS, get(settings).put(update_settings))
        .route(protocol::WORKSPACE_REMOVAL_PLAN, get(removal_plan))
        .route(protocol::RUNTIME, get(runtime_api::runtime))
        .route(protocol::RUNTIME_ACTIVATE, post(runtime_api::activate))
        .route(protocol::RUNTIME_STOP, post(runtime_api::stop))
        .route(protocol::RUNTIME_LOGS, get(runtime_api::logs))
        .route(protocol::JOBS, get(list_jobs).post(create_job))
        .route(protocol::UPDATE, get(crate::update::status))
        .route(protocol::UPDATE_CHECK, post(crate::update::check))
        .route(protocol::JOB, get(job))
        .route(protocol::JOB_LOG, get(job_log))
        .route(protocol::JOB_CANCEL, post(cancel_job))
        .route(protocol::EVENTS, get(events))
        .layer(middleware::from_fn_with_state(state.clone(), auth))
        .with_state(state)
}

async fn root(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "service": "grazing",
        "version": state.version.as_ref(),
        "pid": std::process::id()
    }))
}

async fn info(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "version": state.version.as_ref(),
        "pid": std::process::id(),
        "uptime_ms": state.started.elapsed().as_millis()
    }))
}

async fn health() -> Json<Value> {
    Json(json!({ "ok": true }))
}

async fn shutdown(State(state): State<AppState>) -> Json<Value> {
    state.shutdown.notify_one();
    state.shutdown.notify_waiters();
    Json(json!({ "ok": true }))
}

async fn snapshot(State(state): State<AppState>) -> ApiResult<Json<SnapshotPayload>> {
    let value = state.cli.json(["api", "snapshot"]).await?;
    Ok(Json(serde_json::from_value(value)?))
}

async fn workspace(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let value = state
        .cli
        .json(["ws", "show", id.as_str(), "--json"])
        .await?;
    Ok(Json(value))
}

#[derive(Deserialize)]
struct StatusQuery {
    #[serde(default)]
    fetch: bool,
}

async fn status(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<StatusQuery>,
) -> ApiResult<Json<Value>> {
    let mut args = vec!["status", id.as_str()];
    if query.fetch {
        args.push("--fetch");
    }
    args.push("--json");
    let value = state.cli.json(args).await?;
    Ok(Json(value))
}

#[derive(Deserialize)]
struct DiffQuery {
    #[serde(default)]
    mode: Option<String>,
}

async fn diff(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<DiffQuery>,
) -> ApiResult<Json<DiffPayload>> {
    let mode = query.mode.as_deref().unwrap_or("working");
    let value = state
        .cli
        .json(["api", "diff", id.as_str(), "--mode", mode])
        .await?;
    Ok(Json(serde_json::from_value(value)?))
}

#[derive(Deserialize)]
struct PatchQuery {
    #[serde(default)]
    mode: Option<String>,
    project: String,
    path: String,
}

async fn patch(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<PatchQuery>,
) -> ApiResult<Json<PatchPayload>> {
    let mode = query.mode.as_deref().unwrap_or("working");
    let value = state
        .cli
        .json([
            "api",
            "patch",
            id.as_str(),
            "--mode",
            mode,
            "--project",
            query.project.as_str(),
            "--path",
            query.path.as_str(),
        ])
        .await?;
    Ok(Json(serde_json::from_value(value)?))
}

#[derive(Deserialize)]
struct UsageQuery {
    #[serde(default = "default_true")]
    disk: bool,
}

fn default_true() -> bool {
    true
}

async fn usage(
    State(state): State<AppState>,
    Query(query): Query<UsageQuery>,
) -> ApiResult<Json<Value>> {
    let mut args = vec!["usage", "--json"];
    if !query.disk {
        args.push("--no-disk");
    }
    let value = state.cli.json(args).await?;
    Ok(Json(value))
}

#[derive(Deserialize)]
struct ScanRequest {
    directory: String,
}

async fn scan(
    State(state): State<AppState>,
    Json(request): Json<ScanRequest>,
) -> ApiResult<Json<ScanPayload>> {
    let value = state
        .cli
        .json(["api", "scan", request.directory.as_str()])
        .await?;
    Ok(Json(serde_json::from_value(value)?))
}

#[derive(Deserialize)]
struct BranchesRequest {
    directory: String,
    projects: Vec<String>,
}

async fn branches(
    State(state): State<AppState>,
    Json(request): Json<BranchesRequest>,
) -> ApiResult<Json<BranchesPayload>> {
    let mut args = vec!["api".to_string(), "branches".to_string(), request.directory];
    for project in &request.projects {
        args.extend(["--project".to_string(), project.clone()]);
    }
    let value = state.cli.json(args).await?;
    Ok(Json(serde_json::from_value(value)?))
}

#[derive(Deserialize)]
struct SuggestRequest {
    description: String,
    projects: Vec<String>,
    #[serde(default)]
    avoid: Vec<String>,
}

async fn suggest(
    State(state): State<AppState>,
    Json(request): Json<SuggestRequest>,
) -> ApiResult<Json<SuggestPayload>> {
    let mut args = vec![
        "api".to_string(),
        "suggest".to_string(),
        "--description".to_string(),
        request.description,
    ];
    for project in &request.projects {
        args.extend(["--project".to_string(), project.clone()]);
    }
    for name in &request.avoid {
        args.extend(["--avoid".to_string(), name.clone()]);
    }
    let value = state.cli.json(args).await?;
    Ok(Json(serde_json::from_value(value)?))
}

async fn list_jobs(State(state): State<AppState>) -> Json<JobsPayload> {
    Json(JobsPayload {
        jobs: state.jobs.list(),
    })
}

async fn create_job(
    State(state): State<AppState>,
    Json(request): Json<JobRequest>,
) -> ApiResult<(StatusCode, Json<JobSnapshot>)> {
    let snapshot = state.jobs.start(request)?;
    Ok((StatusCode::ACCEPTED, Json(snapshot)))
}

async fn job(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<JobSnapshot>> {
    state.jobs.get(&id).map(Json).ok_or_else(|| {
        CoreError::not_found("job_not_found", format!("job {id} does not exist")).into()
    })
}

async fn job_log(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let lines = state
        .jobs
        .log(&id)
        .ok_or_else(|| CoreError::not_found("job_not_found", format!("job {id} does not exist")))?;
    Ok(Json(json!({ "job": id, "lines": lines })))
}

async fn cancel_job(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<JobSnapshot>> {
    state.jobs.cancel(&id).map(Json).map_err(Into::into)
}

async fn events(
    State(state): State<AppState>,
) -> Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>> {
    let receiver = state.events.subscribe();
    let connected = futures_util::stream::once(async {
        Ok(Event::default()
            .event(protocol::event::CONNECTED)
            .data("{}"))
    });
    let live =
        tokio_stream::wrappers::BroadcastStream::new(receiver).filter_map(|item| async move {
            let frame = item.ok()?;
            Some(Ok(Event::default()
                .event(frame.name.clone())
                .data(frame.data.as_ref())))
        });
    let shutdown = state.shutdown.clone();
    Sse::new(
        connected
            .chain(live)
            .take_until(async move { shutdown.notified().await }),
    )
    .keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

async fn auth(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if public_path(request.uri().path()) {
        return next.run(request).await;
    }
    if !origin_allowed(request.headers()) {
        return ApiError(CoreError::forbidden(
            "origin_not_allowed",
            "cross-site requests are not allowed",
        ))
        .into_response();
    }
    if !bearer(request.headers(), &state.token) {
        return ApiError(CoreError::unauthorized(
            "unauthorized",
            "missing or invalid core token",
        ))
        .into_response();
    }
    next.run(request).await
}

async fn wait_for_signal() {
    #[cfg(unix)]
    {
        let mut terminate =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).ok();
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = async {
                if let Some(signal) = terminate.as_mut() {
                    signal.recv().await;
                } else {
                    std::future::pending::<()>().await;
                }
            } => {}
        }
    }
    #[cfg(not(unix))]
    {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::auth::{bearer, origin_allowed};
    use axum::http::{HeaderMap, HeaderValue, header};

    #[test]
    fn bearer_requires_the_exact_token() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("Bearer secret"),
        );
        assert!(bearer(&headers, "secret"));
        assert!(!bearer(&headers, "other"));
    }

    #[test]
    fn local_origins_are_allowed() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("http://localhost:47821"),
        );
        assert!(origin_allowed(&headers));
        headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("https://example.com"),
        );
        assert!(!origin_allowed(&headers));
    }
}
