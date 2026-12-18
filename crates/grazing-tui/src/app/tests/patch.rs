use super::*;
use crate::data::DiffSnapshot;
use grazing_schema::FileEntry;

const PATCH: &str = "diff --git a/src/app.rs b/src/app.rs
index 1111111..2222222 100644
--- a/src/app.rs
+++ b/src/app.rs
@@ -10,3 +10,4 @@ fn main() {
     let alpha = 1;
-    let beta = 2;
+    let beta = 2; let gamma = \"a long added line that keeps going and going until it reaches the very end TAIL_END\";
     Ok(())
";

fn app_with_patch() -> App {
    let mut app = app_with_snapshot();
    app.view = View::Changes;
    app.focus = crate::app::Focus::Main;
    app.changes.snapshot = Some(DiffSnapshot {
        files: vec![FileEntry {
            project: "grazing-core".to_string(),
            path: "src/app.rs".to_string(),
            additions: 2,
            deletions: 1,
            binary: false,
        }],
        errors: Vec::new(),
        untracked: 0,
        loaded_at: std::time::Instant::now(),
    });
    app.changes.rebuild();
    app.changes.jump_cursor(true);
    app.changes.patch_text = Some(PATCH.to_string());
    app.changes.note_patch(PATCH);
    app.changes.patch_loading = false;
    app.changes.patch_error = None;
    app.changes.invalidate_patch_rows();
    app
}

fn render_rows(app: &mut App, width: u16, height: u16) -> Vec<String> {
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
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect()
}

#[test]
fn shows_old_and_new_line_numbers_from_hunks() {
    let mut app = app_with_patch();
    let rows = render_rows(&mut app, 120, 30);
    let alpha = rows
        .iter()
        .find(|row| row.contains("let alpha"))
        .expect("alpha missing");
    assert!(alpha.contains("10 10"), "{alpha}");
    let beta = rows
        .iter()
        .find(|row| row.contains("let beta"))
        .expect("beta missing");
    assert!(beta.contains("11"), "{beta}");
    assert!(!beta.contains("10"), "{beta}");
}

#[test]
fn wraps_long_lines_without_losing_text() {
    let mut app = app_with_patch();
    assert!(app.changes.wrap);
    let rows = render_rows(&mut app, 120, 30);
    let text = rows.join("\n");
    assert!(text.contains("TAIL_END"), "{text}");
    assert!(!text.contains('›'), "{text}");
    let tail = rows
        .iter()
        .find(|row| row.contains("TAIL_END"))
        .expect("tail row missing");
    assert!(!tail.contains("11"), "{tail}");
}

#[test]
fn toggling_wrap_restores_horizontal_pan() {
    let mut app = app_with_patch();
    let rows = render_rows(&mut app, 120, 30);
    assert!(rows.join("\n").contains("TAIL_END"));
    crate::keys::key(&mut app, key(KeyCode::Char('W')));
    assert!(!app.changes.wrap);
    let rows = render_rows(&mut app, 120, 30);
    let text = rows.join("\n");
    assert!(!text.contains("TAIL_END"), "{text}");
    assert!(text.contains('↔'), "{text}");
    crate::keys::key(&mut app, key(KeyCode::Enter));
    assert!(app.changes.patch_focus);
    for _ in 0..12 {
        crate::keys::key(&mut app, key(KeyCode::Char('l')));
    }
    let rows = render_rows(&mut app, 120, 30);
    let text = rows.join("\n");
    assert!(text.contains("TAIL_END"), "{text}");
}

#[test]
fn wraps_at_word_boundaries_with_hard_breaks_for_long_tokens() {
    let numbers = vec![(Some(1), Some(1)); 2];
    let rows = crate::app::changes::build_patch_rows("one two three\nabcdefghij", &numbers, 7);
    let segments = rows
        .iter()
        .map(|row| (row.line, row.column, row.width))
        .collect::<Vec<_>>();
    assert_eq!(
        segments,
        vec![(0, 0, 4), (0, 4, 4), (0, 8, 5), (1, 0, 7), (1, 7, 3),]
    );
    assert_eq!(rows[0].old, Some(1));
    assert_eq!(rows[1].old, None);
}
