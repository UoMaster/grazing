use super::*;
use crate::build::BuildStep;
use crate::overlay::{AgentStep, ConfirmLine, ConfirmLineKind};
use grazing_schema::{AgentPreview, BuildPreview, BuildPreviewProject, UpdateStatus};

fn zh_app() -> App {
    let mut app = sample_app();
    app.set_language(Language::SimplifiedChinese);
    app
}

fn changes_app() -> App {
    app_with_diff()
}

fn changes_zh() -> App {
    let mut app = app_with_diff();
    app.set_language(Language::SimplifiedChinese);
    app
}

fn changes_empty() -> App {
    let mut app = sample_app();
    app.view = View::Changes;
    app.focus = Focus::Main;
    app.changes.snapshot = Some(DiffSnapshot {
        files: Vec::new(),
        errors: Vec::new(),
        staged: 0,
        bases: Vec::new(),
        untracked: 0,
        untracked_truncated: false,
        loaded_at: Instant::now(),
    });
    app.changes.rebuild();
    app
}

fn changes_fullscreen() -> App {
    let mut app = app_with_diff();
    app.changes.fullscreen = true;
    app
}

fn activity_app(lang: Language) -> App {
    let mut app = sample_app();
    app.view = View::Activity;
    app.focus = Focus::Main;
    app.set_language(lang);
    app.activity
        .push(crate::app::LogKind::Command, "▸ cargo test --workspace");
    app.activity
        .push(crate::app::LogKind::Output, "running 104 tests");
    app.activity
        .push(crate::app::LogKind::Success, "✓ all tests passed");
    app
}

fn settings_app(lang: Language) -> App {
    let mut app = sample_app();
    app.set_language(lang);
    app.open_settings();
    app
}

fn help_app() -> App {
    let mut app = sample_app();
    app.open_help();
    app
}

pub(super) fn palette_app() -> App {
    let mut app = sample_app();
    app.open_palette();
    app
}

pub(super) fn picker_app() -> App {
    let mut app = sample_app();
    app.overlays.push(Overlay::Picker(PickerOverlay {
        title: "Base · grazing-core".to_string(),
        items: vec![
            "main".to_string(),
            "dev".to_string(),
            "release/v2".to_string(),
        ],
        input: Default::default(),
        selected: 1,
        scroll: 0,
        kind: PickerKind::BaseBranch {
            project: "grazing-core".to_string(),
        },
        current: Some("main".to_string()),
    }));
    app
}

fn input_app() -> App {
    let mut app = sample_app();
    app.open_run(None);
    if let Some(Overlay::Input(input)) = app.overlays.last_mut() {
        input.hint = "Runs through sh -c".to_string();
    }
    app
}

fn context_app() -> App {
    let mut app = sample_app();
    app.open_context(None, None);
    app
}

fn confirm_normal() -> ConfirmOverlay {
    ConfirmOverlay {
        title: "Fetch remotes".to_string(),
        lines: vec![
            ConfirmLine {
                text: "Run git fetch in every project".to_string(),
                kind: ConfirmLineKind::Text,
            },
            ConfirmLine {
                text: "Local branches are not modified".to_string(),
                kind: ConfirmLineKind::Muted,
            },
        ],
        action: ConfirmAction::Quit,
        danger: false,
        force: false,
        force_branch: false,
        keep_branches: false,
        toggles: false,
        scroll: 0,
        plan: None,
        plan_loading: false,
        plan_error: None,
        plan_token: 0,
        confirm_pending: false,
    }
}

pub(super) fn confirm_danger() -> ConfirmOverlay {
    let project = |name: &str| RemovalProject {
        name: name.to_string(),
        source: format!("/tmp/apps/{name}"),
        worktree: format!("/tmp/home/.grazing/workspace/apps/demo/{name}"),
        branch: Some("demo".to_string()),
        base: Some("main".to_string()),
        branch_exists: true,
        delete_branch: Some("demo".to_string()),
        changes: 0,
        unpushed: 0,
        unmerged: Some(0),
        present: true,
        branch_in_use: None,
        source_missing: false,
    };
    let plan = RemovalPlan {
        workspace: "apps/demo".to_string(),
        id: "abc".to_string(),
        branch: "demo".to_string(),
        path: "/tmp/home/.grazing/workspace/apps/demo".to_string(),
        present: true,
        projects: vec![project("grazing-core"), project("grazing-web")],
    };
    ConfirmOverlay {
        title: "Remove workspace".to_string(),
        lines: Vec::new(),
        action: ConfirmAction::RemoveWorkspace {
            reference: "apps/demo".to_string(),
            id: "abc".to_string(),
        },
        danger: true,
        force: false,
        force_branch: false,
        keep_branches: true,
        toggles: true,
        scroll: 0,
        plan: Some(plan),
        plan_loading: false,
        plan_error: None,
        plan_token: 1,
        confirm_pending: false,
    }
}

