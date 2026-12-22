use crate::app::Command;
use crate::build::BuildState;
use crate::input::TextInput;
use crate::theme::Theme;
use grazing_schema::{AgentPreview, AgentTool, RemovalPlan};

#[allow(clippy::large_enum_variant)]
pub enum Overlay {
    Help(HelpOverlay),
    Palette(PaletteOverlay),
    Confirm(ConfirmOverlay),
    Input(InputOverlay),
    Picker(PickerOverlay),
    Build(BuildState),
    AgentTools(AgentToolsOverlay),
    Context(ContextOverlay),
    Theme(ThemeOverlay),
    Settings(SettingsOverlay),
    Runtime(RuntimeOverlay),
    RuntimeParams(RuntimeParamsOverlay),
}

impl Overlay {
    pub fn dims_background(&self) -> bool {
        !matches!(self, Overlay::Context(_))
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
    RemoveWorkspace {
        reference: String,
        id: String,
    },
    RemoveProject {
        reference: String,
        id: String,
        project: String,
    },
    Upgrade {
        version: String,
    },
    CancelJob,
    StopRuntime {
        workspace_id: String,
    },
    Quit,
}

impl ConfirmAction {
    pub fn removal(&self) -> bool {
        matches!(
            self,
            ConfirmAction::RemoveWorkspace { .. } | ConfirmAction::RemoveProject { .. }
        )
    }
}

pub struct ConfirmOverlay {
    pub title: String,
    pub lines: Vec<ConfirmLine>,
    pub action: ConfirmAction,
    pub danger: bool,
    pub force: bool,
    pub force_branch: bool,
    pub keep_branches: bool,
    pub toggles: bool,
    pub scroll: usize,
    pub plan: Option<RemovalPlan>,
    pub plan_loading: bool,
    pub plan_error: Option<String>,
    pub plan_token: u64,
    pub confirm_pending: bool,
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
    Error,
}

pub struct InputOverlay {
    pub title: String,
    pub label: String,
    pub hint: String,
    pub detail: Vec<String>,
    pub input: TextInput,
    pub action: InputAction,
    pub error: Option<String>,
    pub history_index: Option<usize>,
}

pub enum InputAction {
    Run { project: Option<String> },
}

impl InputAction {
    pub fn primary(&self) -> &'static str {
        match self {
            InputAction::Run { .. } => "Run",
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentStep {
    Tools,
    Name,
}

pub struct AgentToolsOverlay {
    pub workspace: String,
    pub path: String,
    pub tools: Vec<AgentTool>,
    pub selected: usize,
    pub step: AgentStep,
    pub input: TextInput,
    pub loading: bool,
    pub attaching: bool,
    pub error: Option<String>,
    pub preview: Option<AgentPreview>,
    pub preview_loading: bool,
    pub preview_error: Option<String>,
    pub preview_token: u64,
}

impl AgentToolsOverlay {
    pub fn new(workspace: String, path: String, intent: Option<String>, branch: String) -> Self {
        let name = intent
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty())
            .unwrap_or(branch);
        AgentToolsOverlay {
            workspace,
            path,
            tools: Vec::new(),
            selected: 0,
            step: AgentStep::Tools,
            input: TextInput::new(name),
            loading: true,
            attaching: false,
            error: None,
            preview: None,
            preview_loading: false,
            preview_error: None,
            preview_token: 0,
        }
    }

    pub fn rows(&self) -> usize {
        self.tools.len() + 1
    }

    pub fn move_selection(&mut self, delta: isize) {
        let len = self.rows();
        if len == 0 {
            return;
        }
        let current = self.selected.min(len - 1) as isize;
        self.selected = (current + delta).clamp(0, len as isize - 1) as usize;
    }

    pub fn current_tool(&self) -> Option<&AgentTool> {
        self.selected
            .checked_sub(1)
            .and_then(|index| self.tools.get(index))
    }

    pub fn apply_tools(&mut self, tools: Vec<AgentTool>) {
        self.loading = false;
        self.tools = tools;
        if self.selected >= self.rows() {
            self.selected = 0;
        }
    }

    pub fn fail_tools(&mut self, error: String) {
        self.loading = false;
        self.error = Some(error);
    }
}

pub struct ThemeOverlay {
    pub selected: usize,
    pub original: Theme,
    pub original_name: String,
    pub error: Option<String>,
}

pub struct SettingsOverlay {
    pub selected: usize,
    pub error: Option<String>,
}

impl SettingsOverlay {
    pub fn rows() -> usize {
        1
    }

    pub fn move_selection(&mut self, delta: isize) {
        let len = Self::rows();
        if len == 0 {
            return;
        }
        self.selected = (self.selected as isize + delta).rem_euclid(len as isize) as usize;
    }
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

pub struct RuntimeOverlay {
    pub scroll_from_bottom: usize,
    pub follow: bool,
}

impl Default for RuntimeOverlay {
    fn default() -> Self {
        Self {
            scroll_from_bottom: 0,
            follow: true,
        }
    }
}

impl RuntimeOverlay {
    pub fn scroll(&mut self, delta: isize) {
        if delta > 0 {
            self.scroll_from_bottom = self.scroll_from_bottom.saturating_sub(delta as usize);
            self.follow = self.scroll_from_bottom == 0;
        } else {
            self.scroll_from_bottom = self.scroll_from_bottom.saturating_add((-delta) as usize);
            self.follow = false;
        }
    }
}

pub struct RuntimeParamField {
    pub name: String,
    pub label: String,
    pub input: TextInput,
}

pub struct RuntimeParamsOverlay {
    pub workspace_id: String,
    pub reference: String,
    pub fields: Vec<RuntimeParamField>,
    pub selected: usize,
    pub submitting: bool,
    pub error: Option<String>,
}

impl RuntimeParamsOverlay {
    pub fn move_field(&mut self, delta: isize) {
        if self.fields.is_empty() {
            return;
        }
        let len = self.fields.len() as isize;
        self.selected = (self.selected as isize + delta).rem_euclid(len) as usize;
    }

    pub fn values(&self) -> std::collections::BTreeMap<String, String> {
        self.fields
            .iter()
            .map(|field| (field.name.clone(), field.input.value.clone()))
            .collect()
    }
}
