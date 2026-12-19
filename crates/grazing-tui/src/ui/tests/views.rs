use super::*;

#[test]
fn overview_renders_bilingual_markers_and_copy() {
    let mut app = sample_app();
    let (rows, buffer, _) = render(&mut app, 120, 36);
    let page = text(&rows);
    for needle in [
        "Overview",
        "Changes",
        "Activity",
        "Workspaces",
        "Project",
        "Ahead",
        "Sync",
        "Pull",
        "Push",
        "Conflict",
        "Last",
        "grazing-core",
        "▸",
        "AGENTS",
        "? Keys",
        "^p Command",
        "t Theme",
        "s Settings",
        "q Quit",
    ] {
        assert!(page.contains(needle), "missing {needle:?}\n{page}");
    }
    let selected_row = rows
        .iter()
        .find(|row| row.contains("grazing-core") && !row.contains("Conflict") && row.contains("▸"))
        .expect("selected project row missing");
    assert!(selected_row.contains("grazing-core"), "{selected_row}");
    let marker_x = selected_row.find('▸').unwrap();
    let name_x = selected_row.find("grazing-core").unwrap();
    assert!(marker_x < name_x);
    let _ = buffer;
    app.set_language(Language::SimplifiedChinese);
    let (rows, _, _) = render(&mut app, 120, 36);
    let page = text(&rows);
    for needle in [
        "概览",
        "改动",
        "活动",
        "工作区",
        "项目",
        "领先",
        "同步",
        "落后",
        "推送",
        "冲突",
        "最新",
        "▸",
        "? 按键",
    ] {
        assert!(has(&page, needle), "missing {needle:?}\n{page}");
    }
}

#[test]
fn changes_renders_tree_patch_focus_and_bilingual_copy() {
    let mut app = app_with_diff();
    let (rows, _, _) = render(&mut app, 120, 34);
    let page = text(&rows);
    for needle in [
        "Working",
        "Staged",
        "Base",
        "f Full",
        "2 untracked files not included in this diff",
        "▾ grazing-core",
        "src",
        "README.md",
        "diff --git",
        "+new line",
        "-old line",
        "w/S/b Mode",
    ] {
        assert!(page.contains(needle), "missing {needle:?}\n{page}");
    }
    let file = app
        .changes
        .current_file()
        .expect("file selected")
        .path
        .clone();
    let name = file.rsplit('/').next().unwrap_or(&file).to_string();
    assert!(
        rows.iter()
            .any(|row| row.contains("▸") && row.contains(&name)),
        "{page}"
    );
    app.changes.patch_focus = true;
    let (rows, _, _) = render(&mut app, 120, 34);
    let page = text(&rows);
    assert!(
        page.lines()
            .any(|line| line.contains("▸") && line.contains("grazing-core/")),
        "{page}"
    );
    app.changes.patch_focus = false;
    app.changes.fullscreen = true;
    let (rows, _, _) = render(&mut app, 120, 34);
    let page = text(&rows);
    assert!(!page.contains("Overview"), "{page}");
    assert!(page.contains("f Exit full"), "{page}");
    assert!(page.contains("README.md"), "{page}");
    app.changes.fullscreen = false;
    app.set_language(Language::SimplifiedChinese);
    let (rows, _, _) = render(&mut app, 120, 34);
    let page = text(&rows);
    for needle in [
        "未暂存",
        "已暂存",
        "基准",
        "全屏",
        "有 2 个未跟踪文件未包含在此 diff 中",
    ] {
        assert!(has(&page, needle), "missing {needle:?}\n{page}");
    }
}

#[test]
fn activity_renders_logs_and_empty_state() {
    let mut app = sample_app();
    app.view = View::Activity;
    app.focus = Focus::Main;
    let (rows, _, _) = render(&mut app, 100, 24);
    let page = text(&rows);
    assert!(page.contains("Activity"), "{page}");
    assert!(page.contains("Operations appear here"), "{page}");
    assert!(page.contains("x Run command · n New workspace"), "{page}");
    app.activity
        .push(crate::app::LogKind::Command, "▸ cargo test");
    app.activity
        .push(crate::app::LogKind::Output, "ok. 20 passed");
    app.activity.push(crate::app::LogKind::Error, "✕ failed");
    let (rows, _, _) = render(&mut app, 100, 24);
    let page = text(&rows);
    assert!(page.contains("▸ cargo test"), "{page}");
    assert!(page.contains("ok. 20 passed"), "{page}");
    assert!(page.contains("3 lines"), "{page}");
    app.set_language(Language::SimplifiedChinese);
    let (rows, _, _) = render(&mut app, 100, 24);
    let page = text(&rows);
    assert!(has(&page, "活动"), "{page}");
    assert!(has(&page, "3 行"), "{page}");
}
