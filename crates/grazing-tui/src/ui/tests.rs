use crate::app::{App, Focus, Toast, ToastKind, View};
use crate::build::BuildState;
use crate::data::{DiffSnapshot, Snapshot};
use crate::hit::{Hit, HitAction};
use crate::overlay::{ConfirmAction, ConfirmOverlay, Overlay, PickerKind, PickerOverlay};
use crate::theme::Theme;
use grazing_client::Client;
use grazing_schema::{
    AgentTool, CommitInfo, FileEntry, Language, Project, ProjectDetails, ProjectStatus,
    Registration, RemovalPlan, RemovalProject, StatusSummary, WorkspaceDetails,
};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use std::time::Instant;

fn client() -> Client {
    Client::new(Registration {
        version: env!("CARGO_PKG_VERSION").to_string(),
        url: "http://127.0.0.1:1".to_string(),
        pid: 1,
        token: "test".to_string(),
        started_at: 0,
        executable: None,
    })
}

fn workspace() -> WorkspaceDetails {
    let project = |name: &str, changes: usize| ProjectDetails {
        name: name.to_string(),
        source: format!("/tmp/apps/{name}"),
        worktree: format!("/tmp/home/.grazing/workspace/apps/demo/{name}"),
        base: Some("main".to_string()),
        branch: Some("demo".to_string()),
        changes,
        present: true,
    };
    WorkspaceDetails {
        id: "abc".to_string(),
        reference: "apps/demo".to_string(),
        name: "demo".to_string(),
        group: Some("apps".to_string()),
        source: "/tmp/apps".to_string(),
        path: "/tmp/home/.grazing/workspace/apps/demo".to_string(),
        branch: "demo".to_string(),
        intent: Some("polish the dashboard typography and spacing".to_string()),
        agents: true,
        created_at: 0,
        updated_at: 0,
        projects: vec![project("grazing-core", 4), project("grazing-web", 1)],
    }
}

fn sample_app() -> App {
    let details = workspace();
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut app = App::new(vec![details.clone()], tx, client());
    app.project = Some("grazing-core".to_string());
    let status = |name: &str, dirty: usize| ProjectStatus {
        name: name.to_string(),
        source: format!("/tmp/apps/{name}"),
        worktree: format!("/tmp/home/.grazing/workspace/apps/demo/{name}"),
        branch: Some("demo".to_string()),
        base: Some("main".to_string()),
        present: true,
        dirty,
        staged: 1,
        unstaged: dirty.saturating_sub(1),
        untracked: 1,
        conflicts: if name == "grazing-core" { 1 } else { 0 },
        ahead: Some(2),
        behind: Some(1),
        unpushed: Some(1),
        last_commit: Some(CommitInfo {
            hash: "0123456789abcdef".to_string(),
            subject: "polish the dashboard".to_string(),
            timestamp: 1,
        }),
        error: None,
        base_error: None,
        resolved_base: None,
    };
    let snapshot = Snapshot {
        projects: vec![status("grazing-core", 4), status("grazing-web", 1)],
        summary: StatusSummary {
            projects: 2,
            missing: 0,
            dirty: 5,
            conflicts: 1,
            ahead: 4,
            behind: 1,
            unpushed: 2,
        },
        loaded_at: Instant::now(),
    };
    app.snapshots.insert("abc".to_string(), snapshot);
    app
}

fn app_with_diff() -> App {
    let mut app = sample_app();
    app.view = View::Changes;
    app.focus = Focus::Main;
    app.changes.snapshot = Some(DiffSnapshot {
        files: vec![
            FileEntry {
                project: "grazing-core".to_string(),
                path: "src/very_long_module_name/dashboard_layout.rs".to_string(),
                old_path: None,
                status: Default::default(),
                additions: 12,
                deletions: 3,
                binary: false,
                too_large: false,
            },
            FileEntry {
                project: "grazing-core".to_string(),
                path: "README.md".to_string(),
                old_path: None,
                status: Default::default(),
                additions: 1,
                deletions: 0,
                binary: false,
                too_large: false,
            },
        ],
        errors: Vec::new(),
        staged: 2,
        bases: Vec::new(),
        untracked: 0,
        untracked_truncated: false,
        loaded_at: Instant::now(),
    });
    app.changes.rebuild();
    while app.changes.current_file().is_none() && app.changes.cursor + 1 < app.changes.rows.len() {
        app.changes.move_cursor(1);
    }
    app.changes.prepare_patch();
    app.changes.patch_text = Some(
        [
            "diff --git a/src/lib.rs b/src/lib.rs",
            "index 1111111..2222222 100644",
            "--- a/src/lib.rs",
            "+++ b/src/lib.rs",
            "@@ -1,3 +1,3 @@",
            " context line",
            "-old line",
            "+new line",
        ]
        .join("\n"),
    );
    app.changes.patch_loading = false;
    app
}

fn render(app: &mut App, width: u16, height: u16) -> (Vec<String>, Buffer, Vec<Hit>) {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut hits = Vec::new();
    terminal
        .draw(|frame| {
            hits = crate::ui::render(app, frame);
        })
        .unwrap();
    let buffer = terminal.backend().buffer().clone();
    let rows = (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect();
    (rows, buffer, hits)
}

fn render_colored(app: &mut App, width: u16, height: u16) -> (Vec<String>, Buffer, Vec<Hit>) {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut hits = Vec::new();
    terminal
        .draw(|frame| {
            hits = crate::ui::render_frame(app, frame);
        })
        .unwrap();
    let buffer = terminal.backend().buffer().clone();
    let rows = (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect();
    (rows, buffer, hits)
}

fn text(rows: &[String]) -> String {
    rows.join("\n")
}

fn compact(value: &str) -> String {
    value.chars().filter(|ch| !ch.is_whitespace()).collect()
}

fn has(value: &str, needle: &str) -> bool {
    compact(value).contains(&compact(needle))
}

fn modal_box(buffer: &Buffer, width: u16, height: u16) -> Option<(u16, u16, u16, u16)> {
    for y in 0..height {
        for x in 0..width {
            if buffer[(x, y)].symbol() == "┌" {
                let right = (x + 1..width).find(|&rx| buffer[(rx, y)].symbol() == "┐")?;
                let bottom = (y + 1..height).find(|&by| buffer[(x, by)].symbol() == "└")?;
                return Some((x, y, right - x + 1, bottom - y + 1));
            }
        }
    }
    None
}

fn hit_rect(hits: &[Hit], action: HitAction) -> Rect {
    hits.iter()
        .find(|hit| hit.action == action)
        .map(|hit| hit.rect)
        .expect("hit is missing")
}

fn press(app: &mut App, code: crossterm::event::KeyCode) {
    crate::keys::key(
        app,
        crossterm::event::KeyEvent::new(code, crossterm::event::KeyModifiers::NONE),
    );
}

mod layout;
mod overlays;
mod resilience;
mod snapshots;
mod views;
