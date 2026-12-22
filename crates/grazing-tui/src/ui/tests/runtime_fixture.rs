use super::*;
use grazing_schema::{
    RuntimeActiveWorkspace, RuntimeParamSpec, RuntimePhase, RuntimeProjectStatus,
    RuntimeServiceStatus, RuntimeVerifyStatus, RuntimeWorkspaceParams, RuntimeWorkspaceRef,
};

pub(crate) const CLOUD: &str = "ws-cloud";
pub(crate) const FRONTEND: &str = "ws-frontend";
pub(crate) const TAG: &str = "ws-tag";
pub(crate) const IOS: &str = "ws-ios";

pub(crate) fn workspace_name(id: &str) -> &'static str {
    match id {
        CLOUD => "feat-cloud-browser-upgrade",
        FRONTEND => "feat-frontend-skill-creation",
        TAG => "fix-feature-tag-non-guided",
        _ => "fix-ios-manual-action-button",
    }
}

pub(crate) fn reference_for(id: &str) -> String {
    format!("mindengine/{}", workspace_name(id))
}

pub(crate) fn make_workspace(id: &str, intent: &str, changes: usize) -> WorkspaceDetails {
    let name = workspace_name(id);
    let reference = reference_for(id);
    WorkspaceDetails {
        id: id.to_string(),
        reference,
        name: name.to_string(),
        group: Some("mindengine".to_string()),
        source: "/tmp/mindengine".to_string(),
        path: format!("/tmp/home/.grazing/workspace/mindengine/{name}"),
        branch: name.to_string(),
        intent: Some(intent.to_string()),
        agents: true,
        created_at: 0,
        updated_at: 0,
        projects: vec![ProjectDetails {
            name: "web".to_string(),
            source: "/tmp/mindengine/web".to_string(),
            worktree: format!("/tmp/home/.grazing/workspace/mindengine/{name}/web"),
            base: Some("main".to_string()),
            branch: Some(name.to_string()),
            changes,
            present: true,
        }],
    }
}

pub(crate) fn multi_workspaces() -> Vec<WorkspaceDetails> {
    vec![
        make_workspace(CLOUD, "upgrade cloud browser features", 2),
        make_workspace(FRONTEND, "explore frontend skill creation", 6),
        make_workspace(TAG, "fix non-guided feature tags", 0),
        make_workspace(IOS, "fix ios manual action button", 1),
    ]
}

pub(crate) fn snapshot_for(workspace: &WorkspaceDetails) -> Snapshot {
    let changes = workspace.projects[0].changes;
    Snapshot {
        projects: vec![ProjectStatus {
            name: "web".to_string(),
            source: "/tmp/mindengine/web".to_string(),
            worktree: format!(
                "/tmp/home/.grazing/workspace/mindengine/{}/web",
                workspace.name
            ),
            branch: Some(workspace.name.clone()),
            base: Some("main".to_string()),
            present: true,
            dirty: changes,
            staged: 0,
            unstaged: changes,
            untracked: 0,
            conflicts: 0,
            ahead: Some(0),
            behind: Some(0),
            unpushed: Some(0),
            last_commit: Some(CommitInfo {
                hash: "0123456789abcdef".to_string(),
                subject: "polish the dashboard".to_string(),
                timestamp: 1,
            }),
            error: None,
            base_error: None,
        }],
        summary: StatusSummary {
            projects: 1,
            missing: 0,
            dirty: changes,
            conflicts: 0,
            ahead: 0,
            behind: 0,
            unpushed: 0,
        },
        loaded_at: Instant::now(),
    }
}

pub(crate) fn active_for(id: &str) -> RuntimeActiveWorkspace {
    let reference = reference_for(id);
    RuntimeActiveWorkspace {
        workspace_id: id.to_string(),
        name: workspace_name(id).to_string(),
        reference: reference.clone(),
        path: format!("/tmp/home/.grazing/workspace/{reference}"),
        params: [("webid".to_string(), "alpha".to_string())]
            .into_iter()
            .collect(),
    }
}

pub(crate) fn pending_for(id: &str) -> RuntimeWorkspaceRef {
    RuntimeWorkspaceRef {
        workspace_id: id.to_string(),
        name: workspace_name(id).to_string(),
        reference: reference_for(id),
    }
}

pub(crate) fn runtime_services(healthy: bool) -> Vec<RuntimeServiceStatus> {
    ["web", "api", "worker", "agent"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| RuntimeServiceStatus {
            name: name.to_string(),
            url: format!("http://127.0.0.1:{}/health", 5100 + index),
            healthy: Some(healthy || index > 0),
            status_code: Some(if healthy || index > 0 { 200 } else { 503 }),
            error: if healthy || index > 0 {
                None
            } else {
                Some("HTTP 503".to_string())
            },
            latency_ms: Some(8 + index as u64),
            checked_at: Some(1),
        })
        .collect()
}

