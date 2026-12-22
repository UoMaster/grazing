use crate::app::{Command, View};
use ratatui::layout::Rect;

#[derive(Clone)]
pub struct Hit {
    pub rect: Rect,
    pub action: HitAction,
}

#[derive(Clone, PartialEq, Eq)]
pub enum HitAction {
    Workspace(String),
    Group(String),
    Project(String),
    Tab(View),
    Footer(Command),
    WorkspaceSwitcher,
    SidebarFilter,
    Scroll(ScrollArea),
    PaletteItem(usize),
    PickerItem(usize),
    BuildProject(usize),
    BuildBase(usize),
    BuildDirFocus,
    BuildFilterFocus,
    BuildToggleAll,
    BuildNext,
    BuildBack,
    BuildPreview,
    AgentTool(usize),
    AgentPrimary,
    AgentCancel,
    ConfirmPrimary,
    ConfirmCancel,
    ConfirmToggleForce,
    ConfirmToggleForceBranch,
    ConfirmToggleKeep,
    ContextItem(usize),
    ThemeSelect(usize),
    ThemeApply,
    ThemeCancel,
    SettingsRow(usize),
    HelpClose,
    PatchFocus,
    SelectRow(usize),
    ToggleFullscreen,
    ResizeList,
    InputSubmit,
    RuntimeField(usize),
    RuntimeSubmit,
    OverlayClose,
    ActivityArea,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScrollArea {
    Sidebar,
    Overview,
    Files,
    Patch,
    Activity,
    Palette,
    Picker,
    Help,
    Build,
    Context,
    Confirm,
    Settings,
    Runtime,
}

impl Hit {
    pub fn new(rect: Rect, action: HitAction) -> Self {
        Hit { rect, action }
    }
}

pub fn at(hits: &[Hit], x: u16, y: u16) -> Option<HitAction> {
    hits.iter()
        .rev()
        .find(|hit| contains(hit, x, y))
        .map(|hit| hit.action.clone())
}

pub fn hover(hits: &[Hit], x: u16, y: u16) -> Option<&Hit> {
    hits.iter()
        .rev()
        .find(|hit| contains(hit, x, y) && hoverable(&hit.action))
}

pub fn scroll_area(hits: &[Hit], x: u16, y: u16) -> Option<ScrollArea> {
    hits.iter().rev().find_map(|hit| {
        if contains(hit, x, y)
            && let HitAction::Scroll(area) = hit.action
        {
            Some(area)
        } else {
            None
        }
    })
}

fn contains(hit: &Hit, x: u16, y: u16) -> bool {
    x >= hit.rect.x && x < hit.rect.right() && y >= hit.rect.y && y < hit.rect.bottom()
}

fn hoverable(action: &HitAction) -> bool {
    !matches!(
        action,
        HitAction::Scroll(_) | HitAction::PatchFocus | HitAction::ActivityArea
    )
}
