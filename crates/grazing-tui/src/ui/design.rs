use ratatui::layout::Rect;

pub const MIN_TERMINAL_WIDTH: u16 = 40;
pub const MIN_TERMINAL_HEIGHT: u16 = 8;
pub const PAGE_PAD: u16 = 2;
pub const CHROME_GAP: u16 = 1;
pub const SECTION_GAP: u16 = 1;
pub const SIDEBAR_AUTO_WIDTH: u16 = 90;
pub const SIDEBAR_TOGGLE_WIDTH: u16 = 64;
pub const SIDEBAR_WIDTH_EXTRA: usize = 14;
pub const SIDEBAR_WIDTH_MIN: u16 = 22;
pub const SIDEBAR_WIDTH_MAX: u16 = 34;
pub const SIDEBAR_MAIN_MIN_WIDTH: u16 = 44;
pub const SIDEBAR_PAD: u16 = 1;
pub const SIDEBAR_SUBTITLE_MIN_WIDTH: u16 = 8;
pub const RUNTIME_CHROME_MIN_WIDTH: u16 = 18;
pub const MODAL_PAD_X: u16 = 2;
pub const MODAL_PAD_Y: u16 = 1;
pub const MODAL_FOOTER_GAP: u16 = 1;
pub const MODAL_CHROME_HEIGHT: u16 = 6;
pub const MODAL_NO_FOOTER_CHROME: u16 = 4;
pub const MODAL_MARGIN_X: u16 = 4;
pub const MODAL_MARGIN_Y: u16 = 2;
pub const INLINE_GAP: u16 = 2;
pub const BUTTON_PAD: u16 = 1;
pub const BUTTON_MIN_WIDTH: u16 = 10;
pub const BUTTON_GAP: u16 = 2;
pub const TAB_PAD: u16 = 1;
pub const TOAST_MIN_WIDTH: u16 = 18;
pub const TOAST_MAX_WIDTH: u16 = 56;
pub const TOAST_HEIGHT: u16 = 3;
pub const TOAST_TTL_MS: u64 = 3200;
pub const SPINNER_INTERVAL_MS: u64 = 75;
pub const CONFIRM_MIN_HEIGHT: u16 = 9;
pub const CONFIRM_MAX_HEIGHT: u16 = 28;
pub const LIST_HEADER_ROWS: u16 = 3;
pub const LIST_MIN_HEIGHT: u16 = 10;
pub const LIST_MAX_HEIGHT: u16 = 30;
pub const HELP_MAX_HEIGHT: u16 = 28;
pub const BUILD_MAX_HEIGHT: u16 = 30;
pub const BUILD_HEADER_ROWS: u16 = 3;
pub const INPUT_BASE_ROWS: u16 = 5;
pub const AGENT_NAME_ROWS: u16 = 10;
pub const HELP_KEY_COLUMN: u16 = 14;
pub const CONTEXT_MAX_WIDTH: u16 = 56;
pub const CONTEXT_MIN_WIDTH: u16 = 24;
pub const SETTINGS_ROWS: u16 = 5;
pub const SETTINGS_STATUS_ROWS: u16 = 2;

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

pub const fn modal_height(body_rows: u16) -> u16 {
    body_rows.saturating_add(MODAL_CHROME_HEIGHT)
}

pub const fn context_height(items: u16) -> u16 {
    items.saturating_add(MODAL_NO_FOOTER_CHROME)
}

pub fn modal_max_height(area: Rect) -> u16 {
    area.height.saturating_sub(MODAL_MARGIN_Y)
}

pub fn modal_body_rows(height: u16) -> u16 {
    height.saturating_sub(MODAL_CHROME_HEIGHT)
}

pub fn fit_modal_size(area: Rect, width: u16, height: u16) -> Option<(u16, u16)> {
    let width = width.min(ModalWidth::Full.width(area));
    let height = height.min(area.height.saturating_sub(MODAL_MARGIN_Y));
    if width < 4 || height < 3 {
        return None;
    }
    Some((width, height))
}

