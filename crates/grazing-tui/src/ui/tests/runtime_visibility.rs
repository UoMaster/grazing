use super::runtime_fixture::*;
use super::*;
use crate::theme::Theme;
use grazing_schema::{RuntimePhase, UpdateStatus};

#[test]
fn running_workspace_is_marked_on_name_row_and_top_bar() {
    let app = multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    );
    let mut app = app;
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let theme = app.theme;
    assert!(
        grid[0].contains("● Running mindengine/feat-frontend-skill-creation"),
        "{}",
        grid[0]
    );
    assert_eq!(display_col(&grid[0], "● Running"), Some(10));
    assert!(
        grid.iter().skip(1).any(|row| row
            .contains("● Running mindengine/feat-frontend-skill-creation · 4/4 services healthy")),
        "{}",
        grid.join("\n")
    );
    let (y, row) = sidebar_row(&grid, "● Running").expect("sidebar running badge missing");
    let full_row = &grid[y];
    let divider = display_col(full_row, "│").unwrap();
    let badge_start = display_col(full_row, "● Running").unwrap();
    let badge_width = console::measure_text_width("● Running");
    assert!(badge_start + badge_width < divider, "{full_row}");
    assert!(row.contains("feat-frontend"), "{row}");
    assert!(!row.contains("● Running ·"), "{row}");
    let subtitle = left_of(&grid[y + 1]);
    assert!(subtitle.contains("↳ explore"), "{subtitle}");
    assert!(subtitle.contains("6 changes"), "{subtitle}");
    assert!(!subtitle.contains("Running"), "{subtitle}");
    let selected = left_of(&grid[y - 2]);
    assert!(
        selected.contains('▸') && selected.contains("feat-cloud"),
        "{selected}"
    );
    assert!(!selected.contains("Running"), "{selected}");
    let badge_col = display_col(row, "● Running").unwrap() as u16;
    let cell = &buffer[(badge_col, y as u16)];
    assert_eq!(cell.bg, theme.success());
    assert_eq!(cell.fg, theme.on_color(theme.success()));
    assert!(cell.modifier.contains(Modifier::BOLD));
    let top_col = display_col(&grid[0], "● Running").unwrap() as u16;
    let top_cell = &buffer[(top_col, 0)];
    assert_eq!(top_cell.fg, theme.success());
    assert_eq!(top_cell.bg, theme.panel());
    assert!(top_cell.modifier.contains(Modifier::BOLD));
}

#[test]
fn selected_and_narrow_sidebar_keep_runtime_badge_intact() {
    let mut app = multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        FRONTEND,
        Language::English,
    );
    app.focus = Focus::Sidebar;
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let (_, row) = sidebar_row(&grid, "● Running").expect("selected running badge missing");
    assert!(row.contains('▸') && row.contains("● Running"), "{row}");
    assert!(!row.contains("Running ·"), "{row}");
    let subtitle = grid
        .iter()
        .enumerate()
        .skip(1)
        .find_map(|(_, line)| {
            let left = left_of(line);
            left.contains("↳ explore").then_some(left)
        })
        .expect("selected subtitle missing");
    assert!(!subtitle.contains("Running"), "{subtitle}");

    let mut narrow = multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    );
    narrow.sidebar_override = Some(true);
    let (rows, _, _) = render(&mut narrow, 64, 20);
    let page = text(&rows);
    assert!(rows.iter().all(|row| row.chars().count() == 64), "{page}");
    let grid = snapshots::render_grid(&mut narrow, 64, 20);
    let (_, row) = sidebar_row(&grid, "● Running").expect("narrow running badge missing");
    assert!(row.contains("● Running"), "{row}");
    assert!(!row.contains("● Runn…"), "{row}");
    assert!(row.contains("feat-front…") || row.contains("fe…"), "{row}");

    let mut zh = multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::SimplifiedChinese,
    );
    zh.sidebar_override = Some(true);
    let grid = snapshots::render_grid(&mut zh, 64, 20);
    let (_, row) = sidebar_row(&grid, "● 运行中").expect("zh narrow running badge missing");
    assert!(row.contains("● 运行中"), "{row}");
    assert!(!row.contains("运行中…"), "{row}");
}

