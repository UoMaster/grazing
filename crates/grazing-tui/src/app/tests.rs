use super::{App, SideRow, nav::workspace_matches};
use crate::app::{Command, View};
use crate::overlay::Overlay;
use crossterm::event::KeyCode;

mod agents;
mod changes;
mod info_helpers;
mod patch;
mod preview;
mod removal;
mod settings;
mod update;
use grazing_client::Client;
use grazing_schema::Registration;
use grazing_schema::WorkspaceDetails;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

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

fn key(code: crossterm::event::KeyCode) -> crossterm::event::KeyEvent {
    crossterm::event::KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
}

fn app_with(group: Option<&str>) -> App {
    let details = WorkspaceDetails {
        id: "abc".to_string(),
        reference: group
            .map(|group| format!("{group}/demo"))
            .unwrap_or_else(|| "demo".to_string()),
        name: "demo".to_string(),
        group: group.map(str::to_string),
        source: "/tmp/parent".to_string(),
        path: "/tmp/home/.grazing/workspace/parent/demo".to_string(),
        branch: "demo".to_string(),
        intent: Some("try the dashboard".to_string()),
        agents: false,
        created_at: 0,
        updated_at: 0,
        projects: Vec::new(),
    };
    let (tx, _rx) = std::sync::mpsc::channel();
    App::new(vec![details], tx, client())
}

#[test]
fn hides_a_single_group_header() {
    let app = app_with(Some("parent"));
    let rows = app.sidebar_rows();
    assert_eq!(rows.len(), 1);
    assert!(matches!(&rows[0], SideRow::Workspace(id) if id == "abc"));
}

#[test]
fn keeps_group_headers_for_several_groups() {
    let mut app = app_with(Some("parent"));
    let mut other = app.workspaces[0].clone();
    other.id = "def".to_string();
    other.name = "other".to_string();
    other.reference = "elsewhere/other".to_string();
    other.group = Some("elsewhere".to_string());
    app.workspaces.push(other);
    let rows = app.sidebar_rows();
    assert!(rows.iter().any(|row| matches!(row, SideRow::Group(_))));
}

#[test]
fn matches_intent_and_projects() {
    let app = app_with(Some("parent"));
    let details = &app.workspaces[0];
    assert!(workspace_matches(details, "dashboard"));
    assert!(workspace_matches(details, "parent/demo"));
    assert!(!workspace_matches(details, "missing"));
}

#[test]
fn palette_lists_workspace_commands() {
    let app = app_with(Some("parent"));
    let items = app.palette_items();
    assert!(items.iter().any(|item| item.label == "New workspace"));
    assert!(
        items
            .iter()
            .any(|item| item.label == "Attach to agent tool")
    );
    assert!(items.iter().any(|item| item.label == "Run command"));
    assert!(!items.iter().any(|item| item.label.contains("ship")
        || item.label.contains("sync")
        || item.label.contains("pull request")));
}

#[test]
fn views_cycle_through_overview_changes_and_activity() {
    assert_eq!(View::Overview.index(), 0);
    assert_eq!(View::Changes.index(), 1);
    assert_eq!(View::Activity.index(), 2);
    assert_eq!(View::Activity.label(), "Activity");
    assert_eq!(View::Activity.next(), View::Overview);
    assert_eq!(View::Overview.previous(), View::Activity);
    assert_eq!(View::Changes.previous(), View::Overview);
}

#[test]
fn run_command_opens_an_input() {
    let mut app = app_with(Some("parent"));
    app.execute(Command::Run);
    match app.overlays.last() {
        Some(Overlay::Input(input)) => {
            assert_eq!(input.action.primary(), "Run");
            assert_eq!(input.label, "Command");
        }
        _ => panic!("expected a run input overlay"),
    }
}

