use crate::app::{App, ToastKind};
use crate::overlay::{Overlay, ThemeOverlay};
use crate::theme::{
    THEME_NAMES, ThemeConfig, canonical_theme_name, detect_appearance, resolve, resolve_manual,
    save,
};

impl App {
    pub fn apply_theme_config(&mut self, config: ThemeConfig, diagnostics: Vec<String>) {
        self.appearance = detect_appearance();
        self.theme_config = config;
        self.refresh_theme();
        if let Some(first) = diagnostics.first() {
            self.toast(ToastKind::Error, first.clone());
        }
        for diagnostic in diagnostics {
            self.activity.push(crate::app::LogKind::Error, &diagnostic);
        }
    }

    pub fn refresh_theme(&mut self) {
        let (theme, name) = resolve(&self.theme_config, self.appearance);
        self.theme = theme;
        self.theme_name = name;
        self.dirty = true;
    }

    pub fn open_theme(&mut self) {
        let selected = THEME_NAMES
            .iter()
            .position(|name| Some(*name) == canonical_theme_name(&self.theme_name))
            .unwrap_or(0);
        self.overlays.push(Overlay::Theme(ThemeOverlay {
            selected,
            original: self.theme,
            original_name: self.theme_name.clone(),
            error: None,
        }));
        self.dirty = true;
    }

    pub fn theme_move(&mut self, delta: isize) {
        let Some(Overlay::Theme(overlay)) = self.overlays.last() else {
            return;
        };
        let current = overlay.selected.min(THEME_NAMES.len().saturating_sub(1)) as isize;
        let selected = (current + delta).clamp(0, THEME_NAMES.len().saturating_sub(1) as isize);
        self.theme_select(selected as usize);
    }

    pub fn theme_select(&mut self, index: usize) {
        let Some(name) = THEME_NAMES.get(index) else {
            return;
        };
        let (theme, canonical) = resolve_manual(&self.theme_config, name);
        self.theme = theme;
        self.theme_name = canonical;
        if let Some(Overlay::Theme(overlay)) = self.overlays.last_mut() {
            overlay.selected = index;
            overlay.error = None;
        }
        self.dirty = true;
    }

    pub fn theme_apply(&mut self) {
        let Some(Overlay::Theme(overlay)) = self.overlays.last() else {
            return;
        };
        let Some(name) = THEME_NAMES.get(overlay.selected) else {
            return;
        };
        let name = name.to_string();
        if let Err(error) = save(&name) {
            if let Some(Overlay::Theme(overlay)) = self.overlays.last_mut() {
                overlay.error = Some(error);
            }
            self.dirty = true;
            return;
        }
        self.theme_config.name = Some(name.clone());
        self.theme_config.auto_switch = false;
        self.refresh_theme();
        self.overlays.pop();
        let text = self.tr("theme · {name}", &[("name", &name)]);
        self.toast(ToastKind::Success, text);
    }

    pub fn theme_cancel(&mut self) {
        let Some(Overlay::Theme(overlay)) = self.overlays.pop() else {
            return;
        };
        self.theme = overlay.original;
        self.theme_name = overlay.original_name;
        self.dirty = true;
    }
}