#[test]
fn top_bar_indicator_persists_across_views_and_hidden_sidebar() {
    for view in [View::Overview, View::Changes, View::Activity] {
        let mut app = multi_app(
            runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
            CLOUD,
            Language::English,
        );
        app.view = view;
        let grid = snapshots::render_grid(&mut app, 120, 36);
        assert!(
            grid[0].contains("● Running mindengine/feat-frontend-skill-creation"),
            "{view:?}: {}",
            grid[0]
        );
        let grid = snapshots::render_grid(&mut app, 80, 24);
        assert!(!grid[1].contains("Workspaces"), "{view:?}: {}", grid[1]);
        assert!(
            grid[0].contains("● Running mindengine/feat-frontend-skill-creation"),
            "{view:?} narrow: {}",
            grid[0]
        );
        assert_eq!(display_col(&grid[0], "● Running"), Some(11));
    }
    let mut app = multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    );
    app.update.status = UpdateStatus {
        current: "0.10.0".to_string(),
        latest: Some("0.11.0".to_string()),
        available: true,
        url: None,
    };
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let runtime_col = display_col(&grid[0], "● Running").unwrap();
    let notice_col = display_col(&grid[0], "↑ v0.11.0 available").unwrap();
    assert!(runtime_col < notice_col, "{}", grid[0]);
    assert!(grid[0].contains("● Running mindengine/feat-frontend-skill-creation"));
    assert!(grid[0].contains("↑ v0.11.0 available · u Upgrade"));
}

#[test]
fn sse_runtime_updated_refreshes_sidebar_topbar_and_strip() {
    let mut app = multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    );
    let grid = snapshots::render_grid(&mut app, 120, 36);
    assert!(grid[0].contains("mindengine/feat-frontend-skill-creation"));
    assert!(sidebar_row(&grid, "● Running").is_some());

    set_runtime(
        &mut app,
        runtime_status(RuntimePhase::Switching, Some(FRONTEND), Some(TAG)),
    );
    let grid = snapshots::render_grid(&mut app, 120, 36);
    assert!(
        grid[0].contains("● Switching to mindengine/fix-feature-tag-non-guided"),
        "{}",
        grid[0]
    );
    assert!(
        !grid
            .join("\n")
            .contains("● Running mindengine/feat-frontend-skill-creation"),
        "{}",
        grid.join("\n")
    );
    let (_, row) = sidebar_row(&grid, "● Switching").unwrap();
    assert!(row.contains("fix-feature"), "{row}");

    set_runtime(
        &mut app,
        runtime_status(RuntimePhase::Running, Some(TAG), None),
    );
    let grid = snapshots::render_grid(&mut app, 120, 36);
    assert!(
        grid[0].contains("● Running mindengine/fix-feature-tag-non-guided"),
        "{}",
        grid[0]
    );
    assert!(
        grid.iter()
            .skip(1)
            .any(|row| row.contains("● Running mindengine/fix-feature-tag-non-guided")),
        "{}",
        grid.join("\n")
    );
    let (_, row) = sidebar_row(&grid, "● Running").unwrap();
    assert!(row.contains("fix-feature-tag"), "{row}");
    let page = grid.join("\n");
    assert!(
        !page.contains("feat-frontend-skill-creation · 4/4"),
        "{page}"
    );

    set_runtime(&mut app, runtime_status(RuntimePhase::Stopped, None, None));
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(!page.contains("● Running"), "{page}");
    assert!(grid[0].contains("○ Stopped"), "{}", grid[0]);
    assert!(
        grid.iter()
            .skip(1)
            .filter(|row| row.contains("○ Stopped"))
            .count()
            >= 1,
        "{page}"
    );
    assert!(sidebar_row(&grid, "● Running").is_none());
}

