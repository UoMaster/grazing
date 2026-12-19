use super::snapshots::{self, cases};
use super::*;
use std::path::Path;

fn trailing_spaces(row: &str) -> usize {
    row.chars().rev().take_while(|ch| *ch == ' ').count()
}

fn display_index(row: &str, needle: &str) -> Option<usize> {
    let byte = row.find(needle)?;
    Some(console::measure_text_width(&row[..byte]))
}

fn display_width(row: &str) -> usize {
    console::measure_text_width(row)
}

fn first_glyph_col(buffer: &Buffer, y: u16, x0: u16, x1: u16) -> Option<u16> {
    (x0..x1).find(|x| {
        let symbol = buffer[(*x, y)].symbol();
        !symbol.trim().is_empty() && symbol != "─" && symbol != "│"
    })
}

fn row_is_blank_inside(buffer: &Buffer, y: u16, x: u16, width: u16) -> bool {
    (x + 1..x + width - 1).all(|col| buffer[(col, y)].symbol().trim().is_empty())
}

fn row_has_text_inside(buffer: &Buffer, y: u16, x: u16, width: u16) -> bool {
    (x + 1..x + width - 1).any(|col| !buffer[(col, y)].symbol().trim().is_empty())
}

fn main_blank(buffer: &Buffer, y: u16, main_x: u16, width: u16) -> bool {
    (main_x..width).all(|col| buffer[(col, y)].symbol().trim().is_empty())
}

#[test]
fn chrome_tabs_hierarchy_and_time_labels() {
    let mut app = sample_app();
    let sidebar = app.sidebar_width(120) as usize;
    let (rows, buffer, _) = render_colored(&mut app, 120, 36);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert_eq!(display_index(&grid[0], "grazing"), Some(1));
    assert_eq!(display_index(&grid[1], "Workspaces"), Some(1));
    assert!(main_blank(&buffer, 2, sidebar as u16, 120));
    assert_eq!(display_index(&grid[1], "1 Overview"), Some(sidebar + 2));
    assert_eq!(trailing_spaces(&grid[1]), 2);
    assert!(grid[1].contains("Status just now"), "{}", grid[1]);
    assert!(grid[1].contains("● 1 conflict · 5 changes"), "{}", grid[1]);
    assert!(!page.contains("Diff just now"));
    let theme = app.theme;
    let active = &buffer[((sidebar + 2) as u16, 1)];
    assert_eq!(active.symbol(), "1");
    assert_eq!(active.fg, theme.accent_color());
    assert_eq!(active.bg, theme.panel());
    assert!(active.modifier.contains(Modifier::UNDERLINED));
    assert!(active.modifier.contains(Modifier::BOLD));
    let inactive_col = display_index(&grid[1], "2 Changes").unwrap() as u16;
    let inactive = &buffer[(inactive_col, 1)];
    assert_eq!(inactive.fg, theme.text_muted());
    assert_eq!(inactive.bg, theme.panel());
    assert!(!inactive.modifier.contains(Modifier::UNDERLINED));
    assert!(rows[35].trim().starts_with("Mem …"));
    assert!(rows[35].contains("? Keys"), "{}", rows[35]);

    let mut app = app_with_diff();
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let page = grid.join("\n");
    assert_eq!(trailing_spaces(&grid[3]), 2);
    assert!(grid[3].contains("Diff just now"), "{}", grid[3]);
    assert!(grid[3].contains("f Full"), "{}", grid[3]);
    assert!(!grid[3].contains("Status"));
    assert_eq!(page.matches("just now").count(), 2, "{page}");
    assert_eq!(page.matches("Status just now").count(), 1);
    assert_eq!(page.matches("Diff just now").count(), 1);
    let working_col = display_index(&grid[3], "Working").unwrap() as u16;
    let active = &buffer[(working_col, 3)];
    assert_eq!(active.fg, theme.text_primary());
    assert_eq!(active.bg, theme.control_active());
    assert!(active.modifier.contains(Modifier::BOLD));
    assert_ne!(active.bg, theme.accent_color());
    let staged_col = display_index(&grid[3], "Staged").unwrap() as u16;
    let inactive = &buffer[(staged_col, 3)];
    assert_eq!(inactive.fg, theme.text_muted());
    assert_eq!(inactive.bg, theme.page());
    assert!(!inactive.modifier.contains(Modifier::BOLD));

    let mut app = app_with_diff();
    let grid = snapshots::render_grid(&mut app, 100, 30);
    assert!(!grid[1].contains("Status"), "{}", grid[1]);
    assert!(grid[1].contains("● 1 conflict · 5 changes"), "{}", grid[1]);
    assert!(grid[3].contains("Diff just now"), "{}", grid[3]);
    assert_eq!(trailing_spaces(&grid[3]), 2);

    let mut app = app_with_diff();
    let grid = snapshots::render_grid(&mut app, 80, 24);
    assert!(grid[1].starts_with("  ▥ apps/demo"), "{}", grid[1]);
    assert!(grid[1].contains("● 1 conflict · 5 changes"), "{}", grid[1]);
    assert!(!grid[1].contains("Status"), "{}", grid[1]);
    assert_eq!(trailing_spaces(&grid[1]), 2);
    assert_eq!(trailing_spaces(&grid[3]), 2);

    let mut app = app_with_diff();
    let grid = snapshots::render_grid(&mut app, 60, 20);
    assert!(grid[1].starts_with("  ▥ apps/demo"), "{}", grid[1]);
    assert!(!grid[1].contains("●"), "{}", grid[1]);
}

