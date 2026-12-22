use super::build::build_key;
use crate::app::App;
use crate::build::BuildStep;
use crate::input;
use crate::overlay::{AgentStep, Overlay, PaletteOverlay};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(super) fn overlay_key(app: &mut App, key: KeyEvent) {
    match app.overlays.last() {
        Some(Overlay::Help(_)) => help_key(app, key),
        Some(Overlay::Palette(_)) => palette_key(app, key),
        Some(Overlay::Confirm(_)) => confirm_key(app, key),
        Some(Overlay::Input(_)) => input_key(app, key),
        Some(Overlay::Picker(_)) => picker_key(app, key),
        Some(Overlay::Build(_)) => build_key(app, key),
        Some(Overlay::AgentTools(_)) => app.agent_key(key),
        Some(Overlay::Context(_)) => context_key(app, key),
        Some(Overlay::Theme(_)) => theme_key(app, key),
        Some(Overlay::Settings(_)) => settings_key(app, key),
        Some(Overlay::Runtime(_)) => runtime_key(app, key),
        Some(Overlay::RuntimeParams(_)) => runtime_params_key(app, key),
        None => {}
    }
}

pub(super) fn help_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Enter | KeyCode::Char('?') | KeyCode::Char('q') => {
            app.overlays.pop();
        }
        KeyCode::Char('j') | KeyCode::Down => {
            if let Some(Overlay::Help(help)) = app.overlays.last_mut() {
                help.scroll = help.scroll.saturating_add(1);
            }
        }
        KeyCode::Char('k') | KeyCode::Up => {
            if let Some(Overlay::Help(help)) = app.overlays.last_mut() {
                help.scroll = help.scroll.saturating_sub(1);
            }
        }
        KeyCode::PageDown => {
            if let Some(Overlay::Help(help)) = app.overlays.last_mut() {
                help.scroll = help.scroll.saturating_add(10);
            }
        }
        KeyCode::PageUp => {
            if let Some(Overlay::Help(help)) = app.overlays.last_mut() {
                help.scroll = help.scroll.saturating_sub(10);
            }
        }
        KeyCode::Char('g') | KeyCode::Home => {
            if let Some(Overlay::Help(help)) = app.overlays.last_mut() {
                help.scroll = 0;
            }
        }
        _ => {}
    }
    app.dirty = true;
}

pub(super) fn palette_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            app.overlays.pop();
        }
        KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.overlays.pop();
        }
        KeyCode::Enter => {
            let command = match app.overlays.last() {
                Some(Overlay::Palette(palette)) => palette.current_command(),
                _ => None,
            };
            if let Some(command) = command {
                app.overlays.pop();
                app.execute(command);
            }
        }
        KeyCode::Down => {
            if let Some(Overlay::Palette(palette)) = app.overlays.last_mut() {
                palette.move_selection(1);
            }
        }
        KeyCode::Up => {
            if let Some(Overlay::Palette(palette)) = app.overlays.last_mut() {
                palette.move_selection(-1);
            }
        }
        KeyCode::PageDown => {
            if let Some(Overlay::Palette(palette)) = app.overlays.last_mut() {
                palette.move_selection(10);
            }
        }
        KeyCode::PageUp => {
            if let Some(Overlay::Palette(palette)) = app.overlays.last_mut() {
                palette.move_selection(-10);
            }
        }
        _ => edit_palette(app, key),
    }
    app.dirty = true;
}

pub(super) fn edit_palette(app: &mut App, key: KeyEvent) {
    let Some(Overlay::Palette(palette)) = app.overlays.last_mut() else {
        return;
    };
    let before = palette.input.value.clone();
    input::edit(&mut palette.input, key.code, key.modifiers);
    if palette.input.value != before {
        palette.selected = 0;
        palette.scroll = 0;
    }
}

