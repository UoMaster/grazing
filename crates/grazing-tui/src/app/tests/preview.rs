use super::info_helpers::*;
use super::*;
use crate::build::{BuildMode, BuildState, BuildStep};
use crate::data::DiffMode;
use crate::data::{DiffSnapshot, Snapshot};
use crate::hit::HitAction;
use crate::overlay::ConfirmAction;
use crate::overlay::{AgentStep, Overlay};
use crate::task::Msg;
use grazing_schema::{
    AgentPreview, AgentTool, BuildConflict, BuildPreview, BuildPreviewProject, Language, Project,
    ProjectDetails, ProjectStatus, StatusSummary, WorkspaceDetails,
};
use std::time::{Duration, Instant};

#[test]
fn build_preview_shows_plan_and_blocks_conflicts() {
    let mut app = app_with_snapshot();
    let dir = std::path::PathBuf::from("/tmp/parent");
    let mut state = BuildState::new_create(&dir);
    let scan_token = state.scan_token;
    state.apply_scan(
        scan_token,
        dir.clone(),
        vec![
            Project {
                name: "A".to_string(),
                path: std::path::PathBuf::from("/tmp/parent/A"),
                branch: Some("main".to_string()),
                changes: 0,
                has_commits: true,
            },
            Project {
                name: "B".to_string(),
                path: std::path::PathBuf::from("/tmp/parent/B"),
                branch: Some("dev".to_string()),
                changes: 0,
                has_commits: true,
            },
        ],
    );
    state.selected.insert("A".to_string());
    state.selected.insert("B".to_string());
    state.chosen_name = Some("demo".to_string());
    state.bases.insert("A".to_string(), "main".to_string());
    state.bases.insert("B".to_string(), "dev".to_string());
    state.intent.set("try it");
    let (token, request) = state.begin_preview(Language::English).unwrap();
    assert_eq!(request.mode, "create");
    assert_eq!(request.name.as_deref(), Some("demo"));
    assert_eq!(request.intent.as_deref(), Some("try it"));
    assert_eq!(request.projects.len(), 2);
    assert_eq!(state.step, BuildStep::Preview);
    app.overlays.push(Overlay::Build(state));
    let preview = BuildPreview {
        workspace: "parent/demo".to_string(),
        id: "id".to_string(),
        path: "/tmp/home/.grazing/workspace/parent/demo".to_string(),
        branch: "demo".to_string(),
        intent: Some("try it".to_string()),
        agents: Some("/tmp/parent/AGENTS.md".to_string()),
        projects: vec![
            BuildPreviewProject {
                name: "A".to_string(),
                base: "main".to_string(),
                branch: "demo".to_string(),
                worktree: "/tmp/home/.grazing/workspace/parent/demo/A".to_string(),
                branch_exists: false,
            },
            BuildPreviewProject {
                name: "B".to_string(),
                base: "dev".to_string(),
                branch: "demo".to_string(),
                worktree: "/tmp/home/.grazing/workspace/parent/demo/B".to_string(),
                branch_exists: false,
            },
        ],
        conflicts: vec![BuildConflict {
            code: "branch_exists".to_string(),
            project: Some("A".to_string()),
            branch: Some("demo".to_string()),
            path: None,
            message: "branch demo already exists in A".to_string(),
        }],
    };
    app.handle(Msg::BuildPreviewLoaded {
        token,
        preview: preview.clone(),
    });
    let text = render_text(&mut app, 120, 40);
    assert!(text.contains("parent/demo"), "{text}");
    assert!(text.contains("AGENTS.md copied from"), "{text}");
    assert!(text.contains("/tmp/parent/AGENTS.md"), "{text}");
    assert!(text.contains("try it"), "{text}");
    assert!(text.contains("main"), "{text}");
    assert!(text.contains("A: branch demo already exists"), "{text}");
    crate::keys::key(&mut app, key(KeyCode::Enter));
    assert!(matches!(app.overlays.last(), Some(Overlay::Build(_))));
    let mut clean = preview;
    clean.conflicts.clear();
    app.handle(Msg::BuildPreviewLoaded {
        token,
        preview: clean,
    });
    crate::keys::key(&mut app, key(KeyCode::Enter));
    assert!(app.overlays.is_empty());
    let job = app.activity.job.as_ref().expect("create job did not start");
    assert!(job.title.contains("Create parent/demo"), "{}", job.title);
    let lines = app
        .activity
        .lines
        .iter()
        .map(|line| line.text.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(lines.contains("branch demo"), "{lines}");
    assert!(lines.contains("projects A, B"), "{lines}");
}

#[test]
fn add_preview_shows_workspace_path_and_conflicts() {
    let mut app = app_with_snapshot();
    let dir = std::path::PathBuf::from("/tmp/parent");
    let mut state = BuildState::new_add(
        &dir,
        "parent/demo".to_string(),
        std::collections::HashSet::from(["A".to_string()]),
    );
    let scan_token = state.scan_token;
    state.apply_scan(
        scan_token,
        dir,
        vec![Project {
            name: "B".to_string(),
            path: std::path::PathBuf::from("/tmp/parent/B"),
            branch: Some("main".to_string()),
            changes: 0,
            has_commits: true,
        }],
    );
    state.selected.insert("B".to_string());
    state.bases.insert("B".to_string(), "main".to_string());
    let (token, request) = state.begin_preview(Language::English).unwrap();
    assert_eq!(request.mode, "add");
    assert_eq!(request.workspace.as_deref(), Some("parent/demo"));
    assert_eq!(state.mode, BuildMode::Add);
    app.overlays.push(Overlay::Build(state));
    let preview = BuildPreview {
        workspace: "parent/demo".to_string(),
        id: "id".to_string(),
        path: "/tmp/home/.grazing/workspace/parent/demo".to_string(),
        branch: "demo".to_string(),
        intent: None,
        agents: None,
        projects: vec![BuildPreviewProject {
            name: "B".to_string(),
            base: "main".to_string(),
            branch: "demo".to_string(),
            worktree: "/tmp/home/.grazing/workspace/parent/demo/B".to_string(),
            branch_exists: true,
        }],
        conflicts: vec![BuildConflict {
            code: "dest_exists".to_string(),
            project: Some("B".to_string()),
            branch: None,
            path: Some("/tmp/home/.grazing/workspace/parent/demo/B".to_string()),
            message: "already exists".to_string(),
        }],
    };
    app.handle(Msg::BuildPreviewLoaded { token, preview });
    let text = render_text(&mut app, 120, 40);
    assert!(text.contains("parent/demo"), "{text}");
    assert!(text.contains("No AGENTS.md copied"), "{text}");
    assert!(text.contains("B"), "{text}");
    assert!(text.contains("target directory already exists"), "{text}");
}

#[test]
fn changes_show_staged_notice_and_diff_freshness() {
    let mut app = app_with_diff(2);
    let text = render_text(&mut app, 120, 30);
    assert!(text.contains("2 staged changes not shown"), "{text}");
    assert!(text.contains("Diff just now"), "{text}");
    app.changes.mode = DiffMode::Base;
    let text = render_text(&mut app, 120, 30);
    assert!(!text.contains("staged changes not shown"), "{text}");
    app.changes.mode = DiffMode::Working;
    app.changes.snapshot.as_mut().unwrap().loaded_at = Instant::now() - Duration::from_secs(30);
    let text = render_text(&mut app, 120, 30);
    assert!(text.contains("Diff 30s ago"), "{text}");
    app.refresh_diff();
    assert!(app.changes.loading);
    assert!(app.changes.snapshot.is_some());
    let text = render_text(&mut app, 120, 30);
    assert!(text.contains("Refreshing"), "{text}");
    app.handle(Msg::DiffLoaded {
        request: app.changes.request,
        workspace: "abc".to_string(),
        mode: DiffMode::Working,
        snapshot: DiffSnapshot {
            files: Vec::new(),
            errors: Vec::new(),
            staged: 1,
            bases: Vec::new(),
            untracked: 0,
            untracked_truncated: false,
            loaded_at: Instant::now(),
        },
    });
    assert!(!app.changes.loading);
    let text = render_text(&mut app, 120, 30);
    assert!(text.contains("1 staged change not shown"), "{text}");
    assert!(text.contains("Diff just now"), "{text}");
}

#[test]
fn changes_show_renamed_old_and_new_paths() {
    let mut app = app_with_snapshot();
    app.view = View::Changes;
    app.focus = crate::app::Focus::Main;
    app.changes.snapshot = Some(DiffSnapshot {
        files: vec![grazing_schema::FileEntry {
            project: "grazing-core".to_string(),
            path: "new.txt".to_string(),
            old_path: Some("old.txt".to_string()),
            status: grazing_schema::FileStatus::Renamed,
            additions: 1,
            deletions: 0,
            binary: false,
            too_large: false,
        }],
        errors: Vec::new(),
        staged: 0,
        bases: Vec::new(),
        untracked: 0,
        untracked_truncated: false,
        loaded_at: Instant::now(),
    });
    app.changes.rebuild();
    app.changes.prepare_patch();
    let text = render_text(&mut app, 120, 30);
    assert!(text.contains("old.txt → new.txt"), "{text}");
}

#[test]
fn changes_show_error_state_when_only_errors_exist() {
    let mut app = app_with_snapshot();
    app.view = View::Changes;
    app.focus = crate::app::Focus::Main;
    app.changes.snapshot = Some(DiffSnapshot {
        files: Vec::new(),
        errors: vec![("A".to_string(), "cannot read untracked.txt".to_string())],
        staged: 0,
        bases: Vec::new(),
        untracked: 0,
        untracked_truncated: false,
        loaded_at: Instant::now(),
    });
    app.changes.rebuild();
    let text = render_text(&mut app, 120, 30);
    assert!(text.contains("A: cannot read untracked.txt"), "{text}");
    assert!(!text.contains("working tree clean"), "{text}");
}

#[test]
fn switching_to_changes_refreshes_the_diff() {
    let mut app = app_with_diff(0);
    app.view = View::Overview;
    app.changes.loading = false;
    let before = app.changes.request;
    app.switch_view(View::Changes);
    assert!(app.changes.loading);
    assert_eq!(app.changes.request, before + 1);
    app.changes.loading = false;
    app.view = View::Overview;
    app.focus_refresh();
    assert_eq!(app.view, View::Overview);
    app.view = View::Changes;
    app.focus_refresh();
    assert!(app.changes.loading);
}

#[test]
fn sidebar_does_not_claim_unverified_clean_state() {
    let app = app_with_snapshot();
    let details = &app.workspaces[0];
    let colors = crate::data::ColorSet {
        green: ratatui::style::Color::Green,
        yellow: ratatui::style::Color::Yellow,
        red: ratatui::style::Color::Red,
        blue: ratatui::style::Color::Blue,
        dim: ratatui::style::Color::DarkGray,
    };
    assert_eq!(
        crate::data::workspace_color(details, None, colors),
        colors.yellow
    );
    let clean = WorkspaceDetails {
        projects: vec![ProjectDetails {
            changes: 0,
            present: true,
            ..details.projects[0].clone()
        }],
        ..details.clone()
    };
    assert_eq!(
        crate::data::workspace_color(&clean, None, colors),
        colors.dim
    );
    assert!(crate::data::workspace_badge(Language::English, &clean, None).is_none());
    let changed = WorkspaceDetails {
        projects: vec![ProjectDetails {
            changes: 2,
            present: true,
            ..details.projects[0].clone()
        }],
        ..details.clone()
    };
    assert_eq!(
        crate::data::workspace_color(&changed, None, colors),
        colors.yellow
    );
    let badge = crate::data::workspace_badge(zh(), &changed, None).unwrap();
    assert_eq!(badge.0, "2 个改动");
}

#[test]
fn agent_name_step_shows_path_and_orca_plan() {
    let mut app = app_with_snapshot();
    let details = app.workspaces[0].clone();
    app.open_agents(&details);
    app.handle(Msg::AgentToolsLoaded {
        tools: vec![AgentTool {
            id: "orca".to_string(),
            name: "Orca".to_string(),
            description: "create a project".to_string(),
            available: true,
            reason: None,
        }],
    });
    crate::keys::key(&mut app, key(KeyCode::Down));
    crate::keys::key(&mut app, key(KeyCode::Enter));
    let (token, name) = match app.overlays.last() {
        Some(Overlay::AgentTools(state)) => {
            assert_eq!(state.step, AgentStep::Name);
            assert!(state.preview_loading);
            (state.preview_token, state.input.value.clone())
        }
        _ => panic!("agent name step missing"),
    };
    app.handle(Msg::AgentPreviewLoaded {
        token,
        preview: AgentPreview {
            tool: "orca".to_string(),
            path: details.path.clone(),
            name: name.clone(),
            action: "reuse".to_string(),
            existing_id: Some("r1".to_string()),
            existing_name: Some("Old".to_string()),
        },
    });
    let text = render_text(&mut app, 120, 40);
    assert!(text.contains("Workspace path"), "{text}");
    assert!(text.contains(&details.path), "{text}");
    assert!(text.contains("Orca"), "{text}");
    assert!(text.contains("Reuse"), "{text}");
    assert!(text.contains("Old"), "{text}");
    assert!(text.contains("opens or switches to Orca"), "{text}");
    app.set_language(zh());
    let text = render_text(&mut app, 120, 40);
    assert!(has(&text, "复用"), "{text}");
    assert!(has(&text, "确认后将附加工作区文件夹"), "{text}");
}

#[test]
fn snapshot_helpers_keep_the_selected_workspace() {
    let snapshot = Snapshot {
        projects: vec![ProjectStatus {
            name: "A".to_string(),
            source: "/tmp/parent/A".to_string(),
            worktree: "/tmp/work/A".to_string(),
            branch: Some("demo".to_string()),
            base: Some("main".to_string()),
            present: true,
            dirty: 0,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            conflicts: 0,
            ahead: Some(0),
            behind: Some(0),
            unpushed: Some(0),
            last_commit: None,
            error: None,
            base_error: None,
            resolved_base: None,
        }],
        summary: StatusSummary {
            projects: 1,
            ..StatusSummary::default()
        },
        loaded_at: Instant::now(),
    };
    assert_eq!(snapshot.project("A").unwrap().name, "A");
    let _ = HitAction::ConfirmToggleForceBranch;
    let _ = ConfirmAction::Quit;
}

#[test]
fn changes_show_untracked_truncation_notice() {
    let mut app = app_with_snapshot();
    app.view = View::Changes;
    app.focus = crate::app::Focus::Main;
    app.changes.snapshot = Some(DiffSnapshot {
        files: Vec::new(),
        errors: Vec::new(),
        untracked: 2501,
        untracked_truncated: true,
        staged: 0,
        bases: Vec::new(),
        loaded_at: Instant::now(),
    });
    app.changes.rebuild();
    let text = render_text(&mut app, 120, 30);
    assert!(
        text.contains("2501 untracked files total · list truncated"),
        "{text}"
    );
}

#[test]
fn tree_deduplicates_duplicate_snapshot_paths() {
    let mut app = app_with_snapshot();
    app.view = View::Changes;
    app.focus = crate::app::Focus::Main;
    let first = grazing_schema::FileEntry {
        project: "A".to_string(),
        path: "src/lib.rs".to_string(),
        old_path: None,
        status: Default::default(),
        additions: 2,
        deletions: 1,
        binary: false,
        too_large: false,
    };
    let second = first.clone();
    let third = grazing_schema::FileEntry {
        project: "A".to_string(),
        path: "README.md".to_string(),
        old_path: None,
        status: Default::default(),
        additions: 1,
        deletions: 0,
        binary: false,
        too_large: false,
    };
    app.changes.snapshot = Some(DiffSnapshot {
        files: vec![first, second, third],
        errors: Vec::new(),
        untracked: 0,
        untracked_truncated: false,
        staged: 0,
        bases: Vec::new(),
        loaded_at: Instant::now(),
    });
    app.changes.rebuild();
    let root = app
        .changes
        .rows
        .iter()
        .find_map(|row| match row {
            crate::tree::TreeRow::Dir(dir) if dir.title == "A" => Some(dir),
            _ => None,
        })
        .expect("tree root missing");
    assert_eq!(root.files, 2);
    assert_eq!(root.additions, 3);
    assert_eq!(root.deletions, 1);
}