#[test]
fn modal_anatomy_is_uniform_and_heights_follow_content() {
    let mut app = sample_app();
    app.open_settings();
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36), Some((30, 12, 60, 11)));
    let grid = snapshots::render_grid(&mut app, 120, 36);
    let theme = app.theme;
    let (x, y, width, height) = modal_box(&buffer, 120, 36).unwrap();
    assert_eq!(
        display_index(&grid[y as usize], "Settings"),
        Some(x as usize + 3)
    );
    assert_eq!(
        display_index(&grid[y as usize + 2], "General"),
        Some(x as usize + 3)
    );
    assert!(row_is_blank_inside(&buffer, y + 1, x, width));
    assert!(row_is_blank_inside(&buffer, y + 3, x, width));
    assert!(row_is_blank_inside(&buffer, y + 5, x, width));
    assert!(row_is_blank_inside(&buffer, y + height - 4, x, width));
    assert!(row_has_text_inside(&buffer, y + height - 3, x, width));
    assert!(row_is_blank_inside(&buffer, y + height - 2, x, width));
    let footer_row = grid[(y + height - 3) as usize].clone();
    let key_col = display_index(&footer_row, "j/k").unwrap() as u16;
    let label_col = display_index(&footer_row, "Move").unwrap() as u16;
    let key = &buffer[(key_col, y + height - 3)];
    let label = &buffer[(label_col, y + height - 3)];
    assert_eq!(key.fg, theme.accent_color());
    assert_eq!(label.fg, theme.text_muted());
    assert!(key.modifier.contains(Modifier::BOLD));
    assert_eq!(key.bg, theme.panel());
    assert!(main_blank(&buffer, 35, 22, 120));

    let mut app = sample_app();
    app.open_settings();
    app.settings_saving = true;
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 13);

    let mut app = sample_app();
    app.open_theme();
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 25);

    let mut app = snapshots::build_projects_app();
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 17);
    let mut app = sample_app();
    let mut state = snapshots::scan_state();
    state.scan.truncate(1);
    state.selected.retain(|name| name == "api");
    app.overlays.push(Overlay::Build(state));
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 15);

    let mut app = snapshots::build_intent_app();
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 14);

    let mut app = sample_app();
    app.set_language(Language::English);
    app.overlays.push(Overlay::Build({
        let mut state = snapshots::scan_state();
        state.step = crate::build::BuildStep::Preview;
        state.chosen_name = Some("polish-ui-spacing".to_string());
        state.preview = Some(snapshots::preview());
        state.preview_loading = false;
        state
    }));
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 18);

    let mut app = sample_app();
    snapshots::agent_app(&mut app);
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 11);
    snapshots::set_agent_name(&mut app);
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 16);

    let mut app = sample_app();
    app.open_run(None);
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 13);

    let mut app = snapshots::picker_app();
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 12);
    let mut app = snapshots::picker_app();
    if let Some(Overlay::Picker(picker)) = app.overlays.last_mut() {
        picker.items.truncate(1);
        picker.selected = 0;
    }
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 10);

    let mut app = snapshots::palette_app();
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 29);

    let mut app = snapshots::confirm_app(Language::English, false);
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 8);
    let mut app = snapshots::confirm_app(Language::English, true);
    let (_, buffer, _) = render(&mut app, 120, 36);
    let danger_height = modal_box(&buffer, 120, 36).unwrap().3;
    assert!(danger_height > 15 && danger_height <= 28, "{danger_height}");

    let mut app = sample_app();
    app.open_help();
    let (_, buffer, _) = render(&mut app, 120, 36);
    assert_eq!(modal_box(&buffer, 120, 36).unwrap().3, 28);
}

