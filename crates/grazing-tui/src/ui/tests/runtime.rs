use super::*;
use crate::app::ToastKind;
use crate::overlay::Overlay;
use grazing_schema::{
    RuntimeActiveWorkspace, RuntimeLogLine, RuntimeParamSpec, RuntimePhase, RuntimeProjectStatus,
};

fn runtime_status(
    phase: RuntimePhase,
    active: Option<RuntimeActiveWorkspace>,
) -> RuntimeProjectStatus {
    RuntimeProjectStatus {
        source: "/tmp/apps".to_string(),
        name: "apps".to_string(),
        workspace_ids: vec!["abc".to_string()],
        configured: true,
        config_error: None,
        phase,
        active,
        pending: None,
        params: vec![RuntimeParamSpec {
            name: "webid".to_string(),
            label: Some("Web ID".to_string()),
            default: Some("default".to_string()),
        }],
        services: vec![
            grazing_schema::RuntimeServiceStatus {
                name: "web".to_string(),
                url: "http://127.0.0.1:5173".to_string(),
                healthy: Some(true),
                status_code: Some(200),
                error: None,
                latency_ms: Some(12),
                checked_at: Some(1),
            },
            grazing_schema::RuntimeServiceStatus {
                name: "api".to_string(),
                url: "http://127.0.0.1:8080/health".to_string(),
                healthy: Some(true),
                status_code: Some(200),
                error: None,
                latency_ms: Some(8),
                checked_at: Some(1),
            },
        ],
        verify: Some(grazing_schema::RuntimeVerifyStatus {
            ok: true,
            exit_code: Some(0),
            error: None,
            checked_at: Some(1),
        }),
        switched_at: Some(10),
        last_error: None,
        workspaces: vec![grazing_schema::RuntimeWorkspaceParams {
            workspace_id: "abc".to_string(),
            params: [("webid".to_string(), "alpha".to_string())]
                .into_iter()
                .collect(),
        }],
    }
}

fn active() -> RuntimeActiveWorkspace {
    RuntimeActiveWorkspace {
        workspace_id: "abc".to_string(),
        name: "demo".to_string(),
        reference: "apps/demo".to_string(),
        path: "/tmp/home/.grazing/workspace/apps/demo".to_string(),
        params: [("webid".to_string(), "alpha".to_string())]
            .into_iter()
            .collect(),
    }
}

fn runtime_app(runtime: RuntimeProjectStatus) -> App {
    let mut app = sample_app();
    app.runtime = vec![runtime];
    app.runtime_loaded = true;
    app
}

fn logs() -> Vec<RuntimeLogLine> {
    vec![
        RuntimeLogLine {
            seq: 1,
            at: 1,
            stream: "system".to_string(),
            text: "▸ Switch to apps/demo".to_string(),
        },
        RuntimeLogLine {
            seq: 2,
            at: 2,
            stream: "stdout".to_string(),
            text: "starting web".to_string(),
        },
        RuntimeLogLine {
            seq: 3,
            at: 3,
            stream: "stderr".to_string(),
            text: "warning: slow start".to_string(),
        },
        RuntimeLogLine {
            seq: 4,
            at: 4,
            stream: "system".to_string(),
            text: "✓ Running apps/demo".to_string(),
        },
    ]
}

#[test]
fn running_runtime_shows_sidebar_marker_and_overview_strip() {
    let mut app = runtime_app(runtime_status(RuntimePhase::Running, Some(active())));
    app.focus = Focus::Main;
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(
        page.contains("● Running apps/demo · 2/2 services healthy"),
        "{page}"
    );
    assert!(page.contains("▸ ●demo"), "{page}");
    assert!(page.contains("● Running"), "{page}");
    assert!(!page.contains("● Running ·"), "{page}");
    let theme = app.theme;
    let strip_y = grid
        .iter()
        .position(|row| row.contains("● Running apps/demo"))
        .unwrap() as u16;
    let x = grid[strip_y as usize]
        .find('●')
        .map(|_| {
            let byte = grid[strip_y as usize].find("●").unwrap();
            console::measure_text_width(&grid[strip_y as usize][..byte]) as u16
        })
        .unwrap();
    assert_eq!(buffer[(x, strip_y)].fg, theme.success());
    assert!(
        app.palette_items()
            .iter()
            .any(|item| item.label == "Switch runtime here")
    );
    assert!(
        app.palette_items()
            .iter()
            .any(|item| item.label == "Stop runtime")
    );
}

