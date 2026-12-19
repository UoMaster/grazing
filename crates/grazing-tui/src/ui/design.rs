use ratatui::layout::Rect;

pub const MIN_TERMINAL_WIDTH: u16 = 40;
pub const MIN_TERMINAL_HEIGHT: u16 = 8;
pub const PAGE_PAD: u16 = 2;
pub const SIDEBAR_AUTO_WIDTH: u16 = 90;
pub const SIDEBAR_TOGGLE_WIDTH: u16 = 64;
pub const SIDEBAR_WIDTH_EXTRA: usize = 14;
pub const SIDEBAR_WIDTH_MIN: u16 = 22;
pub const SIDEBAR_WIDTH_MAX: u16 = 34;
pub const SIDEBAR_MAIN_MIN_WIDTH: u16 = 44;
pub const SIDEBAR_NAME_MIN_WIDTH: u16 = 6;
pub const SIDEBAR_PAD: u16 = 1;
pub const MODAL_PAD_X: u16 = 1;
pub const MODAL_MARGIN_X: u16 = 4;
pub const MODAL_MARGIN_Y: u16 = 2;
pub const COLUMN_GAP: u16 = 1;
pub const INLINE_GAP: u16 = 2;
pub const BUTTON_PAD: u16 = 1;
pub const BUTTON_MIN_WIDTH: u16 = 10;
pub const BUTTON_GAP: u16 = 2;
pub const TOAST_MIN_WIDTH: u16 = 18;
pub const TOAST_MAX_WIDTH: u16 = 56;
pub const TOAST_HEIGHT: u16 = 3;
pub const TOAST_TTL_MS: u64 = 3200;
pub const SPINNER_INTERVAL_MS: u64 = 75;
pub const CONFIRM_MIN_HEIGHT: u16 = 9;
pub const CONFIRM_MAX_HEIGHT: u16 = 24;
pub const LIST_MIN_HEIGHT: u16 = 14;
pub const LIST_MAX_HEIGHT: u16 = 26;
pub const HELP_HEIGHT: u16 = 24;
pub const BUILD_MIN_HEIGHT: u16 = 14;
pub const BUILD_MAX_HEIGHT: u16 = 30;
pub const INPUT_BASE_HEIGHT: u16 = 7;
pub const AGENT_NAME_HEIGHT: u16 = 14;
pub const HELP_KEY_COLUMN: u16 = 14;
pub const CONTEXT_MAX_WIDTH: u16 = 56;
pub const SETTINGS_HEIGHT: u16 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalWidth {
    Narrow,
    Regular,
    Wide,
    Full,
}

impl ModalWidth {
    pub const fn base(self) -> u16 {
        match self {
            ModalWidth::Narrow => 60,
            ModalWidth::Regular => 72,
            ModalWidth::Wide => 88,
            ModalWidth::Full => u16::MAX,
        }
    }

    pub fn width(self, area: Rect) -> u16 {
        let full = area.width.saturating_sub(MODAL_MARGIN_X);
        match self {
            ModalWidth::Full => full,
            tier => tier.base().min(full),
        }
    }
}

pub fn fit_modal_size(area: Rect, width: u16, height: u16) -> Option<(u16, u16)> {
    let width = width.min(ModalWidth::Full.width(area));
    let height = height.min(area.height.saturating_sub(MODAL_MARGIN_Y));
    if width < 4 || height < 3 {
        return None;
    }
    Some((width, height))
}

pub fn modal_size_for(area: Rect, tier: ModalWidth, height: u16) -> (u16, u16) {
    fit_modal_size(area, tier.width(area), height).unwrap_or((0, 0))
}

pub fn confirm_height(area: Rect, lines: usize, toggles: bool) -> u16 {
    let toggle_rows = if toggles { 3 } else { 0 };
    let requested = (lines as u16 + toggle_rows + 6)
        .clamp(CONFIRM_MIN_HEIGHT, CONFIRM_MAX_HEIGHT)
        .max(CONFIRM_MIN_HEIGHT);
    modal_size_for(area, ModalWidth::Regular, requested).1
}

pub fn confirm_body_height(height: u16, toggles: bool) -> usize {
    let inner = height.saturating_sub(2);
    let reserved = if toggles { 5 } else { 1 };
    inner.saturating_sub(reserved).max(1) as usize
}

pub fn list_modal_height(area: Rect, items: usize, min: u16) -> u16 {
    let requested = (items as u16 + 6)
        .clamp(min.max(LIST_MIN_HEIGHT), LIST_MAX_HEIGHT)
        .max(min);
    modal_size_for(area, ModalWidth::Regular, requested).1
}

pub fn build_height(height: u16) -> u16 {
    let requested = height
        .saturating_sub(MODAL_MARGIN_Y * 2)
        .clamp(BUILD_MIN_HEIGHT, BUILD_MAX_HEIGHT);
    let max = height.saturating_sub(MODAL_MARGIN_Y);
    requested.min(max)
}

pub fn build_body_height(height: u16) -> usize {
    let dialog = build_height(height);
    let body = dialog.saturating_sub(3);
    body.saturating_sub(3).max(1) as usize
}
