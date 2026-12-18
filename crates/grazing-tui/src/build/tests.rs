use super::{BuildMode, BuildState, BuildStep};
use crate::i18n::Language;
use grazing_schema::Project;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

fn project(name: &str, branch: &str) -> Project {
    Project {
        name: name.to_string(),
        path: PathBuf::from(format!("/tmp/projects/{name}")),
        branch: Some(branch.to_string()),
        changes: 0,
        has_commits: true,
    }
}

fn scanned() -> BuildState {
    let mut state = BuildState::new_create(Path::new("/tmp/projects"));
    let token = state.scan_token;
    state.apply_scan(
        token,
        PathBuf::from("/tmp/projects"),
        vec![project("api", "main"), project("web", "dev")],
    );
    state.selected.insert("api".to_string());
    state.selected.insert("web".to_string());
    state
}

#[test]
fn builds_a_create_job() {
    let mut state = scanned();
    state.chosen_name = Some("demo".to_string());
    state.bases.insert("api".to_string(), "main".to_string());
    state.bases.insert("web".to_string(), "dev".to_string());
    let job = state.job(7, Language::English).unwrap();
    assert_eq!(job.id, 7);
    assert_eq!(job.select_ref.as_deref(), Some("projects/demo"));
    assert_eq!(job.args[0], "create");
    assert!(job.args.contains(&"--dir".to_string()));
    assert!(job.args.contains(&"api=main".to_string()));
    assert!(job.args.contains(&"web=dev".to_string()));
    state.intent.set("add passkey login");
    assert!(
        state
            .job(8, Language::English)
            .unwrap()
            .args
            .contains(&"--intent".to_string())
    );
}

#[test]
fn builds_an_add_job() {
    let mut state = BuildState::new_add(
        Path::new("/tmp/projects"),
        "apps/demo".to_string(),
        HashSet::new(),
    );
    let token = state.scan_token;
    state.apply_scan(
        token,
        PathBuf::from("/tmp/projects"),
        vec![project("db", "main")],
    );
    state.selected.insert("db".to_string());
    state.mode = BuildMode::Add;
    state.step = BuildStep::Bases;
    state.bases.insert("db".to_string(), "main".to_string());
    let job = state.job(3, Language::English).unwrap();
    assert_eq!(job.args[0], "add");
    assert!(job.args.contains(&"apps/demo".to_string()));
    assert!(job.args.contains(&"--dir".to_string()));
    assert_eq!(job.select_ref.as_deref(), Some("apps/demo"));
}

#[test]
fn rejects_an_existing_branch() {
    let mut state = scanned();
    state.step = BuildStep::Name;
    state.name.manual_mode = true;
    state.name.manual.set("demo");
    state.branches.insert(
        "api".to_string(),
        vec!["main".to_string(), "demo".to_string()],
    );
    assert!(state.confirm_name(Language::English).is_err());
}

#[test]
fn filters_and_toggles_projects() {
    let mut state = scanned();
    state.toggle_all();
    assert!(state.selected.is_empty());
    state.filter.set("api");
    let visible = state.visible_projects();
    assert_eq!(visible.len(), 1);
    state.cursor = 0;
    state.toggle_current();
    assert!(state.selected.contains("api"));
}
