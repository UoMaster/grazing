use super::*;

type OverlayCase = (&'static str, fn(&mut App), &'static str);

#[test]
fn modals_follow_width_tiers_and_footer_buttons() {
    let mut app = sample_app();
    app.open_help();
    let (rows, buffer, hits) = render(&mut app, 120, 36);
    let (x, _, width, height) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!((x, width, height), (24, 72, 24));
    let page = text(&rows);
    assert!(
        page.contains("Keys") && page.contains("Navigation") && page.contains("Move selection"),
        "{page}"
    );
    assert!(
        page.contains("esc Close") && page.contains("j/k Scroll"),
        "{page}"
    );
    assert!(hits.iter().any(|hit| hit.action == HitAction::HelpClose));
    app.overlays.clear();

    app.open_palette();
    let (rows, buffer, _) = render(&mut app, 120, 36);
    let (x, _, width, height) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!((x, width), (16, 88));
    assert!((14..=26).contains(&height), "{height}");
    let page = text(&rows);
    for needle in [
        "Command",
        "Type to filter commands and workspaces",
        "New workspace",
        "enter Run · esc Close · type Search",
    ] {
        assert!(page.contains(needle), "missing {needle:?}\n{page}");
    }
    app.overlays.clear();

    app.open_settings();
    let (rows, buffer, _) = render(&mut app, 120, 36);
    let (_, _, width, height) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!((width, height), (60, 10));
    let page = text(&rows);
    assert!(
        page.contains("Settings") && page.contains("General") && page.contains("Language"),
        "{page}"
    );
    assert!(page.contains("j/k Move · ↵ Change · esc Close"), "{page}");
    app.overlays.clear();

    app.open_theme();
    let (rows, buffer, _) = render(&mut app, 120, 36);
    let (_, _, width, height) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!(width, 60);
    assert!((12..=26).contains(&height), "{height}");
    let page = text(&rows);
    assert!(
        page.contains("Theme") && page.contains("grazing") && page.contains("Current"),
        "{page}"
    );
    assert!(
        page.contains("↵ Apply") && page.contains("esc Cancel"),
        "{page}"
    );
    assert!(page.contains("19 built-in themes"), "{page}");
    app.overlays.clear();

    app.open_run(None);
    let (rows, buffer, _) = render(&mut app, 120, 36);
    let (_, _, width, _) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!(width, 60);
    let page = text(&rows);
    assert!(page.contains("Run in all projects"), "{page}");
    assert!(
        page.contains("Runs in all 2 projects: grazing-core, grazing-web"),
        "{page}"
    );
    assert!(page.contains("Workspace: apps/demo"), "{page}");
    assert!(
        page.contains("↵ Run") && page.contains("esc Cancel"),
        "{page}"
    );
    app.overlays.clear();

    app.overlays.push(Overlay::Picker(PickerOverlay {
        title: "Base · grazing-core".to_string(),
        items: vec!["main".to_string(), "dev".to_string()],
        input: Default::default(),
        selected: 1,
        scroll: 0,
        kind: PickerKind::BaseBranch {
            project: "grazing-core".to_string(),
        },
        current: Some("main".to_string()),
        hint: app.t("type Filter · ↵ Choose · esc Back").to_string(),
    }));
    let (rows, buffer, _) = render(&mut app, 120, 36);
    let (_, _, width, _) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!(width, 72);
    let page = text(&rows);
    assert!(
        page.contains("Base · grazing-core") && page.contains("●") && page.contains("▸"),
        "{page}"
    );
    assert!(page.contains("type Filter · ↵ Choose · esc Back"), "{page}");
}