pub(super) fn confirm_app(lang: Language, danger: bool) -> App {
    let mut app = sample_app();
    app.set_language(lang);
    let overlay = if danger {
        confirm_danger()
    } else {
        confirm_normal()
    };
    app.overlays.push(Overlay::Confirm(overlay));
    app
}

pub(super) fn agent_app(app: &mut App) {
    let details = app.workspaces[0].clone();
    app.open_agents(&details);
    app.handle(crate::task::Msg::AgentToolsLoaded {
        tools: vec![
            AgentTool {
                id: "orca".to_string(),
                name: "Orca".to_string(),
                description: "Create an Orca project for this workspace".to_string(),
                available: true,
                reason: None,
            },
            AgentTool {
                id: "codex".to_string(),
                name: "Codex".to_string(),
                description: "Attach as a Codex workspace".to_string(),
                available: false,
                reason: Some("Codex is not installed".to_string()),
            },
        ],
    });
}

fn agents_tools_app() -> App {
    let mut app = sample_app();
    agent_app(&mut app);
    app
}

pub(super) fn set_agent_name(app: &mut App) {
    if let Some(Overlay::AgentTools(state)) = app.overlays.last_mut() {
        state.selected = 1;
        state.step = AgentStep::Name;
        state.preview = Some(AgentPreview {
            tool: "orca".to_string(),
            path: "/tmp/home/.grazing/workspace/apps/demo".to_string(),
            name: "demo".to_string(),
            action: "create".to_string(),
            existing_id: None,
            existing_name: None,
        });
    }
}

fn agents_name_app() -> App {
    let mut app = agents_tools_app();
    set_agent_name(&mut app);
    app
}

fn theme_app() -> App {
    let mut app = sample_app();
    app.open_theme();
    app
}

pub(super) fn scan_state() -> BuildState {
    let dir = std::path::PathBuf::from("/tmp/apps");
    let mut state = BuildState::new_create(&dir);
    let token = state.scan_token;
    state.apply_scan(
        token,
        dir,
        vec![
            Project {
                name: "api".to_string(),
                path: "/tmp/apps/api".into(),
                branch: Some("main".to_string()),
                changes: 0,
                has_commits: true,
            },
            Project {
                name: "web".to_string(),
                path: "/tmp/apps/web".into(),
                branch: Some("dev".to_string()),
                changes: 2,
                has_commits: true,
            },
            Project {
                name: "docs".to_string(),
                path: "/tmp/apps/docs".into(),
                branch: Some("main".to_string()),
                changes: 0,
                has_commits: true,
            },
        ],
    );
    state.selected.insert("api".to_string());
    state.selected.insert("web".to_string());
    state
}

pub(super) fn preview() -> BuildPreview {
    BuildPreview {
        workspace: "apps/demo".to_string(),
        id: "id".to_string(),
        path: "/tmp/home/.grazing/workspace/apps/demo".to_string(),
        branch: "polish-ui-spacing".to_string(),
        intent: Some("polish the dashboard typography and spacing".to_string()),
        agents: Some("/tmp/apps/AGENTS.md".to_string()),
        projects: vec![
            BuildPreviewProject {
                name: "api".to_string(),
                base: "main".to_string(),
                branch: "polish-ui-spacing".to_string(),
                worktree: "/tmp/home/.grazing/workspace/apps/demo/api".to_string(),
                branch_exists: false,
            },
            BuildPreviewProject {
                name: "web".to_string(),
                base: "dev".to_string(),
                branch: "polish-ui-spacing".to_string(),
                worktree: "/tmp/home/.grazing/workspace/apps/demo/web".to_string(),
                branch_exists: false,
            },
        ],
        conflicts: vec![],
    }
}

pub(super) fn build_projects_app() -> App {
    let mut app = sample_app();
    let mut state = scan_state();
    state.dir_focus = true;
    app.overlays.push(Overlay::Build(state));
    app
}

pub(super) fn build_intent_app() -> App {
    let mut app = sample_app();
    let mut state = scan_state();
    state.step = BuildStep::Intent;
    state
        .intent
        .set("polish the dashboard typography and spacing");
    app.overlays.push(Overlay::Build(state));
    app
}

fn build_name_app() -> App {
    let mut app = sample_app();
    let mut state = scan_state();
    state.step = BuildStep::Name;
    state.name.suggestions = vec![
        "polish-dashboard".to_string(),
        "dashboard-spacing".to_string(),
        "ui-refine".to_string(),
    ];
    state.name.loading = false;
    state.name.manual_mode = false;
    app.overlays.push(Overlay::Build(state));
    app
}

