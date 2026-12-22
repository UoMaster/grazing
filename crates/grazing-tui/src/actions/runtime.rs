use super::*;
use crate::overlay::{ContextItem, PaletteItem};
use grazing_schema::RuntimePhase;

impl App {
    pub(crate) fn runtime_palette_items(&self) -> Vec<PaletteItem> {
        let Some(runtime) = self.selected_runtime() else {
            return Vec::new();
        };
        let busy = matches!(
            runtime.phase,
            RuntimePhase::Switching | RuntimePhase::Stopping
        );
        let mut items = Vec::new();
        if runtime.configured && !busy {
            items.push(PaletteItem {
                label: self.t("Switch runtime here").to_string(),
                hint: "R".to_string(),
                command: Command::RuntimeRun,
            });
            if runtime.active.is_some() {
                items.push(PaletteItem {
                    label: self.t("Stop runtime").to_string(),
                    hint: "".to_string(),
                    command: Command::RuntimeStop,
                });
            }
        }
        items.push(PaletteItem {
            label: self.t("Runtime status").to_string(),
            hint: "v".to_string(),
            command: Command::RuntimeLog,
        });
        items
    }

    pub(crate) fn runtime_context_items(&self) -> Vec<ContextItem> {
        let Some(runtime) = self.selected_runtime() else {
            return Vec::new();
        };
        let busy = matches!(
            runtime.phase,
            RuntimePhase::Switching | RuntimePhase::Stopping
        );
        let mut items = Vec::new();
        if runtime.configured && !busy {
            items.push(ContextItem {
                label: self.t("Switch runtime here").to_string(),
                hint: "R".to_string(),
                command: Command::RuntimeRun,
            });
            if runtime.active.is_some() {
                items.push(ContextItem {
                    label: self.t("Stop runtime").to_string(),
                    hint: "".to_string(),
                    command: Command::RuntimeStop,
                });
            }
        }
        items.push(ContextItem {
            label: self.t("Runtime status").to_string(),
            hint: "v".to_string(),
            command: Command::RuntimeLog,
        });
        items
    }
}
