use crate::app::Command;
use crate::build::BuildState;
use crate::input::TextInput;
use crate::theme::Theme;

#[allow(clippy::large_enum_variant)]
pub enum Overlay {
    Help(HelpOverlay),
    Palette(PaletteOverlay),
    Confirm(ConfirmOverlay),
    Input(InputOverlay),
    Picker(PickerOverlay),
    Build(BuildState),
    Context(ContextOverlay),
    Theme(ThemeOverlay),
}

impl Overlay {
    pub fn dims_background(&self) -> bool {
        !matches!(self, Overlay::Palette(_) | Overlay::Context(_))
    }
}

#[derive(Default)]
pub struct HelpOverlay {
    pub scroll: usize,
}

pub struct PaletteOverlay {
    pub input: TextInput,
    pub items: Vec<PaletteItem>,
    pub selected: usize,
    pub scroll: usize,
}

pub struct PaletteItem {
    pub label: String,
    pub hint: String,
    pub command: Command,
}

impl PaletteOverlay {
    pub fn visible(&self) -> Vec<usize> {
        let mut scored = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            if let Some(score) = crate::input::fuzzy(&self.input.value, &item.label) {
                scored.push((score, index));
            }
        }
        if self.input.value.trim().is_empty() {
            return (0..self.items.len()).collect();
        }
        scored.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1)));
        scored.into_iter().map(|(_, index)| index).collect()
    }

    pub fn current_command(&self) -> Option<Command> {
        let visible = self.visible();
        visible
            .get(self.selected)
            .and_then(|index| self.items.get(*index))
            .map(|item| item.command.clone())
    }

    pub fn move_selection(&mut self, delta: isize) {
        let len = self.visible().len();
        if len == 0 {
            self.selected = 0;
            return;
        }
        let current = self.selected.min(len - 1) as isize;
        self.selected = (current + delta).clamp(0, len as isize - 1) as usize;
    }
}

pub enum ConfirmAction {
    Sync {
        workspace: String,
        project: Option<String>,
    },
    RemoveWorkspace {
        reference: String,
    },
    RemoveProject {
        reference: String,
        project: String,
    },
    SyncAbort {
        workspace: String,
    },
    Land {
        workspace: String,
    },
    CancelJob,
    Quit,
}

pub struct ConfirmOverlay {
    pub title: String,
    pub lines: Vec<ConfirmLine>,
    pub action: ConfirmAction,
    pub danger: bool,
    pub force: bool,
    pub keep_branches: bool,
    pub autostash: bool,
    pub toggles: bool,
    pub sync_toggle: bool,
}

pub struct ConfirmLine {
    pub text: String,
    pub kind: ConfirmLineKind,
}

#[derive(Clone, Copy)]
pub enum ConfirmLineKind {
    Text,
    Muted,
    Warning,
}

pub struct InputOverlay {
    pub title: String,
    pub label: String,
    pub hint: String,
    pub input: TextInput,
    pub action: InputAction,
    pub error: Option<String>,
    pub history_index: Option<usize>,
}

pub enum InputAction {
    Run { project: Option<String> },
    Ship { workspace: String },
}

impl InputAction {
    pub fn primary(&self) -> &'static str {
        match self {
            InputAction::Run { .. } => "run",
            InputAction::Ship { .. } => "ship",
        }
    }
}

pub struct PickerOverlay {
    pub title: String,
    pub items: Vec<String>,
    pub input: TextInput,
    pub selected: usize,
    pub scroll: usize,
    pub kind: PickerKind,
    pub current: Option<String>,
    pub hint: String,
}

pub enum PickerKind {
    BaseBranch { project: String },
}

impl PickerOverlay {
    pub fn visible(&self) -> Vec<usize> {
        let mut scored = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            if let Some(score) = crate::input::fuzzy(&self.input.value, item) {
                scored.push((score, index));
            }
        }
        if self.input.value.trim().is_empty() {
            return (0..self.items.len()).collect();
        }
        scored.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1)));
        scored.into_iter().map(|(_, index)| index).collect()
    }

    pub fn current_item(&self) -> Option<String> {
        let visible = self.visible();
        visible
            .get(self.selected)
            .and_then(|index| self.items.get(*index))
            .cloned()
    }

    pub fn move_selection(&mut self, delta: isize) {
        let len = self.visible().len();
        if len == 0 {
            self.selected = 0;
            return;
        }
        let current = self.selected.min(len - 1) as isize;
        self.selected = (current + delta).clamp(0, len as isize - 1) as usize;
    }
}

pub struct ThemeOverlay {
    pub selected: usize,
    pub original: Theme,
    pub original_name: String,
    pub error: Option<String>,
}

pub struct ContextOverlay {
    pub title: String,
    pub items: Vec<ContextItem>,
    pub selected: usize,
    pub anchor: Option<(u16, u16)>,
}

pub struct ContextItem {
    pub label: String,
    pub hint: String,
    pub command: Command,
}

impl ContextOverlay {
    pub fn move_selection(&mut self, delta: isize) {
        let len = self.items.len();
        if len == 0 {
            return;
        }
        self.selected = (self.selected as isize + delta).clamp(0, len as isize - 1) as usize;
    }

    pub fn current_command(&self) -> Option<Command> {
        self.items
            .get(self.selected)
            .map(|item| item.command.clone())
    }
}
