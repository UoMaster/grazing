use super::{App, SideRow, nav::workspace_matches};
use crate::registry::{Registry, WorkspaceRecord};
use std::path::PathBuf;

fn app_with(group: Option<&str>) -> App {
    let record = WorkspaceRecord {
        id: "abc".to_string(),
        name: "demo".to_string(),
        group: group.map(str::to_string),
        source: PathBuf::from("/tmp/parent"),
        branch: "demo".to_string(),
        intent: Some("try the dashboard".to_string()),
        path: PathBuf::from("/tmp/home/.grazing/workspace/parent/demo"),
        created_at: 0,
        updated_at: 0,
        projects: Vec::new(),
    };
    let registry = Registry {
        version: 1,
        workspaces: vec![record],
    };
    let (tx, _rx) = std::sync::mpsc::channel();
    App::new(registry, tx)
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
    let mut other = app.registry.workspaces[0].clone();
    other.id = "def".to_string();
    other.name = "other".to_string();
    other.group = Some("elsewhere".to_string());
    app.registry.workspaces.push(other);
    app.workspaces = app
        .registry
        .workspaces
        .iter()
        .map(|record| crate::tui::data::from_record(record, false))
        .collect();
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