#[test]
fn every_modal_shares_padding_title_alignment_and_footer_gap() {
    let mut setups: Vec<(&str, App)> = Vec::new();
    let mut app = sample_app();
    app.open_settings();
    setups.push(("settings", app));
    let mut app = sample_app();
    app.open_help();
    setups.push(("help", app));
    let app = snapshots::palette_app();
    setups.push(("palette", app));
    let app = snapshots::picker_app();
    setups.push(("picker", app));
    let mut app = sample_app();
    app.open_run(None);
    setups.push(("input", app));
    let app = snapshots::confirm_app(Language::English, true);
    setups.push(("confirm", app));
    let mut app = sample_app();
    app.open_theme();
    setups.push(("theme", app));
    let mut app = sample_app();
    snapshots::agent_app(&mut app);
    setups.push(("agents_tools", app));
    let mut app = sample_app();
    snapshots::agent_app(&mut app);
    snapshots::set_agent_name(&mut app);
    setups.push(("agents_name", app));
    let app = snapshots::build_projects_app();
    setups.push(("build_projects", app));
    let mut app = sample_app();
    app.overlays.push(Overlay::Build({
        let mut state = snapshots::scan_state();
        state.step = crate::build::BuildStep::Preview;
        state.chosen_name = Some("polish-ui-spacing".to_string());
        state.preview = Some(snapshots::preview());
        state.preview_loading = false;
        state
    }));
    setups.push(("build_preview", app));
    let mut app = sample_app();
    app.open_context(None, None);
    setups.push(("context", app));

    for (name, mut app) in setups {
        let (_, buffer, _) = render(&mut app, 120, 36);
        let (x, y, width, height) =
            modal_box(&buffer, 120, 36).unwrap_or_else(|| panic!("{name}: modal box missing"));
        assert!(x >= 2 && y >= 1, "{name}: box out of bounds");
        assert!(
            x + width <= 118 && y + height <= 35,
            "{name}: box out of bounds"
        );
        assert_eq!(
            first_glyph_col(&buffer, y, x + 1, x + width - 1),
            Some(x + 3),
            "{name}: title must start two cells inside the border"
        );
        assert!(
            row_is_blank_inside(&buffer, y + 1, x, width),
            "{name}: top padding row must be blank"
        );
        let first_body =
            (y + 2..y + height - 1).find(|row| row_has_text_inside(&buffer, *row, x, width));
        if let Some(row) = first_body {
            assert!(
                first_glyph_col(&buffer, row, x + 1, x + width - 1) >= Some(x + 3),
                "{name}: body must keep two-cell horizontal padding"
            );
        }
        assert!(
            row_is_blank_inside(&buffer, y + height - 2, x, width),
            "{name}: bottom padding row must be blank"
        );
        if name == "context" {
            assert!(row_has_text_inside(&buffer, y + 2, x, width), "{name}");
            let grid = snapshots::render_grid(&mut app, 120, 36);
            assert!(
                grid[35].contains("Move"),
                "{name}: context keeps screen hints"
            );
            continue;
        }
        assert!(
            row_has_text_inside(&buffer, y + height - 3, x, width),
            "{name}: footer row must contain controls or hints"
        );
        assert!(
            row_is_blank_inside(&buffer, y + height - 4, x, width),
            "{name}: footer must be separated from the body by one blank row"
        );
        let main_x = app.sidebar_width(120);
        assert!(
            main_blank(&buffer, 35, main_x, 120),
            "{name}: app footer must not duplicate modal controls"
        );
    }
}