pub(super) fn confirm_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            app.overlays.pop();
        }
        KeyCode::Enter => app.apply_confirm(),
        KeyCode::Char('f') => {
            if let Some(Overlay::Confirm(confirm)) = app.overlays.last_mut()
                && confirm.toggles
            {
                confirm.force = !confirm.force;
            }
        }
        KeyCode::Char('b') => {
            if let Some(Overlay::Confirm(confirm)) = app.overlays.last_mut()
                && confirm.toggles
            {
                confirm.keep_branches = !confirm.keep_branches;
            }
        }
        KeyCode::Char('x') => {
            if let Some(Overlay::Confirm(confirm)) = app.overlays.last_mut()
                && confirm.toggles
            {
                confirm.force_branch = !confirm.force_branch;
            }
        }
        KeyCode::Char('j') | KeyCode::Down => confirm_scroll(app, 1),
        KeyCode::Char('k') | KeyCode::Up => confirm_scroll(app, -1),
        KeyCode::PageDown => confirm_scroll(app, 10),
        KeyCode::PageUp => confirm_scroll(app, -10),
        _ => {}
    }
    app.dirty = true;
}

fn confirm_scroll(app: &mut App, delta: isize) {
    app.scroll_confirm(delta);
}

pub(super) fn settings_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.settings_close(),
        KeyCode::Char('j') | KeyCode::Down => app.settings_move(1),
        KeyCode::Char('k') | KeyCode::Up => app.settings_move(-1),
        KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Char('l') | KeyCode::Right => {
            app.settings_change()
        }
        KeyCode::Char('h') | KeyCode::Left => app.settings_change(),
        _ => {}
    }
    app.dirty = true;
}

pub(super) fn input_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            app.overlays.pop();
        }
        KeyCode::Enter => app.submit_input(),
        KeyCode::Up => history(app, -1),
        KeyCode::Down => history(app, 1),
        _ => {
            if let Some(Overlay::Input(input_state)) = app.overlays.last_mut()
                && input::edit(&mut input_state.input, key.code, key.modifiers)
            {
                input_state.error = None;
            }
        }
    }
    app.dirty = true;
}

pub(super) fn history(app: &mut App, delta: isize) {
    let history = app.command_history.clone();
    if history.is_empty() {
        return;
    }
    let Some(Overlay::Input(state)) = app.overlays.last_mut() else {
        return;
    };
    let current = state
        .history_index
        .unwrap_or(history.len())
        .min(history.len());
    let next = (current as isize + delta).clamp(0, history.len() as isize) as usize;
    state.history_index = if next == history.len() {
        None
    } else {
        Some(next)
    };
    let value = if next == history.len() {
        String::new()
    } else {
        history[next].clone()
    };
    state.input.set(value);
    state.error = None;
}

pub(super) fn picker_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.picker_cancel(),
        KeyCode::Enter => app.picker_choose(),
        KeyCode::Down => {
            if let Some(Overlay::Picker(picker)) = app.overlays.last_mut() {
                picker.move_selection(1);
            }
        }
        KeyCode::Up => {
            if let Some(Overlay::Picker(picker)) = app.overlays.last_mut() {
                picker.move_selection(-1);
            }
        }
        KeyCode::PageDown => {
            if let Some(Overlay::Picker(picker)) = app.overlays.last_mut() {
                picker.move_selection(10);
            }
        }
        KeyCode::PageUp => {
            if let Some(Overlay::Picker(picker)) = app.overlays.last_mut() {
                picker.move_selection(-10);
            }
        }
        _ => {
            if let Some(Overlay::Picker(picker)) = app.overlays.last_mut() {
                let before = picker.input.value.clone();
                input::edit(&mut picker.input, key.code, key.modifiers);
                if picker.input.value != before {
                    picker.selected = 0;
                    picker.scroll = 0;
                }
            }
        }
    }
    app.dirty = true;
}