#[test]
fn degraded_and_unconfigured_states_are_visible_and_activation_is_rejected() {
    let mut runtime = runtime_status(RuntimePhase::Degraded, Some(active()));
    runtime.services[1].healthy = Some(false);
    runtime.services[1].error = Some("HTTP 503".to_string());
    runtime.last_error = Some("unhealthy services: api (HTTP 503)".to_string());
    let mut app = runtime_app(runtime);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    assert!(grid.iter().any(|row| row.contains("! Degraded apps/demo")));
    app.open_runtime_overlay();
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(
        page.contains("✕ api · http://127.0.0.1:8080/health · HTTP 503"),
        "{page}"
    );
    assert!(page.contains("Degraded"), "{page}");

    app.overlays.clear();
    let mut unconfigured = runtime_status(RuntimePhase::Unconfigured, None);
    unconfigured.configured = false;
    unconfigured.params.clear();
    unconfigured.services.clear();
    unconfigured.workspaces.clear();
    let mut app = runtime_app(unconfigured);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(
        page.contains("○ Not configured · add .grazing/runtime.toml"),
        "{page}"
    );
    app.open_runtime_params();
    let toast = app.toast.as_ref().unwrap();
    assert_eq!(
        toast.text,
        "No runtime configured · add .grazing/runtime.toml"
    );
    assert!(matches!(toast.kind, ToastKind::Error));
    app.open_runtime_overlay();
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(
        page.contains("! Not configured · add .grazing/runtime.toml to /tmp/apps"),
        "{page}"
    );
    let items = app.palette_items();
    assert!(items.iter().any(|item| item.label == "Runtime status"));
    assert!(!items.iter().any(|item| item.label == "Switch runtime here"));
}

#[test]
fn runtime_params_prefill_defaults_and_remembered_values() {
    let mut runtime = runtime_status(RuntimePhase::Stopped, None);
    runtime.workspaces[0]
        .params
        .insert("webid".to_string(), "remembered".to_string());
    let mut app = runtime_app(runtime);
    app.open_runtime_params();
    let Some(Overlay::RuntimeParams(state)) = app.overlays.last() else {
        panic!("expected runtime params overlay");
    };
    assert_eq!(state.fields.len(), 1);
    assert_eq!(state.fields[0].input.value, "remembered");
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    let (x, y, width, height) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!((x, y, width, height), (30, 13, 60, 10));
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(page.contains("Switch runtime here · apps/demo"), "{page}");
    assert!(page.contains("Web ID"), "{page}");
    assert!(page.contains("remembered"), "{page}");
    assert!(page.contains("↵ Switch"), "{page}");
    assert!(page.contains("esc Cancel"), "{page}");

    press(&mut app, crossterm::event::KeyCode::Char('!'));
    if let Some(Overlay::RuntimeParams(state)) = app.overlays.last() {
        assert_eq!(state.fields[0].input.value, "remembered!");
    }
    press(&mut app, crossterm::event::KeyCode::Enter);
    if let Some(Overlay::RuntimeParams(state)) = app.overlays.last() {
        assert!(state.submitting);
    }
    app.handle(crate::task::Msg::RuntimeActivateFailed {
        workspace: "abc".to_string(),
        error: "runtime_busy".to_string(),
    });
    if let Some(Overlay::RuntimeParams(state)) = app.overlays.last() {
        assert!(!state.submitting);
        assert_eq!(state.error.as_deref(), Some("runtime_busy"));
    }
    let grid = snapshots::render_grid(&mut app, 120, 36);
    assert!(grid.join("\n").contains("! runtime_busy"));

    press(&mut app, crossterm::event::KeyCode::Enter);
    let status = runtime_status(RuntimePhase::Switching, None);
    app.handle(crate::task::Msg::RuntimeActivateAccepted {
        workspace: "abc".to_string(),
        status,
    });
    assert!(app.overlays.is_empty());
    assert_eq!(app.runtime[0].phase, RuntimePhase::Switching);
}

