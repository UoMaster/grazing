use crate::app::{App, Command, Focus, View};
use crate::input;

mod build;
mod mouse;
mod overlay;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
pub use mouse::mouse;

pub fn key(app: &mut App, key: KeyEvent) {
    if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
        return;
    }
    app.dirty = true;
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
        app.quit();
        return;
    }
    if !app.overlays.is_empty() {
        overlay::overlay_key(app, key);
        return;
    }
    if app.filter_active {
        filter_key(app, key);
        return;
    }
    main_key(app, key);
}

fn main_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char('?') => app.open_help(),
        KeyCode::Char('t') => app.open_theme(),
        KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => app.open_palette(),
        KeyCode::Char(':') => app.open_palette(),
        KeyCode::Char('q') => app.quit(),
        KeyCode::Char('n') => app.open_build_create(),
        KeyCode::Char('a') => app.open_build_add(),
        KeyCode::Char('s') => app.execute(Command::SyncWorkspace),
        KeyCode::Char('x') => app.execute(Command::Run),
        KeyCode::Char('m') => {
            if app.focus == Focus::Sidebar {
                app.open_context(None, None);
            } else if let Some(project) = app.project.clone() {
                app.open_context(Some(project), None);
            } else {
                app.open_context(None, None);
            }
        }
        KeyCode::Char('d') => app.execute(Command::OpenChanges(None)),
        KeyCode::Char('D') => {
            if let Some(project) = app.project.clone() {
                app.execute(Command::OpenChanges(Some(project)));
            }
        }
        KeyCode::Char('f') if app.view == View::Changes => app.toggle_fullscreen(),
        KeyCode::Char('1') => app.switch_view(View::Overview),
        KeyCode::Char('2') => app.switch_view(View::Changes),
        KeyCode::Char('3') => app.switch_view(View::Activity),
        KeyCode::Char('4') => app.switch_view(View::Ship),
        KeyCode::Tab => app.switch_view(app.view.next()),
        KeyCode::BackTab => app.switch_view(app.view.previous()),
        KeyCode::Char('r') => app.refresh(),
        KeyCode::Char('u') => app.execute(Command::Upgrade),
        KeyCode::Char('y') => {
            if app.focus == Focus::Main
                && let Some(project) = app.project.clone()
            {
                app.execute(Command::CopyProjectPath(project));
            } else {
                app.execute(Command::CopyWorkspacePath);
            }
        }
        KeyCode::Char('o') => {
            if app.focus == Focus::Main
                && let Some(project) = app.project.clone()
            {
                app.execute(Command::OpenProjectPath(project));
            } else {
                app.execute(Command::OpenWorkspacePath);
            }
        }
        KeyCode::Char('/') => app.start_filter(),
        KeyCode::Char('z') => app.toggle_sidebar(),
        KeyCode::Char('[') => cycle_workspace(app, -1),
        KeyCode::Char(']') => cycle_workspace(app, 1),
        KeyCode::Char('j') | KeyCode::Down => selection_move(app, 1),
        KeyCode::Char('k') | KeyCode::Up => selection_move(app, -1),
        KeyCode::Char('g') => jump(app, true),
        KeyCode::Char('G') => jump(app, false),
        KeyCode::PageDown => selection_move(app, 10),
        KeyCode::PageUp => selection_move(app, -10),
        KeyCode::Left => {
            if app.focus == Focus::Main && app.sidebar_visible {
                app.focus = Focus::Sidebar;
                app.dirty = true;
            } else if app.focus == Focus::Sidebar
                && let Some(group) = app.selected_group()
            {
                app.toggle_group(&group);
            }
        }
        KeyCode::Right if app.focus == Focus::Sidebar => {
            app.focus = Focus::Main;
            app.dirty = true;
        }
        KeyCode::Char('h')
            if app.view == View::Changes && app.focus == Focus::Main && app.changes.patch_focus =>
        {
            app.scroll_patch_x(-8);
            app.dirty = true;
        }
        KeyCode::Char('l')
            if app.view == View::Changes && app.focus == Focus::Main && app.changes.patch_focus =>
        {
            app.scroll_patch_x(8);
            app.dirty = true;
        }
        KeyCode::Char('0')
            if app.view == View::Changes && app.focus == Focus::Main && app.changes.patch_focus =>
        {
            app.changes.patch_x = 0;
            app.dirty = true;
        }
        KeyCode::Char('h')
            if app.view == View::Changes
                && app.focus == Focus::Main
                && !app.changes.patch_focus =>
        {
            app.changes.fold_left();
            app.dirty = true;
        }
        KeyCode::Char('l')
            if app.view == View::Changes
                && app.focus == Focus::Main
                && !app.changes.patch_focus =>
        {
            app.changes.fold_right();
            app.dirty = true;
        }
        KeyCode::Char(' ')
            if app.view == View::Changes
                && app.focus == Focus::Main
                && !app.changes.patch_focus =>
        {
            let cursor = app.changes.cursor;
            app.changes.toggle_dir_at(cursor);
            app.dirty = true;
        }
        KeyCode::Char('h') if app.focus == Focus::Sidebar => {
            if let Some(group) = app.selected_group() {
                app.toggle_group(&group);
            }
        }
        KeyCode::Char('l') if app.focus == Focus::Sidebar => {
            if let Some(group) = app.selected_group() {
                app.sidebar_collapsed.remove(&group);
                app.dirty = true;
            }
        }
        KeyCode::Enter => enter(app),
        KeyCode::Esc => back(app),
        KeyCode::Char('w') if app.view == View::Changes => {
            app.execute(Command::SetDiffMode(crate::data::DiffMode::Working))
        }
        KeyCode::Char('S') if app.view == View::Changes => {
            app.execute(Command::SetDiffMode(crate::data::DiffMode::Staged))
        }
        KeyCode::Char('S') => app.execute(Command::ShipWorkspace),
        KeyCode::Char('C') => app.execute(Command::CheckWorkspace),
        KeyCode::Char('L') => app.execute(Command::LandWorkspace),
        KeyCode::Char('b') if app.view == View::Changes => {
            app.execute(Command::SetDiffMode(crate::data::DiffMode::Base))
        }
        KeyCode::Char('A') if app.view == View::Changes => {
            let project = if app.changes.project.is_some() {
                None
            } else {
                app.project.clone()
            };
            app.open_changes(project);
        }
        KeyCode::Char('W') if app.view == View::Changes => app.toggle_wrap(),
        KeyCode::Char('e') if app.view == View::Activity && app.activity.running() => {
            app.confirm_cancel_job()
        }
        _ => {}
    }
}