fn build_bases_app() -> App {
    let mut app = sample_app();
    let mut state = scan_state();
    state.step = BuildStep::Bases;
    state.branches_loading = false;
    state.bases.insert("api".to_string(), "main".to_string());
    state.bases.insert("web".to_string(), "dev".to_string());
    state.base_cursor = 1;
    app.overlays.push(Overlay::Build(state));
    app
}

pub(super) fn build_preview_app(lang: Language) -> App {
    let mut app = sample_app();
    app.set_language(lang);
    let mut state = scan_state();
    state.step = BuildStep::Preview;
    state.chosen_name = Some("polish-ui-spacing".to_string());
    state.preview = Some(preview());
    state.preview_loading = false;
    app.overlays.push(Overlay::Build(state));
    app
}

fn empty_app() -> App {
    let (tx, _rx) = std::sync::mpsc::channel();
    App::new(Vec::new(), tx, client())
}

fn update_app() -> App {
    let mut app = sample_app();
    app.update.status = UpdateStatus {
        current: "0.10.0".to_string(),
        latest: Some("0.11.0".to_string()),
        available: true,
        url: None,
    };
    app
}

fn toast_app() -> App {
    let mut app = sample_app();
    app.toast(ToastKind::Success, "Copied workspace path");
    app
}

type Case = (&'static str, u16, u16, fn() -> App);

pub(super) fn cases() -> Vec<Case> {
    vec![
        ("overview_en_120x36", 120, 36, sample_app),
        ("overview_zh_120x36", 120, 36, zh_app),
        ("overview_en_100x30", 100, 30, sample_app),
        ("overview_zh_100x30", 100, 30, zh_app),
        ("overview_en_80x24", 80, 24, sample_app),
        ("changes_en_120x36", 120, 36, changes_app),
        ("changes_zh_120x36", 120, 36, changes_zh),
        ("changes_en_100x30", 100, 30, changes_app),
        ("changes_zh_100x30", 100, 30, changes_zh),
        ("changes_en_80x24", 80, 24, changes_app),
        ("changes_fullscreen_en_120x36", 120, 36, changes_fullscreen),
        ("changes_empty_en_100x30", 100, 30, changes_empty),
        ("activity_en_120x36", 120, 36, || {
            activity_app(Language::English)
        }),
        ("activity_zh_100x30", 100, 30, || {
            activity_app(Language::SimplifiedChinese)
        }),
        ("settings_en_120x36", 120, 36, || {
            settings_app(Language::English)
        }),
        ("settings_zh_100x30", 100, 30, || {
            settings_app(Language::SimplifiedChinese)
        }),
        ("help_en_120x36", 120, 36, help_app),
        ("palette_en_120x36", 120, 36, palette_app),
        ("context_en_100x30", 100, 30, context_app),
        ("picker_en_100x30", 100, 30, picker_app),
        ("input_en_120x36", 120, 36, input_app),
        ("confirm_danger_en_120x36", 120, 36, || {
            confirm_app(Language::English, true)
        }),
        ("confirm_danger_zh_120x36", 120, 36, || {
            confirm_app(Language::SimplifiedChinese, true)
        }),
        ("agents_tools_en_120x36", 120, 36, agents_tools_app),
        ("agents_name_en_100x30", 100, 30, agents_name_app),
        ("theme_en_120x36", 120, 36, theme_app),
        ("build_projects_en_120x36", 120, 36, build_projects_app),
        ("build_intent_en_100x30", 100, 30, build_intent_app),
        ("build_name_en_120x36", 120, 36, build_name_app),
        ("build_bases_en_120x36", 120, 36, build_bases_app),
        ("build_preview_en_120x36", 120, 36, || {
            build_preview_app(Language::English)
        }),
        ("build_preview_zh_100x30", 100, 30, || {
            build_preview_app(Language::SimplifiedChinese)
        }),
        ("empty_overview_en_120x36", 120, 36, empty_app),
        ("update_en_120x36", 120, 36, update_app),
        ("toast_en_100x30", 100, 30, toast_app),
    ]
}

pub(super) fn render_grid(app: &mut App, width: u16, height: u16) -> Vec<String> {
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
            let mut line = String::new();
            let mut x = 0;
            while x < width {
                let symbol = buffer[(x, y)].symbol();
                line.push_str(symbol);
                let cell_width = unicode_width::UnicodeWidthStr::width(symbol).max(1) as u16;
                x += cell_width;
            }
            line
        })
        .collect()
}

pub(super) fn snapshot(rows: &[String]) -> String {
    let mut out = rows
        .iter()
        .map(|row| row.trim_end())
        .collect::<Vec<_>>()
        .join("\n");
    out.push('\n');
    out
}
