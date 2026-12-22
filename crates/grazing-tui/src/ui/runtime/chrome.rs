use crate::app::App;
use crate::theme::Theme;
use crate::ui::design;
use crate::ui::widgets;
use grazing_schema::RuntimePhase;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RuntimeTone {
    Success,
    Warning,
    Danger,
    Accent,
    Muted,
}

pub(crate) struct RuntimeBadge {
    pub(crate) text: String,
    pub(crate) tone: RuntimeTone,
}

struct ChromeEntry {
    prefix: String,
    reference: String,
    tone: RuntimeTone,
}

pub(crate) fn sidebar_badge(app: &App, workspace_id: &str) -> Option<RuntimeBadge> {
    let runtime = app.runtime_for_workspace(workspace_id)?;
    let active = runtime
        .active
        .as_ref()
        .is_some_and(|active| active.workspace_id == workspace_id);
    let pending = runtime
        .pending
        .as_ref()
        .is_some_and(|pending| pending.workspace_id == workspace_id);
    let (symbol, key, tone) = match runtime.phase {
        RuntimePhase::Running if active => ("●", "Running", RuntimeTone::Success),
        RuntimePhase::Degraded if active => ("!", "Degraded", RuntimeTone::Warning),
        RuntimePhase::Switching if pending || (active && runtime.pending.is_none()) => {
            ("●", "Switching", RuntimeTone::Accent)
        }
        RuntimePhase::Stopping if active => ("●", "Stopping", RuntimeTone::Accent),
        RuntimePhase::Failed if active => ("✕", "Failed", RuntimeTone::Danger),
        _ => return None,
    };
    Some(RuntimeBadge {
        text: format!("{symbol} {}", app.t(key)),
        tone,
    })
}

fn tone_color(tone: RuntimeTone, theme: &Theme) -> Color {
    match tone {
        RuntimeTone::Success => theme.success(),
        RuntimeTone::Warning => theme.warning(),
        RuntimeTone::Danger => theme.danger(),
        RuntimeTone::Accent => theme.accent_color(),
        RuntimeTone::Muted => theme.text_muted(),
    }
}

pub(crate) fn badge_style(tone: RuntimeTone, theme: &Theme) -> Style {
    let color = tone_color(tone, theme);
    if tone == RuntimeTone::Muted {
        return Style::new().fg(color).bg(theme.sidebar());
    }
    Style::new()
        .fg(theme.on_color(color))
        .bg(color)
        .add_modifier(Modifier::BOLD)
}

fn chrome_style(tone: RuntimeTone, theme: &Theme) -> Style {
    let style = Style::new().fg(tone_color(tone, theme)).bg(theme.panel());
    if tone == RuntimeTone::Muted {
        style
    } else {
        style.add_modifier(Modifier::BOLD)
    }
}

fn chrome_entries(app: &App) -> Vec<ChromeEntry> {
    let mut entries = Vec::new();
    for runtime in &app.runtime {
        match runtime.phase {
            RuntimePhase::Running => {
                if let Some(active) = &runtime.active {
                    entries.push(ChromeEntry {
                        prefix: format!("● {}", app.t("Running")),
                        reference: active.reference.clone(),
                        tone: RuntimeTone::Success,
                    });
                }
            }
            RuntimePhase::Degraded => entries.push(ChromeEntry {
                prefix: format!("! {}", app.t("Degraded")),
                reference: runtime
                    .active
                    .as_ref()
                    .map(|active| active.reference.clone())
                    .unwrap_or_default(),
                tone: RuntimeTone::Warning,
            }),
            RuntimePhase::Switching => entries.push(ChromeEntry {
                prefix: format!("● {}", app.t("Switching to")),
                reference: runtime
                    .pending
                    .as_ref()
                    .map(|pending| pending.reference.clone())
                    .or_else(|| {
                        runtime
                            .active
                            .as_ref()
                            .map(|active| active.reference.clone())
                    })
                    .unwrap_or_default(),
                tone: RuntimeTone::Accent,
            }),
            RuntimePhase::Stopping => entries.push(ChromeEntry {
                prefix: format!("● {}", app.t("Stopping")),
                reference: runtime
                    .active
                    .as_ref()
                    .map(|active| active.reference.clone())
                    .unwrap_or_default(),
                tone: RuntimeTone::Accent,
            }),
            RuntimePhase::Failed => entries.push(ChromeEntry {
                prefix: format!("✕ {}", app.t("Failed")),
                reference: runtime
                    .active
                    .as_ref()
                    .map(|active| active.reference.clone())
                    .unwrap_or_default(),
                tone: RuntimeTone::Danger,
            }),
            RuntimePhase::Stopped | RuntimePhase::Unconfigured => {}
        }
    }
    if entries.is_empty()
        && app.runtime_loaded
        && let Some(runtime) = app.selected_runtime()
    {
        if !runtime.configured {
            if runtime.config_error.is_some() {
                entries.push(ChromeEntry {
                    prefix: format!("! {}", app.t("Invalid runtime config")),
                    reference: String::new(),
                    tone: RuntimeTone::Danger,
                });
            } else {
                entries.push(ChromeEntry {
                    prefix: format!("○ {}", app.t("Not configured")),
                    reference: String::new(),
                    tone: RuntimeTone::Muted,
                });
            }
        } else if runtime.phase == RuntimePhase::Stopped {
            entries.push(ChromeEntry {
                prefix: format!("○ {}", app.t("Stopped")),
                reference: String::new(),
                tone: RuntimeTone::Muted,
            });
        }
    }
    entries.sort_by_key(|entry| match entry.tone {
        RuntimeTone::Success => 0,
        RuntimeTone::Warning => 1,
        RuntimeTone::Accent => 2,
        RuntimeTone::Danger => 3,
        RuntimeTone::Muted => 4,
    });
    entries
}

