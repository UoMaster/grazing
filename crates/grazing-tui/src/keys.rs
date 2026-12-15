use crate::app::{App, Command, Focus, View};
use crate::build::BuildStep;
use crate::hit::{self, HitAction, ScrollArea};
use crate::input;
use crate::overlay::Overlay;

mod build;
mod overlay;
use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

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
            if app.changes.current_file().is_some() {
                app.changes.patch_focus = !app.changes.patch_focus;
                app.dirty = true;
            }
        }
        View::Activity => {}
    }
}

fn back(app: &mut App) {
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

pub fn mouse(app: &mut App, event: MouseEvent) {
    app.mouse = (event.column, event.row);
    match event.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            let action = hit::at(&app.hits, event.column, event.row);
            app.mouse_state.press(event.column, event.row, action);
            app.update_hover();
        }
        MouseEventKind::Drag(MouseButton::Left) => {
            let dragged = app.mouse_state.drag(event.column, event.row);
            app.update_hover();
            app.dirty |= dragged;
        }
        MouseEventKind::Up(MouseButton::Left) => {
            let (press, selection, screen) = app.mouse_state.finish();
            if let Some(selection) = selection.filter(|selection| selection.dragged()) {
                let text = selection.text(&screen);
                if !text.is_empty() {
                    let chars = text.chars().count();
                    app.copy_text(text, &format!("{chars} chars"));
                }
                app.dirty = true;
            } else if let Some(press) = press {
                if let Some(action) = press.action {
                    let released = hit::at(&app.hits, event.column, event.row);
                    if released.as_ref() == Some(&action) {
                        dispatch_hit(app, action);
                    }
                } else if matches!(
                    app.overlays.last(),
                    Some(Overlay::Palette(_) | Overlay::Context(_))
                ) {
                    app.overlays.pop();
                    app.dirty = true;
                }
            }
            app.update_hover();
        }
        MouseEventKind::Down(MouseButton::Right) => {
            let Some(action) = hit::at(&app.hits, event.column, event.row) else {
                return;
            };
            let anchor = Some((event.column, event.row));
            match action {
                HitAction::Workspace(id) => {
                    app.set_workspace(&id);
                    app.open_context(None, anchor);
                }
                HitAction::Project(project) => {
                    app.project = Some(project.clone());
                    app.open_context(Some(project), anchor);
                }
                _ => {}
            }
        }
        MouseEventKind::ScrollDown => scroll(app, event.column, event.row, 3),
        MouseEventKind::ScrollUp => scroll(app, event.column, event.row, -3),
        MouseEventKind::Moved => {
            app.dirty |= app.update_hover();
        }
        _ => {}
    }
}