#[test]
fn runtime_overlay_shows_status_services_and_logs_and_scrolls() {
    let mut app = runtime_app(runtime_status(RuntimePhase::Running, Some(active())));
    app.runtime_logs.insert("/tmp/apps".to_string(), logs());
    app.open_runtime_overlay();
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    let (_, _, width, height) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!(width, 88);
    assert!(height <= 30);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(page.contains("Runtime · apps/demo"), "{page}");
    assert!(page.contains("Status"), "{page}");
    assert!(page.contains("Active apps/demo"), "{page}");
    assert!(page.contains("Params webid=alpha"), "{page}");
    assert!(page.contains("Verify passed"), "{page}");
    assert!(
        page.contains("● web · http://127.0.0.1:5173 · healthy · 12ms"),
        "{page}"
    );
    assert!(page.contains("Log"), "{page}");
    assert!(page.contains("starting web"), "{page}");
    assert!(page.contains("warning: slow start"), "{page}");
    assert!(page.contains("j/k Scroll"), "{page}");
    assert!(page.contains("esc Close"), "{page}");

    press(&mut app, crossterm::event::KeyCode::Char('k'));
    if let Some(Overlay::Runtime(state)) = app.overlays.last() {
        assert!(!state.follow);
        assert!(state.scroll_from_bottom > 0);
    }
    press(&mut app, crossterm::event::KeyCode::Char('G'));
    if let Some(Overlay::Runtime(state)) = app.overlays.last() {
        assert!(state.follow);
        assert_eq!(state.scroll_from_bottom, 0);
    }
    press(&mut app, crossterm::event::KeyCode::Esc);
    assert!(app.overlays.is_empty());

    let mut short = runtime_app(runtime_status(RuntimePhase::Stopped, None));
    short.open_runtime_overlay();
    let (_, buffer, _) = render_colored(&mut short, 120, 36);
    let (_, _, _, height) = modal_box(&buffer, 120, 36).unwrap();
    assert!(height < 30);
}

#[test]
fn stop_runtime_confirm_and_chinese_copy() {
    let mut app = runtime_app(runtime_status(RuntimePhase::Running, Some(active())));
    app.confirm_stop_runtime();
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(page.contains("Stop runtime"), "{page}");
    assert!(page.contains("apps/demo"), "{page}");
    assert!(
        page.contains("Stops the local runtime services for this workspace"),
        "{page}"
    );
    app.apply_confirm();
    assert!(app.overlays.is_empty());

    let mut app = runtime_app(runtime_status(RuntimePhase::Running, Some(active())));
    app.runtime_logs.insert("/tmp/apps".to_string(), logs());
    app.set_language(Language::SimplifiedChinese);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(
        page.contains("● 运行中 apps/demo · 2/2 个服务健康"),
        "{page}"
    );
    assert!(page.contains("运行中"), "{page}");
    app.open_runtime_overlay();
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(page.contains("运行 · apps/demo"), "{page}");
    assert!(page.contains("当前 apps/demo"), "{page}");
    assert!(page.contains("服务"), "{page}");
    assert!(page.contains("日志"), "{page}");
    app.overlays.clear();
    app.open_runtime_params();
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(page.contains("切换到这里运行 · apps/demo"), "{page}");
    assert!(page.contains("切换"), "{page}");
    assert!(page.contains("取消"), "{page}");
}

#[test]
fn runtime_overlay_follow_accepts_new_logs() {
    let mut app = runtime_app(runtime_status(RuntimePhase::Running, Some(active())));
    app.runtime_logs.insert("/tmp/apps".to_string(), logs());
    app.open_runtime_overlay();
    let before = snapshots::render_grid(&mut app, 120, 36);
    assert!(before.iter().any(|row| row.contains("✓ Running apps/demo")));
    app.handle(crate::task::Msg::RuntimeLog(
        grazing_schema::RuntimeLogEvent {
            source: "/tmp/apps".to_string(),
            line: RuntimeLogLine {
                seq: 5,
                at: 5,
                stream: "stdout".to_string(),
                text: "ready on 5173".to_string(),
            },
        },
    ));
    let after = snapshots::render_grid(&mut app, 120, 36);
    assert!(after.iter().any(|row| row.contains("ready on 5173")));
}

pub(super) fn snapshot_running_app() -> App {
    let mut app = runtime_app(runtime_status(RuntimePhase::Running, Some(active())));
    app.runtime_logs.insert("/tmp/apps".to_string(), logs());
    app.focus = Focus::Main;
    app
}

pub(super) fn snapshot_overlay_app() -> App {
    let mut app = snapshot_running_app();
    app.open_runtime_overlay();
    app
}

pub(super) fn snapshot_params_app() -> App {
    let mut app = runtime_app(runtime_status(RuntimePhase::Stopped, None));
    app.focus = Focus::Main;
    app.open_runtime_params();
    app
}

pub(super) fn snapshot_unconfigured_app() -> App {
    let mut runtime = runtime_status(RuntimePhase::Unconfigured, None);
    runtime.configured = false;
    runtime.params.clear();
    runtime.services.clear();
    runtime.workspaces.clear();
    let mut app = runtime_app(runtime);
    app.focus = Focus::Main;
    app
}