pub(crate) fn runtime_status(
    phase: RuntimePhase,
    active: Option<&str>,
    pending: Option<&str>,
) -> RuntimeProjectStatus {
    RuntimeProjectStatus {
        source: "/tmp/mindengine".to_string(),
        name: "mindengine".to_string(),
        workspace_ids: vec![
            CLOUD.to_string(),
            FRONTEND.to_string(),
            TAG.to_string(),
            IOS.to_string(),
        ],
        configured: true,
        config_error: None,
        phase,
        active: active.map(active_for),
        pending: pending.map(pending_for),
        params: vec![RuntimeParamSpec {
            name: "webid".to_string(),
            label: Some("Web ID".to_string()),
            default: Some("default".to_string()),
        }],
        services: runtime_services(true),
        verify: Some(RuntimeVerifyStatus {
            ok: true,
            exit_code: Some(0),
            error: None,
            checked_at: Some(1),
        }),
        switched_at: Some(10),
        last_error: None,
        workspaces: [CLOUD, FRONTEND, TAG, IOS]
            .into_iter()
            .map(|id| RuntimeWorkspaceParams {
                workspace_id: id.to_string(),
                params: [("webid".to_string(), "alpha".to_string())]
                    .into_iter()
                    .collect(),
            })
            .collect(),
    }
}

pub(crate) fn multi_app(
    runtime_status: RuntimeProjectStatus,
    selected_id: &str,
    lang: Language,
) -> App {
    let details = multi_workspaces();
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut app = App::new(details.clone(), tx, client());
    for workspace in &details {
        app.snapshots
            .insert(workspace.id.clone(), snapshot_for(workspace));
    }
    app.selected = Some(selected_id.to_string());
    app.project = Some("web".to_string());
    app.runtime = vec![runtime_status];
    app.runtime_loaded = true;
    app.focus = Focus::Main;
    app.set_language(lang);
    app
}

pub(crate) fn left_of(row: &str) -> &str {
    row.split('│').next().unwrap_or(row)
}

pub(crate) fn display_col(row: &str, needle: &str) -> Option<usize> {
    let byte = row.find(needle)?;
    Some(console::measure_text_width(&row[..byte]))
}

pub(crate) fn sidebar_row<'a>(grid: &'a [String], needle: &str) -> Option<(usize, &'a str)> {
    grid.iter().enumerate().skip(1).find_map(|(y, row)| {
        let left = left_of(row);
        left.contains(needle).then_some((y, left))
    })
}

pub(crate) fn set_runtime(app: &mut App, status: RuntimeProjectStatus) {
    app.handle(crate::task::Msg::RuntimeUpdated(status));
}

pub(crate) fn snapshot_multi_running_en() -> App {
    multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    )
}

pub(crate) fn snapshot_multi_selected_en() -> App {
    let mut app = multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        FRONTEND,
        Language::English,
    );
    app.focus = Focus::Sidebar;
    app
}

pub(crate) fn snapshot_multi_running_zh() -> App {
    multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::SimplifiedChinese,
    )
}

pub(crate) fn snapshot_changes_en() -> App {
    let mut app = multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    );
    app.view = View::Changes;
    app.changes.snapshot = Some(DiffSnapshot {
        files: Vec::new(),
        errors: Vec::new(),
        untracked: 0,
        loaded_at: Instant::now(),
    });
    app.changes.rebuild();
    app
}

pub(crate) fn snapshot_narrow_hidden_en() -> App {
    multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    )
}

pub(crate) fn snapshot_narrow_sidebar_en() -> App {
    let mut app = multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    );
    app.sidebar_override = Some(true);
    app.focus = Focus::Sidebar;
    app
}

pub(crate) fn snapshot_switching_en() -> App {
    multi_app(
        runtime_status(RuntimePhase::Switching, Some(CLOUD), Some(FRONTEND)),
        CLOUD,
        Language::English,
    )
}

pub(crate) fn snapshot_degraded_en() -> App {
    let mut status = runtime_status(RuntimePhase::Degraded, Some(FRONTEND), None);
    status.services = runtime_services(false);
    status.last_error = Some("unhealthy services: web (HTTP 503)".to_string());
    multi_app(status, CLOUD, Language::English)
}

pub(crate) fn snapshot_failed_en() -> App {
    let mut status = runtime_status(RuntimePhase::Failed, Some(FRONTEND), None);
    status.last_error = Some("activate failed".to_string());
    multi_app(status, CLOUD, Language::English)
}

pub(crate) fn snapshot_stopped_en() -> App {
    multi_app(
        runtime_status(RuntimePhase::Stopped, None, None),
        CLOUD,
        Language::English,
    )
}
