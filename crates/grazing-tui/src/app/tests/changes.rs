use super::*;
use crate::app::Changes;
use crate::data::DiffSnapshot;
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::tree::TreeRow;
use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use grazing_schema::FileEntry;
use ratatui::layout::Rect;
use std::time::Instant;

fn file(project: &str, path: &str) -> FileEntry {
    FileEntry {
        project: project.to_string(),
        path: path.to_string(),
        old_path: None,
        status: Default::default(),
        additions: 2,
        deletions: 1,
        binary: false,
        too_large: false,
    }
}

fn app_with_diff(files: Vec<FileEntry>) -> App {
    let mut app = app_with_snapshot();
    app.view = View::Changes;
    app.focus = crate::app::Focus::Main;
    app.changes.snapshot = Some(DiffSnapshot {
        files,
        errors: Vec::new(),
        staged: 0,
        bases: Vec::new(),
        untracked: 0,
        untracked_truncated: false,
        loaded_at: std::time::Instant::now(),
    });
    app.changes.rebuild();
    app.changes.prepare_patch();
    app
}

fn default_files() -> Vec<FileEntry> {
    vec![
        file("grazing-core", "src/app.rs"),
        file("grazing-core", "src/nested/mod.rs"),
        file("grazing-core", "README.md"),
    ]
}

