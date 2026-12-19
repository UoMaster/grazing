use super::*;

type OverlayOpen = (&'static str, fn(&mut App));

#[test]
fn small_terminals_and_long_text_never_overflow() {
    let mut app = sample_app();
    app.workspaces[0].name = "a-very-long-workspace-name-that-keeps-going".to_string();
    app.workspaces[0].projects[0].name = "a-very-long-project-name-that-keeps-going".to_string();
    for (width, height) in [(40, 8), (44, 12), (64, 16), (120, 40)] {
        for view in [View::Overview, View::Changes, View::Activity] {
            app.view = view;
            app.overlays.clear();
            let (rows, _, _) = render(&mut app, width, height);
            assert_eq!(rows.len(), height as usize);
            assert!(rows.iter().all(|row| row.chars().count() == width as usize));
        }
        let open: [OverlayOpen; 6] = [
            ("help", |a| a.open_help()),
            ("palette", |a| a.open_palette()),
            ("context", |a| a.open_context(None, None)),
            ("input", |a| a.open_run(None)),
            ("theme", |a| a.open_theme()),
            ("settings", |a| a.open_settings()),
        ];
        for (name, open) in open {
            app.overlays.clear();
            open(&mut app);
            let (rows, _, _) = render(&mut app, width, height);
            assert_eq!(rows.len(), height as usize);
            assert!(
                rows.iter().all(|row| row.chars().count() == width as usize),
                "{name} at {width}x{height}"
            );
        }
        let mut state = BuildState::new_create(std::path::Path::new("/tmp/apps"));
        state.scan_loading = false;
        app.overlays.clear();
        app.overlays.push(Overlay::Build(state));
        let (rows, _, _) = render(&mut app, width, height);
        assert_eq!(rows.len(), height as usize);
    }
    let mut tiny = sample_app();
    let (rows, _, hits) = render(&mut tiny, 39, 7);
    let page = text(&rows);
    assert!(page.contains("Terminal too small"), "{page}");
    assert!(page.contains("39x7 · resize to at least 40x8"), "{page}");
    assert!(hits.is_empty());
    tiny.set_language(Language::SimplifiedChinese);
    let (rows, _, _) = render(&mut tiny, 39, 7);
    let page = text(&rows);
    assert!(has(&page, "终端太小"), "{page}");
    assert!(has(&page, "请调整到至少 40x8"), "{page}");
}

#[test]
fn monochrome_mode_keeps_selection_hover_and_status_readable() {
    let mut app = sample_app();
    app.theme = Theme::grazing().monochrome();
    let (_, buffer, hits) = render(&mut app, 120, 36);
    let page = (0..36)
        .map(|y| {
            (0..120)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(page.contains('▸') && page.contains('●'), "{page}");
    assert!(
        page.contains("Conflict") && page.contains("5") && !page.contains("Clean"),
        "{page}"
    );
    let selected_row = page
        .lines()
        .find(|line| line.contains("grazing-core") && line.contains('▸'))
        .expect("selected row missing");
    let y = page.lines().position(|line| line == selected_row).unwrap() as u16;
    let x = selected_row.find("grazing-core").unwrap() as u16;
    assert!(
        buffer[(x, y)].modifier.contains(Modifier::BOLD),
        "selected row is not bold"
    );
    app.hits = hits.clone();
    let row_hit = hits
        .iter()
        .find(|hit| matches!(hit.action, HitAction::Project(_)))
        .expect("project hit missing")
        .rect;
    app.mouse = (row_hit.x + 2, row_hit.y);
    let plain = buffer.clone();
    let (_, hovered, _) = render(&mut app, 120, 36);
    let cell = &hovered[(x, y)];
    assert!(
        cell.modifier.contains(Modifier::UNDERLINED) || plain[(x, y)].bg != cell.bg,
        "hover feedback missing"
    );
    assert!(
        cell.modifier.contains(Modifier::BOLD),
        "hover must not remove selection weight"
    );
    let monochrome = Theme::grazing().monochrome();
    assert_eq!(monochrome.selection(), ratatui::style::Color::Reset);
}
