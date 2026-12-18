use crate::app::App;
use crate::build::BuildStep;
use crate::input;
use crate::overlay::Overlay;
use crossterm::event::{KeyCode, KeyEvent};

pub(super) fn build_key(app: &mut App, key: KeyEvent) {
    let Some(Overlay::Build(state)) = app.overlays.last() else {
        return;
    };
    let step = state.step;
    if step == BuildStep::Name
        && state.name.loading
        && !matches!(key.code, KeyCode::Esc | KeyCode::Tab)
    {
        return;
    }
    let text_focus = match step {
        BuildStep::Projects => state.dir_focus || state.filtering,
        BuildStep::Intent => true,
        BuildStep::Name => state.name.manual_mode,
        BuildStep::Bases | BuildStep::Preview => false,
    };
    if text_focus
        && !key.modifiers.contains(crossterm::event::KeyModifiers::ALT)
        && matches!(
            key.code,
            KeyCode::Char(_)
                | KeyCode::Backspace
                | KeyCode::Delete
                | KeyCode::Left
                | KeyCode::Right
                | KeyCode::Home
                | KeyCode::End
        )
    {
        build_text(app, key, step);
        return;
    }
    match key.code {
        KeyCode::Esc => {
            if step == BuildStep::Projects && state.filtering {
                if let Some(Overlay::Build(state)) = app.overlays.last_mut() {
                    state.filtering = false;
                    state.filter.clear();
                }
            } else {
                app.build_back();
            }
        }
        KeyCode::Tab => match step {
            BuildStep::Projects => {
                if let Some(Overlay::Build(state)) = app.overlays.last_mut() {
                    state.dir_focus = !state.dir_focus;
                    state.filtering = false;
                }
            }
            BuildStep::Intent => {
                if let Some(Overlay::Build(state)) = app.overlays.last_mut() {
                    state.skip_to_manual();
                }
            }
            BuildStep::Name => app.build_toggle_manual(),
            _ => {}
        },
        KeyCode::Enter => app.build_next(),
        KeyCode::Down => match step {
            BuildStep::Projects => move_build(app, 1),
            BuildStep::Name => choose_name(app, 1),
            BuildStep::Bases => {
                if let Some(Overlay::Build(state)) = app.overlays.last_mut() {
                    state.move_base(1);
                }
            }
            BuildStep::Preview => scroll_preview(app, 1),
            BuildStep::Intent => {}
        },
        KeyCode::Up => match step {
            BuildStep::Projects => move_build(app, -1),
            BuildStep::Name => choose_name(app, -1),
            BuildStep::Bases => {
                if let Some(Overlay::Build(state)) = app.overlays.last_mut() {
                    state.move_base(-1);
                }
            }
            BuildStep::Preview => scroll_preview(app, -1),
            BuildStep::Intent => {}
        },
        KeyCode::PageDown if step == BuildStep::Preview => scroll_preview(app, 10),
        KeyCode::PageUp if step == BuildStep::Preview => scroll_preview(app, -10),
        KeyCode::Char('j') if !matches!(step, BuildStep::Intent | BuildStep::Name) => {
            if let Some(Overlay::Build(state)) = app.overlays.last()
                && (state.dir_focus || state.filtering)
            {
                build_text(app, key, step);
                return;
            }
            if step == BuildStep::Projects {
                move_build(app, 1);
            } else if step == BuildStep::Bases
                && let Some(Overlay::Build(state)) = app.overlays.last_mut()
            {
                state.move_base(1);
            }
        }
        KeyCode::Char('k') if !matches!(step, BuildStep::Intent | BuildStep::Name) => {
            if let Some(Overlay::Build(state)) = app.overlays.last()
                && (state.dir_focus || state.filtering)
            {
                build_text(app, key, step);
                return;
            }
            if step == BuildStep::Projects {
                move_build(app, -1);
            } else if step == BuildStep::Bases
                && let Some(Overlay::Build(state)) = app.overlays.last_mut()
            {
                state.move_base(-1);
            }
        }
        KeyCode::Char(' ') if step == BuildStep::Projects => {
            if let Some(Overlay::Build(state)) = app.overlays.last_mut()
                && !state.dir_focus
                && !state.filtering
            {
                state.toggle_current();
            }
        }
        KeyCode::Char('a') if step == BuildStep::Projects => {
            if let Some(Overlay::Build(state)) = app.overlays.last()
                && (state.dir_focus || state.filtering)
            {
                build_text(app, key, step);
            } else {
                app.build_toggle_all();
            }
        }
        KeyCode::Char('/') if step == BuildStep::Projects => {
            if let Some(Overlay::Build(state)) = app.overlays.last_mut()
                && !state.dir_focus
            {
                state.filtering = true;
                state.dir_focus = false;
            } else {
                build_text(app, key, step);
            }
        }
        KeyCode::Char('r') => match step {
            BuildStep::Name => app.build_regenerate(),
            BuildStep::Projects => {
                if let Some(Overlay::Build(state)) = app.overlays.last()
                    && (state.dir_focus || state.filtering)
                {
                    build_text(app, key, step);
                } else {
                    app.build_rescan();
                }
            }
            _ => {}
        },
        KeyCode::Char('c') if step == BuildStep::Bases => app.build_open_preview(),
        KeyCode::Char('c') if step == BuildStep::Preview => app.build_create(),
        KeyCode::Char('1' | '2' | '3') if step == BuildStep::Name => {
            let index = match key.code {
                KeyCode::Char('1') => 0,
                KeyCode::Char('2') => 1,
                _ => 2,
            };
            if let Some(Overlay::Build(state)) = app.overlays.last_mut()
                && !state.name.manual_mode
            {
                state.name.selected = index;
                app.build_next();
            }
        }
        _ => build_text(app, key, step),
    }
    app.dirty = true;
}

pub(super) fn build_text(app: &mut App, key: KeyEvent, step: BuildStep) {
    let Some(Overlay::Build(state)) = app.overlays.last_mut() else {
        return;
    };
    match step {
        BuildStep::Projects => {
            if state.dir_focus {
                input::edit(&mut state.dir, key.code, key.modifiers);
            } else if state.filtering {
                let before = state.filter.value.clone();
                input::edit(&mut state.filter, key.code, key.modifiers);
                if state.filter.value != before {
                    state.cursor = 0;
                    state.scroll = 0;
                }
            }
        }
        BuildStep::Intent => {
            input::edit(&mut state.intent, key.code, key.modifiers);
        }
        BuildStep::Name => {
            if state.name.manual_mode {
                input::edit(&mut state.name.manual, key.code, key.modifiers);
            }
        }
        BuildStep::Bases | BuildStep::Preview => {}
    }
}

pub(super) fn scroll_preview(app: &mut App, delta: isize) {
    app.scroll_build_preview(delta);
}

pub(super) fn move_build(app: &mut App, delta: isize) {
    if let Some(Overlay::Build(state)) = app.overlays.last_mut() {
        state.move_cursor(delta);
    }
}

pub(super) fn choose_name(app: &mut App, delta: isize) {
    if let Some(Overlay::Build(state)) = app.overlays.last_mut()
        && !state.name.manual_mode
        && !state.name.suggestions.is_empty()
    {
        let len = state.name.suggestions.len() as isize;
        state.name.selected = (state.name.selected as isize + delta).rem_euclid(len) as usize;
    }
    app.dirty = true;
}
