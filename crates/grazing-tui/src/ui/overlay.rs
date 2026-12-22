use crate::app::App;
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::overlay::Overlay;
use crate::theme::Theme;
use crate::ui::modal::{ButtonKind, Modal, Tone};
use crate::ui::{build, design, modal, widgets};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

mod agents;
pub(crate) mod confirm;
mod context;
mod dialog;
mod help;
mod palette;
mod settings;
mod theme;

pub fn render(app: &App, overlay: &Overlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    match overlay {
        Overlay::Help(help_overlay) => help::render(app, help_overlay.scroll, buf, hits),
        Overlay::Palette(palette_overlay) => palette::render(app, palette_overlay, buf, hits),
        Overlay::Context(context_overlay) => context::render(app, context_overlay, buf, hits),
        Overlay::Confirm(confirm) => confirm::render(app, confirm, buf, hits),
        Overlay::Input(input) => dialog::render_input(app, input, buf, hits, &theme),
        Overlay::Picker(picker) => dialog::render_picker(app, picker, buf, hits, &theme),
        Overlay::Build(state) => build::render(app, state, buf, hits),
        Overlay::AgentTools(state) => agents::render(app, state, buf, hits),
        Overlay::Theme(overlay) => theme::render(app, overlay, buf, hits),
        Overlay::Settings(overlay) => settings::render(app, overlay, buf, hits),
        Overlay::Runtime(overlay) => crate::ui::runtime::render_overlay(app, overlay, buf, hits),
        Overlay::RuntimeParams(state) => crate::ui::runtime::render_params(app, state, buf, hits),
    }
}
