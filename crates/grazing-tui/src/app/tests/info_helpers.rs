use super::*;
use crate::data::DiffSnapshot;
use grazing_schema::{FileEntry, Language, ProjectDetails, RemovalPlan, RemovalProject};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use std::time::Instant;

pub(super) fn render_text(app: &mut App, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            crate::ui::render(app, frame);
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn zh() -> Language {
    Language::SimplifiedChinese
}

pub(super) fn has(text: &str, needle: &str) -> bool {
    let strip = |value: &str| {
        value
            .chars()
            .filter(|ch| !ch.is_whitespace())
            .collect::<String>()
    };
    strip(text).contains(&strip(needle))
}

pub(super) fn removal_plan(count: usize, dirty: bool) -> RemovalPlan {
    let projects = (1..=count)
        .map(|index| RemovalProject {
            name: format!("P{index}"),
            source: format!("/tmp/parent/P{index}"),
            worktree: format!("/tmp/home/.grazing/workspace/parent/demo/P{index}"),
            branch: Some("demo".to_string()),
            base: Some("main".to_string()),
            branch_exists: true,
            delete_branch: Some("demo".to_string()),
            changes: if dirty && index == 1 { 2 } else { 0 },
            unpushed: if index == 2 { 1 } else { 0 },
            unmerged: Some(if index == 3 { 2 } else { 0 }),
            present: true,
            branch_in_use: None,
            source_missing: false,
        })
        .collect();
    RemovalPlan {
        workspace: "parent/demo".to_string(),
        id: "abc".to_string(),
        branch: "demo".to_string(),
        path: "/tmp/home/.grazing/workspace/parent/demo".to_string(),
        present: true,
        projects,
    }
}

pub(super) fn app_with_projects(count: usize) -> App {
    let mut app = app_with_snapshot();
    for index in 2..=count {
        app.workspaces[0].projects.push(ProjectDetails {
            name: format!("P{index}"),
            source: format!("/tmp/parent/P{index}"),
            worktree: format!("/tmp/home/.grazing/workspace/parent/demo/P{index}"),
            base: Some("main".to_string()),
            branch: Some("demo".to_string()),
            changes: 0,
            present: true,
        });
    }
    app
}

pub(super) fn app_with_diff(staged: usize) -> App {
    let mut app = app_with_snapshot();
    app.view = View::Changes;
    app.focus = crate::app::Focus::Main;
    app.changes.snapshot = Some(DiffSnapshot {
        files: vec![FileEntry {
            project: "grazing-core".to_string(),
            path: "src/app.rs".to_string(),
            old_path: None,
            status: Default::default(),
            additions: 1,
            deletions: 0,
            binary: false,
            too_large: false,
        }],
        errors: Vec::new(),
        staged,
        bases: Vec::new(),
        untracked: 0,
        untracked_truncated: false,
        loaded_at: Instant::now(),
    });
    app.changes.rebuild();
    app.changes.prepare_patch();
    app
}