fn entry_width(entry: &ChromeEntry) -> usize {
    let prefix = console::measure_text_width(&entry.prefix);
    if entry.reference.is_empty() {
        prefix
    } else {
        prefix + 1 + console::measure_text_width(&entry.reference)
    }
}

fn put_space(buf: &mut Buffer, x: u16, y: u16, theme: &Theme) {
    widgets::put(buf, x, y, 1, " ", Style::new().bg(theme.panel()));
}

fn put_reference(buf: &mut Buffer, x: u16, y: u16, text: &str, theme: &Theme) {
    let width = console::measure_text_width(text) as u16;
    widgets::put(
        buf,
        x,
        y,
        width,
        text,
        Style::new().fg(theme.text_secondary()).bg(theme.panel()),
    );
}

pub(crate) fn render_chrome(app: &App, row: Rect, end_limit: u16, buf: &mut Buffer) -> u16 {
    let entries = chrome_entries(app);
    if entries.is_empty() || row.height == 0 {
        return 0;
    }
    let theme = app.theme;
    let inset = if app.sidebar_visible {
        design::SIDEBAR_PAD
    } else {
        design::PAGE_PAD
    };
    let brand_width = console::measure_text_width("grazing") as u16;
    let start = row.x + inset + brand_width + design::INLINE_GAP;
    let available = end_limit.saturating_sub(start) as usize;
    if available == 0 {
        return 0;
    }
    let mut total = 0usize;
    for (index, entry) in entries.iter().enumerate() {
        if index > 0 {
            total += 3;
        }
        total += entry_width(entry);
    }
    if total <= available {
        let mut x = start;
        for (index, entry) in entries.iter().enumerate() {
            if index > 0 {
                widgets::put(
                    buf,
                    x,
                    row.y,
                    3,
                    " · ",
                    Style::new().fg(theme.text_muted()).bg(theme.panel()),
                );
                x += 3;
            }
            let prefix_width = console::measure_text_width(&entry.prefix) as u16;
            widgets::put(
                buf,
                x,
                row.y,
                prefix_width,
                &entry.prefix,
                chrome_style(entry.tone, &theme),
            );
            x += prefix_width;
            if !entry.reference.is_empty() {
                put_space(buf, x, row.y, &theme);
                x += 1;
                put_reference(buf, x, row.y, &entry.reference, &theme);
                x += console::measure_text_width(&entry.reference) as u16;
            }
        }
        return x;
    }
    let first = &entries[0];
    let suffix = if entries.len() > 1 {
        format!(" +{}", entries.len() - 1)
    } else {
        String::new()
    };
    let suffix_width = console::measure_text_width(&suffix);
    let prefix_width = console::measure_text_width(&first.prefix);
    if available <= prefix_width {
        let text = crate::input::fit(&first.prefix, available);
        let width = console::measure_text_width(&text) as u16;
        widgets::put(
            buf,
            start,
            row.y,
            width,
            &text,
            chrome_style(first.tone, &theme),
        );
        return start + width;
    }
    widgets::put(
        buf,
        start,
        row.y,
        prefix_width as u16,
        &first.prefix,
        chrome_style(first.tone, &theme),
    );
    let mut x = start + prefix_width as u16;
    let reserve = if suffix_width > 0 && available > prefix_width + suffix_width + 2 {
        suffix_width
    } else {
        0
    };
    if !first.reference.is_empty() {
        let room = available.saturating_sub(prefix_width + 1 + reserve);
        if room >= 2 {
            let text = widgets::elide_start(&first.reference, room);
            let reference_width = console::measure_text_width(&text);
            if reference_width > 0 {
                put_space(buf, x, row.y, &theme);
                x += 1;
                put_reference(buf, x, row.y, &text, &theme);
                x += reference_width as u16;
            }
        }
    }
    if reserve > 0 {
        widgets::put(
            buf,
            x,
            row.y,
            suffix_width as u16,
            &suffix,
            Style::new().fg(theme.text_muted()).bg(theme.panel()),
        );
        x += suffix_width as u16;
    }
    x.min(start + available as u16)
}