fn selection_move(app: &mut App, delta: isize) {
    if app.focus == Focus::Sidebar {
        app.move_workspace(delta);
    } else {
        app.move_main(delta);
    }
    app.dirty = true;
}

fn cycle_workspace(app: &mut App, delta: isize) {
    let focus = app.focus;
    app.move_workspace(delta);
    app.focus = focus;
    app.dirty = true;
}

fn jump(app: &mut App, first: bool) {
    if app.focus == Focus::Sidebar {
        let ids = app.visible_workspaces();
        let target = if first { ids.first() } else { ids.last() };
        if let Some(id) = target.cloned() {
            app.set_workspace(&id);
            app.focus = Focus::Sidebar;
        }
    } else if first {
        app.first_main();
    } else {
        app.last_main();
    }
    app.dirty = true;
}

fn enter(app: &mut App) {
    if app.focus == Focus::Sidebar {
        app.focus = Focus::Main;
        app.dirty = true;
        return;
    }
    match app.view {
        View::Overview | View::Ship => {
            let project = app.project.clone();
            app.open_context(project, None);
        }
        View::Changes => {
            app.changes.activate();
            app.dirty = true;
        }
        View::Activity => {}
    }
}

fn back(app: &mut App) {
    if app.view == View::Changes && app.changes.fullscreen {
        app.changes.fullscreen = false;
        app.dirty = true;
        return;
    }
    if app.view == View::Changes && app.changes.patch_focus {
        app.changes.patch_focus = false;
        app.dirty = true;
        return;
    }
    if app.focus == Focus::Main && app.sidebar_visible {
        app.focus = Focus::Sidebar;
        app.dirty = true;
    }
}

fn filter_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.end_filter(true),
        KeyCode::Enter => app.end_filter(false),
        KeyCode::Up => app.move_workspace(-1),
        KeyCode::Down => app.move_workspace(1),
        _ => {
            let changed = input::edit(&mut app.sidebar_filter, key.code, key.modifiers);
            if changed {
                app.clamp_selection_to_filter();
                app.dirty = true;
            }
        }
    }
}

pub fn paste(app: &mut App, text: String) {
    if let Some(target) = overlay::active_text(app) {
        target.insert_str(&text);
        app.dirty = true;
    } else if app.overlays.is_empty() && app.filter_active {
        app.sidebar_filter.insert_str(&text);
        app.clamp_selection_to_filter();
        app.dirty = true;
    }
}