#[test]
fn confirm_renders_toggles_buttons_and_aligned_hits() {
    let mut app = sample_app();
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
    app.overlays.push(Overlay::Confirm(ConfirmOverlay {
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
    }));
    let (rows, buffer, hits) = render(&mut app, 120, 40);
    let (_, _, width, height) = modal_box(&buffer, 120, 40).unwrap();
    assert_eq!(width, 72);
    assert!((9..=24).contains(&height), "{height}");
    let page = text(&rows);
    for needle in [
        "Remove workspace",
        "Deletes the entire workspace directory",
        "Branches are kept in their source projects",
        "Keep branches",
        "Force dirty worktrees",
        "Force branch delete",
        "↵ Confirm",
        "esc Cancel",
    ] {
        assert!(page.contains(needle), "missing {needle:?}\n{page}");
    }
    let keep_row = rows
        .iter()
        .position(|row| row.contains("Keep branches"))
        .expect("toggle row missing") as u16;
    let keep_hit = hit_rect(&hits, HitAction::ConfirmToggleKeep);
    assert_eq!(keep_hit.y, keep_row);
    assert!(
        rows[keep_row as usize].contains('●'),
        "{}",
        rows[keep_row as usize]
    );
    let x_row = rows
        .iter()
        .position(|row| row.contains("Force branch delete"))
        .expect("force branch row missing") as u16;
    assert!(
        rows[x_row as usize].contains('○'),
        "{}",
        rows[x_row as usize]
    );
    press(&mut app, crossterm::event::KeyCode::Char('b'));
    let (rows, _, _) = render(&mut app, 120, 40);
    let keep_row = rows
        .iter()
        .position(|row| row.contains("Keep branches"))
        .unwrap();
    assert!(rows[keep_row].contains('○'), "{}", rows[keep_row]);
    assert!(hit_rect(&hits, HitAction::ConfirmPrimary).width >= 10);
}

#[test]
fn agents_and_build_wizard_render_steps_and_footers() {
    let mut app = sample_app();
    let details = app.workspaces[0].clone();
    app.open_agents(&details);
    let (rows, buffer, _) = render(&mut app, 120, 36);
    let (_, _, width, _) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!(width, 88);
    let page = text(&rows);
    assert!(page.contains("Agent tools · apps/demo"), "{page}");
    assert!(
        page.contains("Attach this workspace to an agent tool"),
        "{page}"
    );
    assert!(page.contains("Nothing") && page.contains("Skip"), "{page}");
    assert!(page.contains("↑↓ Move · ↵ Choose · esc Skip"), "{page}");
    app.handle(crate::task::Msg::AgentToolsLoaded {
        tools: vec![AgentTool {
            id: "orca".to_string(),
            name: "Orca".to_string(),
            description: "Create an Orca project for this workspace".to_string(),
            available: true,
            reason: None,
        }],
    });
    let (rows, _, _) = render(&mut app, 120, 36);
    let page = text(&rows);
    assert!(
        page.contains("Orca") && page.contains("Create an Orca project for this workspace"),
        "{page}"
    );
    press(&mut app, crossterm::event::KeyCode::Down);
    press(&mut app, crossterm::event::KeyCode::Enter);
    let (rows, buffer, _) = render(&mut app, 120, 36);
    let (_, _, width, height) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!((width, height), (88, 14));
    let page = text(&rows);
    assert!(
        page.contains("Workspace path") && page.contains("Project name"),
        "{page}"
    );
    assert!(
        page.contains("↵ Attach") && page.contains("esc Back"),
        "{page}"
    );
    app.overlays.clear();

    let dir = std::path::PathBuf::from("/tmp/apps");
    let mut state = BuildState::new_create(&dir);
    state.scan_loading = false;
    state.scan = vec![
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
    ];
    app.overlays.push(Overlay::Build(state));
    let (rows, buffer, _) = render(&mut app, 120, 36);
    let (_, _, width, height) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!(width, 88);
    assert!((14..=30).contains(&height), "{height}");
    let page = text(&rows);
    assert!(page.contains("New workspace"), "{page}");
    assert!(
        page.contains("1. Source › 2. Intent › 3. Name › 4. Base › 5. Preview"),
        "{page}"
    );
    assert!(
        page.contains("Directory") && page.contains("Projects"),
        "{page}"
    );
    assert!(
        page.contains("esc Close") && page.contains("a All") && page.contains("↵ Next"),
        "{page}"
    );
}

