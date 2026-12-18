use super::*;
use crate::overlay::{Overlay, SettingsOverlay};

impl App {
    pub fn open_settings(&mut self) {
        self.overlays.push(Overlay::Settings(SettingsOverlay {
            selected: 0,
            error: None,
        }));
        self.dirty = true;
    }

    pub fn settings_change(&mut self) {
        let next = self.lang.next();
        self.lang = next;
        self.toast = None;
        self.relocalize_overlays();
        self.settings_request += 1;
        let request = self.settings_request;
        self.settings_saving = true;
        if let Some(Overlay::Settings(overlay)) = self.overlays.last_mut() {
            overlay.error = None;
        }
        self.dirty = true;
        task::save_settings(self.tx.clone(), self.client.clone(), request, next);
    }

    pub fn settings_move(&mut self, delta: isize) {
        if let Some(Overlay::Settings(overlay)) = self.overlays.last_mut() {
            overlay.move_selection(delta);
        }
        self.dirty = true;
    }

    pub fn settings_close(&mut self) {
        if matches!(self.overlays.last(), Some(Overlay::Settings(_))) {
            self.overlays.pop();
        }
        self.dirty = true;
    }

    pub fn relocalize_overlays(&mut self) {
        if self
            .overlays
            .iter()
            .any(|overlay| matches!(overlay, Overlay::Palette(_)))
        {
            let items = self.palette_items();
            if let Some(Overlay::Palette(palette)) = self
                .overlays
                .iter_mut()
                .find(|overlay| matches!(overlay, Overlay::Palette(_)))
            {
                palette.items = items;
                if palette.items.is_empty() {
                    palette.selected = 0;
                } else {
                    palette.selected = palette.selected.min(palette.items.len() - 1);
                }
            }
        }
        let lang = self.lang;
        for overlay in &mut self.overlays {
            if let Overlay::Context(context) = overlay {
                for item in &mut context.items {
                    if let Some((label, hint)) = context_label(lang, &item.command) {
                        item.label = label.to_string();
                        item.hint = hint.to_string();
                    }
                }
            }
        }
    }
}

fn context_label(
    lang: crate::i18n::Language,
    command: &Command,
) -> Option<(&'static str, &'static str)> {
    use crate::i18n::t;
    let pair = match command {
        Command::OpenOverview => (t(lang, "overview"), "1"),
        Command::OpenChanges(None) => (t(lang, "changes"), "d"),
        Command::OpenChanges(Some(_)) => (t(lang, "diff this project"), "d"),
        Command::OpenActivity => (t(lang, "activity"), "3"),
        Command::Run => (t(lang, "run command"), "x"),
        Command::RunInProject(_) => (t(lang, "run in this project"), "x"),
        Command::AddProject => (t(lang, "add project"), "a"),
        Command::AgentTools => (t(lang, "attach to agent tool"), ""),
        Command::CopyWorkspacePath => (t(lang, "copy path"), "y"),
        Command::CopyProjectPath(_) => (t(lang, "copy project path"), "y"),
        Command::OpenWorkspacePath => (t(lang, "open path"), "o"),
        Command::OpenProjectPath(_) => (t(lang, "open project path"), "o"),
        Command::RemoveWorkspace => (t(lang, "remove workspace"), "X"),
        Command::RemoveProject(_) => (t(lang, "remove project"), "X"),
        Command::Refresh => (t(lang, "refresh"), "r"),
        Command::Fetch => (t(lang, "fetch remotes"), "F"),
        Command::SelectProject { .. } => (t(lang, "open overview"), "↵"),
        _ => return None,
    };
    Some(pair)
}