fn dispatch_hit(app: &mut App, action: HitAction) {
    match action {
        HitAction::Workspace(id) => {
            app.set_workspace(&id);
            app.focus = Focus::Main;
        }
        HitAction::Group(key) => app.toggle_group(&key),
        HitAction::Project(project) => {
            app.select_project(&project);
        }
        HitAction::Tab(view) => app.switch_view(view),
        HitAction::Footer(command) => app.execute(command),
        HitAction::WorkspaceSwitcher => app.open_palette(),
        HitAction::SidebarFilter => app.start_filter(),
        HitAction::PaletteItem(index) => {
            if let Some(Overlay::Palette(palette)) = app.overlays.last_mut() {
                palette.selected = index;
            }
            let command = match app.overlays.last() {
                Some(Overlay::Palette(palette)) => palette.current_command(),
                _ => None,
            };
            if let Some(command) = command {
                app.overlays.pop();
                app.execute(command);
            }
        }
        HitAction::PickerItem(index) => {
            if let Some(Overlay::Picker(picker)) = app.overlays.last_mut() {
                picker.selected = index;
            }
            app.picker_choose();
        }
        HitAction::BuildProject(index) => app.build_toggle_row(index),
        HitAction::BuildBase(index) => {
            if let Some(Overlay::Build(state)) = app.overlays.last_mut() {
                state.base_cursor = index;
            }
            app.build_next();
        }
        HitAction::BuildDirFocus => {
            if let Some(Overlay::Build(state)) = app.overlays.last_mut() {
                state.dir_focus = true;
                state.filtering = false;
            }
        }
        HitAction::BuildFilterFocus => {
            if let Some(Overlay::Build(state)) = app.overlays.last_mut() {
                state.dir_focus = false;
                state.filtering = true;
            }
        }
        HitAction::BuildToggleAll => app.build_toggle_all(),
        HitAction::BuildNext => app.build_next(),
        HitAction::BuildBack => app.build_back(),
        HitAction::BuildCreate => app.build_create(),
        HitAction::AgentTool(index) => app.agent_pick(index),
        HitAction::AgentPrimary => app.agent_submit(),
        HitAction::AgentCancel => app.agent_back(),
        HitAction::ConfirmPrimary => app.apply_confirm(),
        HitAction::ConfirmCancel => {
            app.overlays.pop();
        }
        HitAction::ConfirmToggleForce => {
            if let Some(Overlay::Confirm(confirm)) = app.overlays.last_mut() {
                confirm.force = !confirm.force;
            }
        }
        HitAction::ConfirmToggleKeep => {
            if let Some(Overlay::Confirm(confirm)) = app.overlays.last_mut() {
                confirm.keep_branches = !confirm.keep_branches;
            }
        }
        HitAction::ConfirmToggleAutostash => {
            if let Some(Overlay::Confirm(confirm)) = app.overlays.last_mut() {
                confirm.autostash = !confirm.autostash;
            }
        }
        HitAction::ThemeSelect(index) => app.theme_select(index),
        HitAction::ThemeApply => app.theme_apply(),
        HitAction::ThemeCancel => app.theme_cancel(),
        HitAction::ContextItem(index) => {
            if let Some(Overlay::Context(context)) = app.overlays.last_mut() {
                context.selected = index;
            }
            let command = match app.overlays.last() {
                Some(Overlay::Context(context)) => context.current_command(),
                _ => None,
            };
            if let Some(command) = command {
                app.overlays.pop();
                app.execute(command);
            }
        }
        HitAction::HelpClose => {
            app.overlays.pop();
        }
        HitAction::InputSubmit => app.submit_input(),
        HitAction::OverlayClose => {
            app.overlays.pop();
        }
        HitAction::PatchFocus => {
            app.changes.patch_focus = true;
        }
        HitAction::SelectFile(index) => {
            app.changes.selected = index;
            app.changes.scroll = 0;
            app.changes.patch_focus = false;
            app.changes.prepare_patch();
            app.focus = Focus::Main;
        }
        HitAction::ActivityArea => {
            app.focus = Focus::Main;
            app.view = View::Activity;
        }
        HitAction::Scroll(area) => match area {
            ScrollArea::Sidebar => app.focus = Focus::Sidebar,
            ScrollArea::Activity => app.focus = Focus::Main,
            _ => {}
        },
    }
    app.dirty = true;
}

fn scroll(app: &mut App, x: u16, y: u16, delta: isize) {
    let Some(area) = hit::scroll_area(&app.hits, x, y) else {
        return;
    };
    match area {
        ScrollArea::Sidebar => app.move_workspace(delta.signum()),
        ScrollArea::Overview => {
            app.focus = Focus::Main;
            app.move_main(delta.signum());
        }
        ScrollArea::Ship => {
            app.focus = Focus::Main;
            app.move_main(delta.signum());
        }
        ScrollArea::Files => app.changes.move_selection(delta.signum()),
        ScrollArea::Patch => {
            app.changes.patch_focus = true;
            app.scroll_patch(delta);
        }
        ScrollArea::Activity => app.activity.scroll(delta),
        ScrollArea::Palette => {
            if let Some(Overlay::Palette(palette)) = app.overlays.last_mut() {
                palette.move_selection(delta.signum());
            }
        }
        ScrollArea::Picker => {
            if let Some(Overlay::Picker(picker)) = app.overlays.last_mut() {
                picker.move_selection(delta.signum());
            }
        }
        ScrollArea::Help => {
            if let Some(Overlay::Help(help)) = app.overlays.last_mut() {
                help.scroll = help.scroll.saturating_add_signed(delta);
            }
        }
        ScrollArea::Build => {
            if let Some(Overlay::Build(state)) = app.overlays.last_mut() {
                if state.step == BuildStep::Projects {
                    state.move_cursor(delta.signum());
                } else if state.step == BuildStep::Bases {
                    state.move_base(delta.signum());
                }
            }
        }
        ScrollArea::Context => {
            if let Some(Overlay::Context(context)) = app.overlays.last_mut() {
                context.move_selection(delta.signum());
            }
        }
    }
    app.dirty = true;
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