#[test]
fn renders_a_left_aligned_logo_bar_above_the_tabs() {
    let mut app = app_with(Some("parent"));
    let backend = TestBackend::new(100, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            crate::ui::render(&mut app, frame);
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    let row = |y: u16| {
        (0..100)
            .map(|x| buffer[(x, y)].symbol())
            .collect::<String>()
    };
    let logo = row(0);
    assert_eq!(logo.trim(), "grazing");
    assert_eq!(logo.find("grazing"), Some(1));
    let tabs = row(1);
    assert!(tabs.contains("Overview"), "{tabs}");
}

#[test]
fn puts_memory_and_disk_in_the_sidebar_foot() {
    let mut app = app_with(Some("parent"));
    app.stats_ready = true;
    app.disk_ready = true;
    app.usage.runtime.rss = 42 * 1024 * 1024;
    app.usage.disk.total = 3 * 1024 * 1024 * 1024;
    let backend = TestBackend::new(100, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            crate::ui::render(&mut app, frame);
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    let foot = (0..22)
        .map(|x| buffer[(x, 29)].symbol())
        .collect::<String>();
    assert!(foot.contains("Mem 42 MB"), "{foot}");
    assert!(foot.contains("Disk 3 GB"), "{foot}");
}

#[test]
fn hides_and_shows_the_sidebar_by_width() {
    let mut app = app_with(Some("parent"));
    assert_eq!(app.sidebar_width(80), 0);
    assert!(app.sidebar_width(100) > 0);
    app.sidebar_override = Some(true);
    assert!(app.sidebar_width(80) > 0);
    app.sidebar_override = Some(false);
    assert_eq!(app.sidebar_width(120), 0);
}

fn app_with_snapshot() -> App {
    use crate::data::Snapshot;
    use grazing_schema::{ProjectDetails, ProjectStatus, StatusSummary};
    let mut app = app_with(None);
    let project = ProjectDetails {
        name: "grazing-core".to_string(),
        source: "/tmp/parent".to_string(),
        worktree: "/tmp/parent/grazing-core".to_string(),
        base: Some("main".to_string()),
        branch: Some("demo".to_string()),
        changes: 4,
        present: true,
    };
    app.workspaces[0].projects.push(project.clone());
    app.project = Some(project.name.clone());
    let snapshot = Snapshot {
        details: app.workspaces[0].clone(),
        projects: vec![ProjectStatus {
            name: project.name.clone(),
            source: project.source.clone(),
            worktree: project.worktree.clone(),
            branch: project.branch.clone(),
            base: project.base.clone(),
            present: true,
            dirty: 4,
            staged: 2,
            unstaged: 2,
            untracked: 0,
            conflicts: 1,
            ahead: Some(3),
            behind: Some(1),
            unpushed: Some(2),
            last_commit: None,
            error: None,
            base_error: None,
        }],
        summary: StatusSummary {
            projects: 1,
            missing: 0,
            dirty: 4,
            conflicts: 1,
            ahead: 3,
            behind: 1,
            unpushed: 2,
        },
        loaded_at: std::time::Instant::now(),
    };
    app.snapshots.insert("abc".to_string(), snapshot);
    app
}

#[test]
fn keeps_git_status_columns_visible_on_a_narrow_terminal() {
    let mut app = app_with_snapshot();
    for (width, height) in [(60, 20), (80, 24), (120, 40)] {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                crate::ui::render(&mut app, frame);
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let text = (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Changes"), "{width}x{height}\n{text}");
        assert!(text.contains("Sync"), "{width}x{height}\n{text}");
        assert!(text.contains("Pull"), "{width}x{height}\n{text}");
        assert!(text.contains("Push"), "{width}x{height}\n{text}");
        assert!(text.contains("grazing-core"), "{width}x{height}\n{text}");
    }
}

#[test]
fn renders_every_view_on_the_smallest_terminal() {
    let mut app = app_with_snapshot();
    for view in [View::Overview, View::Changes, View::Activity] {
        app.view = view;
        for (width, height) in [(40, 10), (44, 12), (64, 16)] {
            let backend = TestBackend::new(width, height);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal
                .draw(|frame| {
                    crate::ui::render(&mut app, frame);
                })
                .unwrap();
        }
    }
}

#[test]
fn activates_a_hit_on_mouse_release() {
    use crate::hit::HitAction;
    use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut app = app_with_snapshot();
    let backend = TestBackend::new(100, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut hits = Vec::new();
    terminal
        .draw(|frame| {
            hits = crate::ui::render(&mut app, frame);
        })
        .unwrap();
    let tab = hits
        .iter()
        .find(|hit| matches!(hit.action, HitAction::Tab(View::Activity)))
        .unwrap()
        .rect;
    app.hits = hits;
    let mouse = |kind| MouseEvent {
        kind,
        column: tab.x,
        row: tab.y,
        modifiers: KeyModifiers::NONE,
    };
    crate::keys::mouse(&mut app, mouse(MouseEventKind::Down(MouseButton::Left)));
    assert_eq!(app.view, View::Overview);
    crate::keys::mouse(&mut app, mouse(MouseEventKind::Up(MouseButton::Left)));
    assert_eq!(app.view, View::Activity);
}

#[test]
fn brightens_the_tab_under_the_pointer() {
    use crate::hit::HitAction;
    let mut app = app_with_snapshot();
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut hits = Vec::new();
    terminal
        .draw(|frame| {
            hits = crate::ui::render(&mut app, frame);
        })
        .unwrap();
    let tab = hits
        .iter()
        .find(|hit| matches!(hit.action, HitAction::Tab(View::Changes)))
        .unwrap()
        .rect;
    let plain = terminal.backend().buffer().clone();
    app.hits = hits;
    app.mouse = (tab.x + 1, tab.y);
    terminal
        .draw(|frame| {
            crate::ui::render(&mut app, frame);
        })
        .unwrap();
    let hovered = terminal.backend().buffer();
    let plain_cell = &plain[(tab.x + 1, tab.y)];
    let hovered_cell = &hovered[(tab.x + 1, tab.y)];
    assert!(
        plain_cell.bg != hovered_cell.bg || plain_cell.modifier != hovered_cell.modifier,
        "hover did not change the tab style"
    );
}

#[test]
fn paints_and_captures_a_dragged_selection() {
    let mut app = app_with_snapshot();
    let backend = TestBackend::new(100, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            crate::ui::render(&mut app, frame);
        })
        .unwrap();
    let plain = terminal.backend().buffer().clone();
    app.mouse_state.press(60, 5, None);
    app.mouse_state.drag(70, 6);
    terminal
        .draw(|frame| {
            crate::ui::render(&mut app, frame);
        })
        .unwrap();
    let selected = terminal.backend().buffer();
    let plain_cell = &plain[(65, 5)];
    let selected_cell = &selected[(65, 5)];
    assert!(
        plain_cell.bg != selected_cell.bg || plain_cell.modifier != selected_cell.modifier,
        "selection did not change the cell style"
    );
    assert!(!app.mouse_state.text.is_empty());
}

#[test]
fn theme_preview_restores_the_original_on_cancel() {
    let mut app = app_with(None);
    let original = app.theme;
    app.open_theme();
    app.theme_move(1);
    assert_ne!(app.theme, original);
    app.theme_cancel();
    assert_eq!(app.theme, original);
}

#[test]
fn theme_config_resolves_before_the_first_frame() {
    let mut app = app_with(None);
    let config = crate::theme::ThemeConfig {
        name: Some("nord".to_string()),
        ..crate::theme::ThemeConfig::default()
    };
    app.apply_theme_config(config, Vec::new());
    assert_eq!(app.theme_name, "nord");
    assert_eq!(app.theme.accent, ratatui::style::Color::Rgb(136, 192, 208));
}

#[test]
fn renders_the_theme_picker() {
    let mut app = app_with_snapshot();
    app.open_theme();
    for (width, height) in [(40, 10), (64, 16), (120, 40)] {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                crate::ui::render(&mut app, frame);
            })
            .unwrap();
    }
}
