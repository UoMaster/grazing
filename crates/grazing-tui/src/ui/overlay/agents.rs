use super::*;
use crate::hit::{Hit, HitAction};
use crate::overlay::{AgentStep, AgentToolsOverlay};

pub(super) fn render(app: &App, state: &AgentToolsOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let height = match state.step {
        AgentStep::Tools => (state.rows() as u16 + 6).min(area.height.saturating_sub(2)),
        AgentStep::Name => 12,
    };
    let Some(rect) = rect_for(area, 68, height) else {
        return;
    };
    let border = Style::new().fg(theme.accent).bg(theme.panel_bg);
    let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel_bg)) else {
        return;
    };
    widgets::panel_title(
        buf,
        rect,
        &format!("agent tools · {}", state.workspace),
        Style::new()
            .fg(theme.accent)
            .bg(theme.panel_bg)
            .add_modifier(Modifier::BOLD),
        Style::new().bg(theme.panel_bg),
    );
    match state.step {
        AgentStep::Tools => render_tools(state, inner, buf, hits, &theme),
        AgentStep::Name => render_name(state, inner, buf, hits, &theme),
    }
}

fn render_tools(
    state: &AgentToolsOverlay,
    inner: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    widgets::put(
        buf,
        inner.x + 1,
        inner.y,
        inner.width.saturating_sub(1),
        "attach this workspace to an agent tool",
        Style::new().fg(theme.overlay1).bg(theme.panel_bg),
    );
    let rows = state.rows() as u16;
    let start = inner.y + 2;
    let visible = rows.min(inner.bottom().saturating_sub(2).saturating_sub(start));
    for index in 0..visible {
        let y = start + index;
        let selected = index as usize == state.selected;
        let bg = if selected {
            theme.active_row_bg
        } else {
            theme.panel_bg
        };
        let rect = Rect::new(inner.x, y, inner.width, 1);
        widgets::fill(buf, rect, Style::new().bg(bg));
        widgets::put(
            buf,
            inner.x + 1,
            y,
            inner.width.saturating_sub(1),
            if selected { "▸" } else { " " },
            Style::new().fg(theme.accent).bg(bg),
        );
        let tool = (index as usize)
            .checked_sub(1)
            .and_then(|tool| state.tools.get(tool));
        let (label, detail, detail_style) = match tool {
            Some(tool) => {
                let style = if !tool.available {
                    Style::new().fg(theme.red).bg(bg)
                } else {
                    Style::new().fg(theme.overlay0).bg(bg)
                };
                let detail = if tool.available {
                    tool.description.clone()
                } else {
                    tool.reason
                        .clone()
                        .unwrap_or_else(|| "not available".to_string())
                };
                (tool.name.clone(), detail, style)
            }
            None => (
                "Nothing".to_string(),
                "skip".to_string(),
                Style::new().fg(theme.overlay0).bg(bg),
            ),
        };
        let available = tool.is_none_or(|tool| tool.available);
        widgets::put(
            buf,
            inner.x + 3,
            y,
            inner.width.saturating_sub(3),
            &label,
            Style::new()
                .fg(if available {
                    theme.text
                } else {
                    theme.overlay1
                })
                .bg(bg)
                .add_modifier(if selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        );
        widgets::put_right(
            buf,
            Rect::new(inner.x, y, inner.width.saturating_sub(2), 1),
            y,
            &detail,
            detail_style,
        );
        hits.push(Hit::new(rect, HitAction::AgentTool(index as usize)));
    }
    let message = if state.loading {
        Some(("fetching agent tools…".to_string(), theme.overlay0))
    } else {
        state.error.as_ref().map(|error| (error.clone(), theme.red))
    };
    if let Some((text, color)) = message {
        widgets::put(
            buf,
            inner.x + 1,
            inner.bottom().saturating_sub(2),
            inner.width.saturating_sub(1),
            &text,
            Style::new().fg(color).bg(theme.panel_bg),
        );
    }
    let footer = Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1);
    widgets::put(
        buf,
        footer.x,
        footer.y,
        footer.width,
        " ↑↓ move · enter choose · esc skip",
        Style::new().fg(theme.overlay0).bg(theme.panel_bg),
    );
    hits.push(Hit::new(footer, HitAction::OverlayClose));
}

fn render_name(
    state: &AgentToolsOverlay,
    inner: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    let tool = state
        .current_tool()
        .map(|tool| tool.name.clone())
        .unwrap_or_default();
    widgets::put(
        buf,
        inner.x + 1,
        inner.y + 1,
        inner.width.saturating_sub(1),
        "tool",
        Style::new().fg(theme.overlay1).bg(theme.panel_bg),
    );
    widgets::put(
        buf,
        inner.x + 13,
        inner.y + 1,
        inner.width.saturating_sub(13),
        &tool,
        Style::new().fg(theme.text).bg(theme.panel_bg),
    );
    widgets::put(
        buf,
        inner.x + 1,
        inner.y + 3,
        inner.width.saturating_sub(1),
        "project name",
        Style::new().fg(theme.overlay1).bg(theme.panel_bg),
    );
    let field = Rect::new(inner.x + 1, inner.y + 4, inner.width.saturating_sub(2), 1);
    widgets::field(buf, field, &state.input, !state.attaching, theme);
    let message = state
        .error
        .as_deref()
        .unwrap_or("the workspace path is added as a folder project");
    widgets::put(
        buf,
        inner.x + 1,
        inner.y + 6,
        inner.width.saturating_sub(1),
        message,
        Style::new()
            .fg(if state.error.is_some() {
                theme.red
            } else {
                theme.overlay0
            })
            .bg(theme.panel_bg),
    );
    if state.attaching {
        widgets::put(
            buf,
            inner.x + 1,
            inner.y + 7,
            inner.width.saturating_sub(1),
            "attaching…",
            Style::new().fg(theme.yellow).bg(theme.panel_bg),
        );
    }
    let primary = Rect::new(inner.x, inner.bottom().saturating_sub(1), 10, 1);
    let back = Rect::new(inner.x + 12, inner.bottom().saturating_sub(1), 11, 1);
    widgets::button(
        buf,
        primary,
        " ↵ attach ",
        Style::new()
            .fg(theme.accent_foreground())
            .bg(theme.accent)
            .add_modifier(Modifier::BOLD),
    );
    widgets::button(
        buf,
        back,
        " esc back ",
        Style::new().fg(theme.text).bg(theme.surface0),
    );
    hits.push(Hit::new(primary, HitAction::AgentPrimary));
    hits.push(Hit::new(back, HitAction::AgentCancel));
}
