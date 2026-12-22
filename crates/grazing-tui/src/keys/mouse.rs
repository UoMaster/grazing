use super::*;
use crate::app::Focus;
use crate::app::View;
use crate::build::BuildStep;
use crate::hit::{self, HitAction, ScrollArea};
use crate::overlay::Overlay;
use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

pub fn mouse(app: &mut App, event: MouseEvent) {
    app.mouse = (event.column, event.row);
    match event.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            let action = hit::at(&app.hits, event.column, event.row);
            let resize = matches!(action, Some(HitAction::ResizeList));
            app.mouse_state.press(event.column, event.row, action);
            if resize {
                app.mouse_state.selection = None;
            }
            app.update_hover();
        }
        MouseEventKind::Drag(MouseButton::Left) => {
            let resize = matches!(
                app.mouse_state
                    .press
                    .as_ref()
                    .and_then(|press| press.action.as_ref()),
                Some(HitAction::ResizeList)
            );
            if resize {
                app.changes.resize_list(event.column);
                app.dirty = true;
                app.update_hover();
                return;
            }
            let dragged = app.mouse_state.drag(event.column, event.row);
            app.update_hover();
            app.dirty |= dragged;
        }
        MouseEventKind::Up(MouseButton::Left) => {
            let (press, selection, screen) = app.mouse_state.finish();
            if let Some(selection) = selection.filter(|selection| selection.dragged()) {
                let text = selection.text(&screen);
                if !text.is_empty() {
                    let chars = text.chars().count().to_string();
                    let label = app.tr("{count} chars", &[("count", &chars)]);
                    app.copy_text(text, &label);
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
        HitAction::BuildPreview => app.build_open_preview(),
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
        HitAction::ConfirmToggleForceBranch => {
            if let Some(Overlay::Confirm(confirm)) = app.overlays.last_mut() {
                confirm.force_branch = !confirm.force_branch;
            }
        }
        HitAction::SettingsRow(index) => {
            if let Some(Overlay::Settings(overlay)) = app.overlays.last_mut() {
                overlay.selected = index;
            }
            app.settings_change();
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
        HitAction::RuntimeField(index) => {
            if let Some(Overlay::RuntimeParams(state)) = app.overlays.last_mut() {
                state.selected = index.min(state.fields.len().saturating_sub(1));
            }
        }
        HitAction::RuntimeSubmit => app.submit_runtime_params(),
        HitAction::OverlayClose => {
            app.overlays.pop();
        }
        HitAction::PatchFocus => {
            app.changes.patch_focus = true;
            app.focus = Focus::Main;
        }
        HitAction::SelectRow(index) => {
            app.changes.click_row(index);
            app.changes.patch_focus = false;
            app.focus = Focus::Main;
        }
        HitAction::ToggleFullscreen => app.toggle_fullscreen(),
        HitAction::ResizeList => {}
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
        ScrollArea::Files => app.changes.scroll_rows(delta),
        ScrollArea::Patch => app.scroll_patch(delta),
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
                } else if state.step == BuildStep::Preview {
                    app.scroll_build_preview(delta.signum());
                }
            }
        }
        ScrollArea::Context => {
            if let Some(Overlay::Context(context)) = app.overlays.last_mut() {
                context.move_selection(delta.signum());
            }
        }
        ScrollArea::Confirm => app.scroll_confirm(delta),
        ScrollArea::Settings => {}
        ScrollArea::Runtime => app.runtime_overlay_scroll(delta),
    }
    app.dirty = true;
}