#[test]
fn toast_uses_icon_bounds_and_ttl() {
    let mut app = sample_app();
    app.toast(ToastKind::Success, "Copied workspace path");
    let (rows, buffer, _) = render(&mut app, 120, 36);
    let page = text(&rows);
    assert!(page.contains("✓ Copied workspace path"), "{page}");
    let (_, _, width, height) = modal_box(&buffer, 120, 36).unwrap();
    assert!((18..=56).contains(&width), "{width}");
    assert_eq!(height, 3);
    app.toast(ToastKind::Error, "A very long toast message that should be truncated to the maximum bounded width without pushing any other layout around and without overflowing the screen");
    let (rows, buffer, _) = render(&mut app, 120, 36);
    let page = text(&rows);
    assert!(page.contains("✕"), "{page}");
    assert!(page.contains('…'), "{page}");
    let (_, _, width, _) = modal_box(&buffer, 120, 36).unwrap();
    assert!((18..=56).contains(&width), "{width}");
    let toast = app.toast.as_ref().unwrap();
    assert!(toast.created.elapsed().as_millis() < crate::ui::design::TOAST_TTL_MS as u128);
    app.toast = Some(Toast {
        text: "Expired".to_string(),
        kind: ToastKind::Info,
        created: Instant::now()
            - std::time::Duration::from_millis(crate::ui::design::TOAST_TTL_MS + 10),
    });
    app.dirty = true;
    app.tick();
    assert!(app.toast.is_none());
}

#[test]
fn overlays_render_in_chinese_without_overflow() {
    let mut app = sample_app();
    app.set_language(Language::SimplifiedChinese);
    let open: [OverlayCase; 6] = [
        ("help", |a| a.open_help(), "按键"),
        ("palette", |a| a.open_palette(), "新建工作区"),
        ("settings", |a| a.open_settings(), "语言"),
        ("theme", |a| a.open_theme(), "主题"),
        ("input", |a| a.open_run(None), "运行"),
        ("context", |a| a.open_context(None, None), "删除工作区"),
    ];
    for (name, launch, needle) in open {
        app.overlays.clear();
        launch(&mut app);
        let (rows, _, _) = render(&mut app, 90, 28);
        let page = text(&rows);
        assert!(has(&page, needle), "{name} missing {needle:?}\n{page}");
        let (rows, _, _) = render(&mut app, 40, 8);
        assert_eq!(rows.len(), 8);
    }
    app.overlays.clear();
    app.overlays.push(Overlay::Picker(PickerOverlay {
        title: "基准 · grazing-core".to_string(),
        items: vec!["main".to_string(), "dev".to_string()],
        input: Default::default(),
        selected: 0,
        scroll: 0,
        kind: PickerKind::BaseBranch {
            project: "grazing-core".to_string(),
        },
        current: Some("main".to_string()),
        hint: app.t("type Filter · ↵ Choose · esc Back").to_string(),
    }));
    let (rows, _, _) = render(&mut app, 90, 28);
    assert!(has(&text(&rows), "基准"), "{}", text(&rows));
    app.overlays.clear();
    let dir = std::path::PathBuf::from("/tmp/apps");
    let mut build = BuildState::new_create(&dir);
    build.scan_loading = false;
    app.overlays.push(Overlay::Build(build));
    let (rows, _, _) = render(&mut app, 90, 28);
    let page = text(&rows);
    assert!(has(&page, "新建工作区") && has(&page, "目录"), "{page}");
    app.overlays.clear();
    let details = app.workspaces[0].clone();
    app.open_agents(&details);
    let (rows, _, _) = render(&mut app, 90, 28);
    let page = text(&rows);
    assert!(
        has(&page, "代理工具") && has(&page, "将此工作区附加到代理工具"),
        "{page}"
    );
    app.set_language(Language::English);
}