fn render(app: &mut App, width: u16, height: u16) -> (Vec<String>, Vec<Hit>) {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut hits = Vec::new();
    terminal
        .draw(|frame| {
            hits = crate::ui::render(app, frame);
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    let rows = (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect();
    (rows, hits)
}

fn hit_rect(hits: &[Hit], area: ScrollArea) -> Rect {
    hits.iter()
        .find(|hit| hit.action == HitAction::Scroll(area))
        .expect("scroll area missing")
        .rect
}

fn wheel(app: &mut App, hits: Vec<Hit>, area: ScrollArea, down: bool) {
    let rect = hit_rect(&hits, area);
    app.hits = hits;
    let event = MouseEvent {
        kind: if down {
            MouseEventKind::ScrollDown
        } else {
            MouseEventKind::ScrollUp
        },
        column: rect.x + 1,
        row: rect.y + 1,
        modifiers: KeyModifiers::NONE,
    };
    crate::keys::mouse(app, event);
}

#[test]
fn renders_a_collapsible_file_tree() {
    let mut app = app_with_diff(default_files());
    let (rows, _) = render(&mut app, 120, 30);
    let text = rows.join("\n");
    assert!(text.contains("▾ grazing-core"), "{text}");
    assert!(text.contains("src"), "{text}");
    assert!(text.contains("app.rs"), "{text}");
    assert!(text.contains("README.md"), "{text}");
    assert!(!text.contains("src/app.rs"), "{text}");
    assert!(text.contains("Select a file to view patch"), "{text}");
    crate::keys::key(&mut app, key(KeyCode::Char('j')));
    assert_eq!(
        app.changes.current_dir().map(|dir| dir.title.as_str()),
        Some("grazing-core/src")
    );
    crate::keys::key(&mut app, key(KeyCode::Enter));
    assert!(app.changes.collapsed.contains("grazing-core\0src"));
    let (rows, _) = render(&mut app, 120, 30);
    let text = rows.join("\n");
    assert!(text.contains("▸ src"), "{text}");
    assert!(text.contains("README.md"), "{text}");
    assert!(!text.contains("app.rs"), "{text}");
    assert!(!text.contains("mod.rs"), "{text}");
    crate::keys::key(&mut app, key(KeyCode::Enter));
    let (rows, _) = render(&mut app, 120, 30);
    let text = rows.join("\n");
    assert!(text.contains("app.rs"), "{text}");
    assert!(text.contains("mod.rs"), "{text}");
}

#[test]
fn mouse_wheel_scrolls_the_tree_without_moving_selection() {
    let files = (0..20)
        .map(|index| file("grazing-core", &format!("src/file{index}.rs")))
        .collect::<Vec<_>>();
    let mut app = app_with_diff(files);
    let (_, hits) = render(&mut app, 120, 18);
    let cursor = app.changes.cursor;
    wheel(&mut app, hits, ScrollArea::Files, true);
    assert_eq!(app.changes.cursor, cursor);
    assert_eq!(app.changes.scroll, 3);
    let (_, hits) = render(&mut app, 120, 18);
    wheel(&mut app, hits, ScrollArea::Files, false);
    assert_eq!(app.changes.cursor, cursor);
    assert_eq!(app.changes.scroll, 0);
}

#[test]
fn wheel_over_patch_scrolls_without_stealing_focus() {
    let mut app = app_with_diff(default_files());
    app.changes.move_cursor(3);
    app.changes.patch_text = Some(
        (0..60)
            .map(|index| format!("+line {index}"))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    app.changes.patch_loading = false;
    let (_, hits) = render(&mut app, 120, 30);
    wheel(&mut app, hits, ScrollArea::Patch, true);
    assert_eq!(app.changes.patch_scroll, 3);
    assert!(!app.changes.patch_focus);
}

#[test]
fn enter_focuses_patch_without_hiding_the_tree() {
    let mut app = app_with_diff(default_files());
    app.changes.move_cursor(3);
    crate::keys::key(&mut app, key(KeyCode::Enter));
    assert!(app.changes.patch_focus);
    let (rows, _) = render(&mut app, 120, 30);
    let text = rows.join("\n");
    assert!(text.contains("README.md"), "{text}");
    assert!(text.contains("app.rs"), "{text}");
    assert!(text.contains("grazing-core/src/nested/mod.rs"), "{text}");
    crate::keys::key(&mut app, key(KeyCode::Esc));
    assert!(!app.changes.patch_focus);
}

#[test]
fn fullscreen_hides_chrome_and_escape_restores_it() {
    let mut app = app_with_diff(default_files());
    let (rows, _) = render(&mut app, 120, 30);
    let text = rows.join("\n");
    assert_eq!(rows[0].trim(), "grazing");
    assert!(text.contains("Overview"), "{text}");
    crate::keys::key(&mut app, key(KeyCode::Char('f')));
    assert!(app.changes.fullscreen);
    let (rows, _) = render(&mut app, 120, 30);
    let text = rows.join("\n");
    assert!(!rows[0].trim().eq("grazing"));
    assert!(rows[0].trim().is_empty(), "{}", rows[0]);
    assert!(rows[1].contains("Working"), "{}", rows[1]);
    assert!(!text.contains("Overview"), "{text}");
    assert!(text.contains("README.md"), "{text}");
    assert!(text.contains("Working"), "{text}");
    crate::keys::key(&mut app, key(KeyCode::Esc));
    assert!(!app.changes.fullscreen);
    let (rows, _) = render(&mut app, 120, 30);
    assert_eq!(rows[0].trim(), "grazing");
    crate::keys::key(&mut app, key(KeyCode::Char('f')));
    crate::keys::key(&mut app, key(KeyCode::Char('1')));
    assert_eq!(app.view, View::Overview);
    assert!(!app.changes.fullscreen);
}

#[test]
fn clicking_header_button_toggles_fullscreen() {
    let mut app = app_with_diff(default_files());
    let (_, hits) = render(&mut app, 120, 30);
    let rect = hits
        .iter()
        .find(|hit| hit.action == HitAction::ToggleFullscreen)
        .expect("fullscreen button missing")
        .rect;
    app.hits = hits;
    let event = MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: rect.x + 1,
        row: rect.y,
        modifiers: KeyModifiers::NONE,
    };
    let down = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        ..event
    };
    crate::keys::mouse(&mut app, down);
    crate::keys::mouse(&mut app, event);
    assert!(app.changes.fullscreen);
}

fn entry(project: &str, path: &str) -> FileEntry {
    FileEntry {
        project: project.to_string(),
        path: path.to_string(),
        old_path: None,
        status: Default::default(),
        additions: 1,
        deletions: 1,
        binary: false,
        too_large: false,
    }
}

fn changes_from(rows: Vec<FileEntry>) -> Changes {
    let mut changes = Changes::new();
    changes.snapshot = Some(DiffSnapshot {
        files: rows,
        errors: Vec::new(),
        staged: 0,
        bases: Vec::new(),
        untracked: 0,
        untracked_truncated: false,
        loaded_at: Instant::now(),
    });
    changes.rebuild();
    changes
}

fn changes() -> Changes {
    changes_from(vec![
        entry("api", "src/app.rs"),
        entry("api", "src/nested/mod.rs"),
        entry("api", "README.md"),
        entry("web", "src/main.ts"),
    ])
}

#[test]
fn builds_a_project_tree_with_directories_first() {
    let changes = changes();
    let labels = changes
        .rows
        .iter()
        .map(|row| match row {
            TreeRow::Dir(dir) => format!("d{}:{}", dir.depth, dir.label),
            TreeRow::File(file) => format!("f{}:{}", file.depth, file.label),
        })
        .collect::<Vec<_>>();
    assert_eq!(
        labels,
        vec![
            "d0:api",
            "d1:src",
            "d2:nested",
            "f3:mod.rs",
            "f2:app.rs",
            "f1:README.md",
            "d0:web",
            "d1:src",
            "f2:main.ts",
        ]
    );
    let TreeRow::Dir(api) = &changes.rows[0] else {
        panic!("expected project root");
    };
    assert_eq!(api.files, 3);
    assert_eq!(api.additions, 3);
}

#[test]
fn collapsing_a_directory_hides_children_and_keeps_cursor_on_it() {
    let mut changes = changes();
    changes.move_cursor(3);
    assert!(matches!(changes.rows[changes.cursor], TreeRow::File(_)));
    changes.toggle_dir_at(2);
    assert!(matches!(changes.rows[2], TreeRow::Dir(_)));
    assert_eq!(changes.cursor, 2);
    assert!(
        !changes
            .rows
            .iter()
            .any(|row| matches!(row, TreeRow::File(file) if file.label == "mod.rs"))
    );
    changes.toggle_dir_at(2);
    assert!(
        changes
            .rows
            .iter()
            .any(|row| matches!(row, TreeRow::File(file) if file.label == "mod.rs"))
    );
}

#[test]
fn compacts_single_child_directory_chains() {
    let changes = changes_from(vec![
        entry(
            "api",
            "src/zhi_agents/api/routes/agents/low_code_plus/apis/skill.py",
        ),
        entry("api", "src/zhi_agents/api/routes/agents/other.py"),
    ]);
    let labels = changes
        .rows
        .iter()
        .map(|row| match row {
            TreeRow::Dir(dir) => format!("d{}:{}", dir.depth, dir.label),
            TreeRow::File(file) => format!("f{}:{}", file.depth, file.label),
        })
        .collect::<Vec<_>>();
    assert_eq!(
        labels,
        vec![
            "d0:api",
            "d1:src/zhi_agents/api/routes/agents",
            "d2:low_code_plus/apis",
            "f3:skill.py",
            "f2:other.py",
        ]
    );
    let TreeRow::Dir(dir) = &changes.rows[1] else {
        panic!("expected directory");
    };
    assert_eq!(dir.title, "api/src/zhi_agents/api/routes/agents");
    assert_eq!(dir.key, "api\0src/zhi_agents/api/routes/agents");
    assert_eq!(dir.files, 2);
}

#[test]
fn collapsing_a_compacted_chain_hides_its_children() {
    let mut changes = changes_from(vec![entry(
        "api",
        "src/zhi_agents/api/routes/agents/apis/skill.py",
    )]);
    changes.move_cursor(1);
    assert_eq!(
        changes.current_dir().map(|dir| dir.label.as_str()),
        Some("src/zhi_agents/api/routes/agents/apis")
    );
    changes.toggle_dir_at(1);
    assert!(
        changes
            .collapsed
            .contains("api\0src/zhi_agents/api/routes/agents/apis")
    );
    assert_eq!(changes.rows.len(), 2);
    assert!(
        !changes
            .rows
            .iter()
            .any(|row| matches!(row, TreeRow::File(_)))
    );
    changes.toggle_dir_at(1);
    assert_eq!(changes.rows.len(), 3);
}

#[test]
fn fold_keys_move_between_parent_and_children() {
    let mut changes = changes();
    changes.move_cursor(1);
    assert_eq!(
        changes.current_dir().map(|dir| dir.label.as_str()),
        Some("src")
    );
    changes.fold_right();
    assert_eq!(
        changes.current_dir().map(|dir| dir.label.as_str()),
        Some("nested")
    );
    changes.fold_left();
    assert_eq!(
        changes.current_dir().map(|dir| dir.label.as_str()),
        Some("nested")
    );
    changes.fold_left();
    assert_eq!(
        changes.current_dir().map(|dir| dir.label.as_str()),
        Some("src")
    );
    changes.fold_left();
    assert_eq!(
        changes.current_dir().map(|dir| dir.label.as_str()),
        Some("src")
    );
    changes.fold_left();
    assert_eq!(
        changes.current_dir().map(|dir| dir.label.as_str()),
        Some("api")
    );
    changes.fold_right();
    assert_eq!(
        changes.current_dir().map(|dir| dir.label.as_str()),
        Some("src")
    );
}

#[test]
fn wheel_scrolls_without_touching_cursor() {
    let mut changes = changes();
    changes.view_rows = 3;
    changes.move_cursor(2);
    let cursor = changes.cursor;
    changes.scroll_rows(4);
    assert_eq!(changes.cursor, cursor);
    assert_eq!(changes.scroll, 4);
    changes.clamp_scroll(3);
    assert_eq!(changes.cursor, cursor);
    assert_eq!(changes.scroll, 4);
    changes.scroll_rows(-10);
    assert_eq!(changes.scroll, 0);
}

#[test]
fn workspaces_clear_collapse_and_fullscreen() {
    let mut changes = changes();
    changes.collapsed.insert("api".to_string());
    changes.fullscreen = true;
    changes.reset();
    assert!(changes.fullscreen);
    assert!(changes.collapsed.contains("api"));
    changes.reset_workspace();
    assert!(!changes.fullscreen);
    assert!(changes.collapsed.is_empty());
    assert!(changes.project.is_none());
}

#[test]
fn dragging_the_divider_resizes_the_file_tree() {
    let mut app = app_with_diff(default_files());
    let (_, hits) = render(&mut app, 120, 30);
    let divider = hits
        .iter()
        .find(|hit| hit.action == HitAction::ResizeList)
        .expect("divider missing")
        .rect;
    let initial = app.changes.list_width(app.changes.body_width);
    app.hits = hits;
    let event = |kind, column| MouseEvent {
        kind,
        column,
        row: divider.y + 1,
        modifiers: KeyModifiers::NONE,
    };
    crate::keys::mouse(
        &mut app,
        event(MouseEventKind::Down(MouseButton::Left), divider.x),
    );
    crate::keys::mouse(
        &mut app,
        event(MouseEventKind::Drag(MouseButton::Left), divider.x + 12),
    );
    assert_eq!(app.changes.list_width(app.changes.body_width), initial + 12);
    let (_, hits) = render(&mut app, 120, 30);
    let moved = hits
        .iter()
        .find(|hit| hit.action == HitAction::ResizeList)
        .expect("divider missing")
        .rect;
    assert_eq!(moved.x, divider.x + 12);
    app.hits = hits;
    crate::keys::mouse(
        &mut app,
        event(MouseEventKind::Up(MouseButton::Left), moved.x),
    );
    crate::keys::mouse(
        &mut app,
        event(MouseEventKind::Down(MouseButton::Left), moved.x),
    );
    crate::keys::mouse(&mut app, event(MouseEventKind::Drag(MouseButton::Left), 0));
    assert_eq!(app.changes.list_width(app.changes.body_width), 24);
}