#[test]
fn snapshots_keep_terminal_width_and_reviewed_composition() {
    for (name, width, height, build) in cases() {
        let mut app = build();
        let grid = snapshots::render_grid(&mut app, width, height);
        assert_eq!(grid.len(), height as usize, "{name}");
        for (row, line) in grid.iter().enumerate() {
            assert_eq!(
                display_width(line),
                width as usize,
                "{name}: row {row} width drifted: {line}"
            );
        }
    }
    let mut app = sample_app();
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    assert!(main_blank(&buffer, 2, 22, 120));
    assert!(grid[3].contains("apps/demo") && grid[3].contains("AGENTS"));
    assert!(grid[4].contains("↳"));
    assert!(grid[5].contains("Source"));
    assert!(grid[6].contains("Ahead/behind"));
    assert!(main_blank(&buffer, 7, 22, 120));
    assert!(display_index(&grid[8], "─").is_some());
    assert_eq!(display_index(&grid[8], "──"), Some(24));
    assert!(grid[9].contains("Project") && grid[9].contains("Last"));
    assert_eq!(display_index(&grid[10], "▸ ● grazing-core"), Some(24));
    assert!(main_blank(&buffer, 12, 22, 120));
    assert_eq!(display_index(&grid[13], "─"), Some(24));
    assert!(grid[14].contains("grazing-core"));
    assert!(grid[17].contains("Last 0123456"));
    assert!(main_blank(&buffer, 18, 22, 120));

    let mut app = app_with_diff();
    let (_, buffer, _) = render_colored(&mut app, 120, 36);
    let grid = snapshots::render_grid(&mut app, 120, 36);
    assert!(main_blank(&buffer, 2, 22, 120));
    assert!(grid[3].contains("Working") && grid[3].contains("Diff just now"));
    assert!(grid[4].contains("untracked files not shown"));
    assert!(main_blank(&buffer, 5, 22, 120));
    assert_eq!(display_index(&grid[6], "─"), Some(24));
    assert!(grid[7].contains("Files"));
    assert!(grid[7].contains("grazing-core/…/dashboard_layout.rs"));
    assert!(grid[9].contains("grazing-core"));
    let mut zh_app = app_with_diff();
    zh_app.set_language(Language::SimplifiedChinese);
    let zh = snapshots::render_grid(&mut zh_app, 100, 30);
    let notice = &zh[4];
    assert!(notice.contains("有 2 个未跟踪文件未显示"), "{notice}");
    assert!(!notice.contains('…'), "{notice}");

    let rows = snapshots::render_grid(
        &mut snapshots::confirm_app(Language::English, true),
        120,
        36,
    );
    let joined = rows.join("\n");
    assert!(joined.contains("including non-Git files"), "{joined}");
    assert!(joined.contains("(AGENTS.md, ignored files)"), "{joined}");

    let zh_build = snapshots::render_grid(
        &mut snapshots::build_preview_app(Language::SimplifiedChinese),
        120,
        36,
    );
    let header = zh_build.iter().find(|row| row.contains("项目")).unwrap();
    let project_header = display_index(header, "基准").unwrap();
    let data_row = zh_build.iter().find(|row| row.contains("api")).unwrap();
    let base_col = display_index(data_row, "main").unwrap();
    assert_eq!(project_header, base_col, "{header}\n{data_row}");
    let worktree_header = display_index(header, "工作树").unwrap();
    let worktree_col = display_index(data_row, "/tmp/home").unwrap();
    assert_eq!(worktree_header, worktree_col, "{header}\n{data_row}");
}

#[test]
fn full_screen_snapshots_match_fixtures() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots");
    let update = std::env::var_os("UPDATE_SNAPSHOTS").is_some();
    for (name, width, height, build) in cases() {
        let mut app = build();
        let rows = snapshots::render_grid(&mut app, width, height);
        let actual = snapshots::snapshot(&rows);
        let path = dir.join(format!("{name}.snap"));
        if update {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(&path, &actual).unwrap();
            continue;
        }
        let expected = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("missing snapshot {}: {error}", path.display()))
            .replace("\r\n", "\n");
        assert_eq!(actual, expected, "snapshot mismatch: {name}");
    }
}