pub(super) fn theme_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.theme_cancel(),
        KeyCode::Enter => app.theme_apply(),
        KeyCode::Char('j') | KeyCode::Down => app.theme_move(1),
        KeyCode::Char('k') | KeyCode::Up => app.theme_move(-1),
        KeyCode::PageDown => app.theme_move(10),
        KeyCode::PageUp => app.theme_move(-10),
        KeyCode::Home => app.theme_select(0),
        KeyCode::End => {
            if let Some(index) = crate::theme::THEME_NAMES.len().checked_sub(1) {
                app.theme_select(index);
            }
        }
        _ => {}
    }
    app.dirty = true;
}

pub(super) fn context_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            app.overlays.pop();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if let Some(Overlay::Context(context)) = app.overlays.last_mut() {
                context.move_selection(1);
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if let Some(Overlay::Context(context)) = app.overlays.last_mut() {
                context.move_selection(-1);
            }
        }
        KeyCode::Enter => {
            let command = match app.overlays.last() {
                Some(Overlay::Context(context)) => context.current_command(),
                _ => None,
            };
            if let Some(command) = command {
                app.overlays.pop();
                app.execute(command);
            }
        }
        _ => {}
    }
    app.dirty = true;
}

pub(super) fn runtime_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Enter => {
            app.overlays.pop();
        }
        KeyCode::Char('j') | KeyCode::Down => app.runtime_overlay_scroll(1),
        KeyCode::Char('k') | KeyCode::Up => app.runtime_overlay_scroll(-1),
        KeyCode::PageDown => app.runtime_overlay_scroll(10),
        KeyCode::PageUp => app.runtime_overlay_scroll(-10),
        KeyCode::Char('g') | KeyCode::Home => app.runtime_overlay_jump(false),
        KeyCode::Char('G') | KeyCode::End => app.runtime_overlay_jump(true),
        _ => {}
    }
    app.dirty = true;
}

pub(super) fn runtime_params_key(app: &mut App, key: KeyEvent) {
    if let Some(Overlay::RuntimeParams(state)) = app.overlays.last()
        && state.submitting
    {
        if key.code == KeyCode::Esc {
            app.overlays.pop();
            app.dirty = true;
        }
        return;
    }
    match key.code {
        KeyCode::Esc => {
            app.overlays.pop();
        }
        KeyCode::Enter => app.submit_runtime_params(),
        KeyCode::Tab | KeyCode::Down => app.runtime_params_move(1),
        KeyCode::BackTab | KeyCode::Up => app.runtime_params_move(-1),
        _ => app.runtime_params_edit(key),
    }
    app.dirty = true;
}

pub(super) fn active_text(app: &mut App) -> Option<&mut input::TextInput> {
    match app.overlays.last_mut() {
        Some(Overlay::Palette(PaletteOverlay { input, .. })) => Some(input),
        Some(Overlay::Input(state)) => Some(&mut state.input),
        Some(Overlay::Picker(picker)) => Some(&mut picker.input),
        Some(Overlay::Build(state)) => match state.step {
            BuildStep::Projects if state.dir_focus => Some(&mut state.dir),
            BuildStep::Projects if state.filtering => Some(&mut state.filter),
            BuildStep::Intent => Some(&mut state.intent),
            BuildStep::Name if state.name.manual_mode => Some(&mut state.name.manual),
            _ => None,
        },
        Some(Overlay::AgentTools(state)) => match state.step {
            AgentStep::Name => Some(&mut state.input),
            AgentStep::Tools => None,
        },
        Some(Overlay::RuntimeParams(state)) => {
            let index = state.selected.min(state.fields.len().saturating_sub(1));
            state.fields.get_mut(index).map(|field| &mut field.input)
        }
        Some(
            Overlay::Help(_)
            | Overlay::Confirm(_)
            | Overlay::Context(_)
            | Overlay::Theme(_)
            | Overlay::Settings(_)
            | Overlay::Runtime(_),
        ) => None,
        None => None,
    }
}