#[test]
fn runtime_states_are_clear_and_not_misleading() {
    let mut app = multi_app(
        runtime_status(RuntimePhase::Degraded, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    );
    app.runtime[0].services = runtime_services(false);
    app.runtime[0].last_error = Some("unhealthy services: web (HTTP 503)".to_string());
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let theme = app.theme;
    let page = grid.join("\n");
    assert!(
        grid[0].contains("! Degraded mindengine/feat-frontend-skill-creation"),
        "{}",
        grid[0]
    );
    assert!(
        page.contains("! Degraded mindengine/feat-frontend-skill-creation · 3/4 services healthy"),
        "{page}"
    );
    assert!(!page.contains("● Running"), "{page}");
    let (y, row) = sidebar_row(&grid, "! Degraded").expect("degraded sidebar badge missing");
    let col = display_col(row, "! Degraded").unwrap() as u16;
    assert_eq!(buffer[(col, y as u16)].bg, theme.warning());
    let top_col = display_col(&grid[0], "!").unwrap() as u16;
    assert_eq!(buffer[(top_col, 0)].fg, theme.warning());

    let mut app = multi_app(
        runtime_status(RuntimePhase::Switching, Some(CLOUD), Some(FRONTEND)),
        CLOUD,
        Language::English,
    );
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(
        grid[0].contains("● Switching to mindengine/feat-frontend-skill-creation"),
        "{}",
        grid[0]
    );
    assert!(!page.contains("● Running"), "{page}");
    let (_, row) = sidebar_row(&grid, "● Switching").expect("switching badge missing");
    assert!(row.contains("feat-frontend"), "{row}");
    assert!(
        grid.iter()
            .skip(1)
            .any(|row| row.contains("● Switching to mindengine/feat-frontend-skill-creation")),
        "{page}"
    );

    let mut app = multi_app(
        runtime_status(RuntimePhase::Stopping, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    );
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(
        grid[0].contains("● Stopping mindengine/feat-frontend-skill-creation"),
        "{}",
        grid[0]
    );
    let (_, row) = sidebar_row(&grid, "● Stopping").expect("stopping badge missing");
    assert!(row.contains("feat-frontend"), "{row}");
    assert!(
        page.contains("● Stopping mindengine/feat-frontend-skill-creation · 4/4")
            || page.contains("● Stopping mindengine/feat-frontend-skill-creation"),
        "{page}"
    );
    assert!(!page.contains("● Running"), "{page}");

    let mut failed = runtime_status(RuntimePhase::Failed, Some(FRONTEND), None);
    failed.last_error = Some("activate failed".to_string());
    let mut app = multi_app(failed, CLOUD, Language::English);
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let theme = app.theme;
    let page = grid.join("\n");
    assert!(
        grid[0].contains("✕ Failed mindengine/feat-frontend-skill-creation"),
        "{}",
        grid[0]
    );
    assert!(
        page.contains("✕ Failed mindengine/feat-frontend-skill-creation · activate failed"),
        "{page}"
    );
    let (y, row) = sidebar_row(&grid, "✕ Failed").expect("failed sidebar badge missing");
    let col = display_col(row, "✕ Failed").unwrap() as u16;
    assert_eq!(buffer[(col, y as u16)].bg, theme.danger());
    assert!(!page.contains("● Running"), "{page}");

    let mut failed = runtime_status(RuntimePhase::Failed, None, None);
    failed.last_error = Some("boom".to_string());
    let mut app = multi_app(failed, CLOUD, Language::English);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(grid[0].contains("✕ Failed"), "{}", grid[0]);
    assert!(page.contains("✕ Failed · boom"), "{page}");
    assert!(sidebar_row(&grid, "✕ Failed").is_none());

    let mut app = multi_app(
        runtime_status(RuntimePhase::Stopped, None, None),
        CLOUD,
        Language::English,
    );
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(grid[0].contains("○ Stopped"), "{}", grid[0]);
    assert!(
        page.contains("○ Stopped") && !page.contains("○ Stopped -"),
        "{page}"
    );
    assert!(!page.contains("● Running"), "{page}");

    let mut unconfigured = runtime_status(RuntimePhase::Unconfigured, None, None);
    unconfigured.configured = false;
    unconfigured.params.clear();
    unconfigured.services.clear();
    unconfigured.workspaces.clear();
    let mut app = multi_app(unconfigured, CLOUD, Language::English);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(grid[0].contains("○ Not configured"), "{}", grid[0]);
    assert!(
        page.contains("○ Not configured · add .grazing/runtime.toml"),
        "{page}"
    );
    assert!(!page.contains("● Running"), "{page}");
    assert!(sidebar_row(&grid, "Running").is_none());

    let mut invalid = runtime_status(RuntimePhase::Unconfigured, None, None);
    invalid.configured = false;
    invalid.config_error = Some("bad toml".to_string());
    let mut app = multi_app(invalid, CLOUD, Language::English);
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    let theme = app.theme;
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(grid[0].contains("! Invalid runtime config"), "{}", grid[0]);
    assert!(
        page.contains("! Invalid runtime config · bad toml"),
        "{page}"
    );
    let top_col = display_col(&grid[0], "!").unwrap() as u16;
    assert_eq!(buffer[(top_col, 0)].fg, theme.danger());
}

#[test]
fn narrow_chrome_elides_reference_and_monochrome_keeps_symbols() {
    let mut status = runtime_status(RuntimePhase::Running, Some(FRONTEND), None);
    status.active.as_mut().unwrap().reference =
        "very-long-project-name/feat-frontend-skill-creation-with-tail".to_string();
    let mut app = multi_app(status, CLOUD, Language::English);
    app.sidebar_override = Some(true);
    let (rows, _, _) = render(&mut app, 64, 20);
    assert_eq!(rows.len(), 20);
    assert!(rows.iter().all(|row| row.chars().count() == 64));
    assert!(rows[0].contains("● Running"), "{}", rows[0]);
    assert!(rows[0].contains("tail"), "{}", rows[0]);
    assert!(rows[0].contains('…'), "{}", rows[0]);
    let grid = snapshots::render_grid(&mut app, 64, 20);
    let (_, row) = sidebar_row(&grid, "● Running").expect("narrow chrome badge missing");
    assert!(row.contains("● Running"), "{row}");
    let (rows, _, _) = render(&mut app, 40, 8);
    assert!(rows.iter().all(|row| row.chars().count() == 40));
    assert!(rows[0].contains("● Running"), "{}", rows[0]);

    let mut app = multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    );
    app.theme = Theme::grazing().monochrome();
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert!(
        grid[0].contains("● Running mindengine/feat-frontend-skill-creation"),
        "{page}"
    );
    let (y, row) = sidebar_row(&grid, "● Running").expect("monochrome sidebar badge missing");
    let col = display_col(row, "● Running").unwrap() as u16;
    let cell = &buffer[(col, y as u16)];
    assert_eq!(cell.bg, ratatui::style::Color::Reset);
    assert_eq!(cell.fg, ratatui::style::Color::Reset);
    assert!(cell.modifier.contains(Modifier::BOLD));
}

#[test]
fn multiple_runtime_targets_are_listed_and_overflow_shows_more_count() {
    let mut app = multi_app(
        runtime_status(RuntimePhase::Running, Some(FRONTEND), None),
        CLOUD,
        Language::English,
    );
    let mut other = runtime_status(RuntimePhase::Running, Some(IOS), None);
    other.source = "/tmp/other".to_string();
    other.name = "other".to_string();
    other.active.as_mut().unwrap().workspace_id = "other-ws".to_string();
    other.active.as_mut().unwrap().reference = "other/release-candidate".to_string();
    other.workspace_ids = vec!["other-ws".to_string()];
    app.runtime.push(other);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    assert!(
        grid[0].contains("● Running mindengine/feat-frontend-skill-creation"),
        "{}",
        grid[0]
    );
    assert!(
        grid[0].contains(" · ● Running other/release-candidate"),
        "{}",
        grid[0]
    );
    let grid = snapshots::render_grid(&mut app, 64, 20);
    assert!(grid[0].contains("● Running"), "{}", grid[0]);
    assert!(grid[0].contains(" +1"), "{}", grid[0]);
}
