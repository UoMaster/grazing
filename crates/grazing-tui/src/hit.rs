use crate::app::{Command, View};
use ratatui::layout::Rect;

#[derive(Clone)]
pub struct Hit {
    pub rect: Rect,
    pub action: HitAction,
}

#[derive(Clone)]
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
    BuildCreate,
    ConfirmPrimary,
    ConfirmCancel,
    ConfirmToggleForce,
    ConfirmToggleKeep,
    ConfirmToggleAutostash,
    ContextItem(usize),
    ThemeSelect(usize),
    ThemeApply,
    ThemeCancel,
    HelpClose,
    PatchFocus,
    SelectFile(usize),
    InputSubmit,
    OverlayClose,
    ActivityArea,
}

#[derive(Clone, Copy)]
pub enum ScrollArea {
    Sidebar,
    Overview,
    Ship,
    Files,
    Patch,
    Activity,
    Palette,
    Picker,
    Help,
    Build,
    Context,
}

impl Hit {
    pub fn new(rect: Rect, action: HitAction) -> Self {
        Hit { rect, action }
    }
}

pub fn at(hits: &[Hit], x: u16, y: u16) -> Option<HitAction> {
    hits.iter()
        .rev()
        .find(|hit| {
            x >= hit.rect.x && x < hit.rect.right() && y >= hit.rect.y && y < hit.rect.bottom()
        })
        .map(|hit| hit.action.clone())
}

pub fn scroll_area(hits: &[Hit], x: u16, y: u16) -> Option<ScrollArea> {
    hits.iter().rev().find_map(|hit| {
        if x >= hit.rect.x
            && x < hit.rect.right()
            && y >= hit.rect.y
            && y < hit.rect.bottom()
            && let HitAction::Scroll(area) = hit.action
        {
            Some(area)
        } else {
            None
        }
    })
}
