use super::{App, SideRow, nav::workspace_matches};
use crate::app::{Command, View};
use crate::overlay::{ConfirmAction, Overlay};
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
    })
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
fn palette_lists_the_ship_commands() {
    let app = app_with(Some("parent"));
    let items = app.palette_items();
    assert!(items.iter().any(|item| item.label == "ship workspace"));
    assert!(items.iter().any(|item| item.label == "check pull requests"));
    assert!(items.iter().any(|item| item.label == "land pull requests"));
}

#[test]
fn ship_command_opens_a_prefilled_input() {
    let mut app = app_with(Some("parent"));
    app.execute(Command::ShipWorkspace);
    match app.overlays.last() {
        Some(Overlay::Input(input)) => {
            assert_eq!(input.action.primary(), "ship");
            assert_eq!(input.input.value, "try the dashboard");
            assert_eq!(input.label, "commit message");
        }
        _ => panic!("expected a ship input overlay"),
    }
}

#[test]
fn land_command_opens_a_confirmation() {
    let mut app = app_with(Some("parent"));
    app.execute(Command::LandWorkspace);
    match app.overlays.last() {
        Some(Overlay::Confirm(confirm)) => {
            assert!(matches!(confirm.action, ConfirmAction::Land { .. }));
            assert!(!confirm.danger);
        }
        _ => panic!("expected a land confirmation overlay"),
    }
}

#[test]
fn ship_view_is_in_the_tab_cycle() {
    assert_eq!(View::Ship.index(), 3);
    assert_eq!(View::Ship.label(), "ship");
    assert_eq!(View::Activity.next(), View::Ship);
    assert_eq!(View::Ship.next(), View::Overview);
    assert_eq!(View::Overview.previous(), View::Ship);
}

#[test]
fn renders_a_runtime_status_bar_above_the_tabs() {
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
    let status = (0..100)
        .map(|x| buffer[(x, 0)].symbol())
        .collect::<String>();
    let tabs = (0..100)
        .map(|x| buffer[(x, 1)].symbol())
        .collect::<String>();
    assert!(status.contains("mem 42 MB rss"), "{status}");
    assert!(status.contains("disk 3 GB"), "{status}");
    assert!(tabs.contains("overview"), "{tabs}");
}