pub fn clamped_modal_height(area: Rect, requested: u16, cap: u16) -> u16 {
    requested.min(cap).min(modal_max_height(area)).max(3)
}

pub fn confirm_height(area: Rect, lines: usize, toggles: bool) -> u16 {
    let toggle_rows = if toggles { 1 + 3 } else { 0 };
    let requested = modal_height((lines.max(1) as u16).saturating_add(toggle_rows));
    clamped_modal_height(area, requested, CONFIRM_MAX_HEIGHT.max(CONFIRM_MIN_HEIGHT))
}

pub fn confirm_toggle_rows(toggles: bool) -> u16 {
    if toggles { 4 } else { 0 }
}

pub fn confirm_body_height(height: u16, toggles: bool) -> usize {
    modal_body_rows(height)
        .saturating_sub(confirm_toggle_rows(toggles))
        .max(1) as usize
}

pub fn list_modal_height(area: Rect, items: usize) -> u16 {
    let rows = (items.max(1) as u16).saturating_add(LIST_HEADER_ROWS);
    let requested = modal_height(rows);
    let cap = LIST_MAX_HEIGHT
        .min(modal_max_height(area))
        .max(LIST_MIN_HEIGHT.min(modal_max_height(area)));
    requested.min(cap).max(3)
}

pub fn help_height(area: Rect, lines: usize) -> u16 {
    let requested = modal_height(lines.max(1) as u16);
    clamped_modal_height(area, requested, HELP_MAX_HEIGHT)
}

pub fn theme_height(area: Rect, items: usize) -> u16 {
    let requested = modal_height(items.max(1) as u16);
    clamped_modal_height(area, requested, LIST_MAX_HEIGHT)
}

pub fn input_height(area: Rect, details: usize) -> u16 {
    let requested = modal_height(INPUT_BASE_ROWS.saturating_add(details as u16));
    clamped_modal_height(area, requested, modal_max_height(area).max(3))
}

pub fn settings_height(area: Rect, status: bool) -> u16 {
    let rows = SETTINGS_ROWS.saturating_add(if status { SETTINGS_STATUS_ROWS } else { 0 });
    let requested = modal_height(rows);
    clamped_modal_height(area, requested, modal_max_height(area).max(3))
}

pub fn agents_tools_height(area: Rect, rows: usize, message: bool) -> u16 {
    let body = 2u16
        .saturating_add(rows.max(1) as u16)
        .saturating_add(if message { 2 } else { 0 });
    let requested = modal_height(body);
    clamped_modal_height(area, requested, modal_max_height(area).max(3))
}

pub fn agents_name_height(area: Rect) -> u16 {
    let requested = modal_height(AGENT_NAME_ROWS);
    clamped_modal_height(area, requested, modal_max_height(area).max(3))
}

pub fn build_height(area_height: u16, content_rows: u16) -> u16 {
    let requested = modal_height(BUILD_HEADER_ROWS.saturating_add(content_rows));
    let max = area_height.saturating_sub(MODAL_MARGIN_Y);
    requested.min(BUILD_MAX_HEIGHT).min(max).max(3)
}

pub fn build_body_height(area_height: u16, content_rows: u16) -> usize {
    let height = build_height(area_height, content_rows);
    height
        .saturating_sub(MODAL_CHROME_HEIGHT)
        .saturating_sub(BUILD_HEADER_ROWS)
        .max(1) as usize
}

pub const RUNTIME_MAX_HEIGHT: u16 = 30;

pub fn runtime_overlay_height(area: Rect, lines: usize) -> u16 {
    let requested = modal_height(lines.max(1) as u16);
    clamped_modal_height(area, requested, RUNTIME_MAX_HEIGHT)
}

pub fn runtime_params_height(area: Rect, fields: usize) -> u16 {
    let body = (fields.max(1) as u16).saturating_mul(3).saturating_add(1);
    let requested = modal_height(body);
    clamped_modal_height(area, requested, modal_max_height(area).max(3))
}
