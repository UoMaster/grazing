use super::*;
use crate::hit::{Hit, HitAction};
use crate::overlay::{AgentStep, AgentToolsOverlay};

pub(super) fn render(app: &App, state: &AgentToolsOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let height = match state.step {
        AgentStep::Tools => (state.rows() as u16 + 6).min(area.height.saturating_sub(2)),
        AgentStep::Name => 14,
    };
    let Some(rect) = rect_for(area, 84, height) else {
        return;
    };
    let border = Style::new().fg(theme.accent).bg(theme.panel_bg);
    let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel_bg)) else {
        return;
    };
    let title = app.tr(
        "agent tools · {workspace}",
        &[("workspace", &state.workspace)],
    );
    widgets::panel_title(
        buf,
        rect,
        &title,
        Style::new()
            .fg(theme.accent)
            .bg(theme.panel_bg)
            .add_modifier(Modifier::BOLD),
        Style::new().bg(theme.panel_bg),
    );
    match state.step {
        AgentStep::Tools => render_tools(app, state, inner, buf, hits, &theme),
        AgentStep::Name => render_name(app, state, inner, buf, hits, &theme),
    }
}

fn render_tools(
    app: &App,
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
        app.t("attach this workspace to an agent tool"),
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
                    if tool.id == "orca" {
                        app.t("create an Orca project for this workspace")
                            .to_string()
                    } else {
                        tool.description.clone()
                    }
                } else {
                    tool.reason
                        .clone()
                        .unwrap_or_else(|| app.t("not available").to_string())
                };
                (tool.name.clone(), detail, style)
            }
            None => (
                app.t("Nothing").to_string(),
                app.t("skip").to_string(),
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
        Some((
            format!("{} {}", app.spinner(), app.t("fetching agent tools…")),
            theme.overlay0,
        ))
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
        app.t("↑↓ move · enter choose · esc skip"),
        Style::new().fg(theme.overlay0).bg(theme.panel_bg),
    );
    hits.push(Hit::new(footer, HitAction::OverlayClose));
}

fn render_name(
    app: &App,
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
    let label_style = Style::new().fg(theme.overlay1).bg(theme.panel_bg);
    widgets::put(
        buf,
        inner.x + 1,
        inner.y,
        inner.width.saturating_sub(1),
        app.t("workspace path"),
        label_style,
    );
    widgets::put(
        buf,
        inner.x + 17,
        inner.y,
        inner.width.saturating_sub(17),
        &state.path,
        Style::new().fg(theme.subtext0).bg(theme.panel_bg),
    );
    widgets::put(
        buf,
        inner.x + 1,
        inner.y + 1,
        inner.width.saturating_sub(1),
        app.t("tool"),
        label_style,
    );
    widgets::put(
        buf,
        inner.x + 17,
        inner.y + 1,
        inner.width.saturating_sub(17),
        &tool,
        Style::new().fg(theme.text).bg(theme.panel_bg),
    );
    widgets::put(
        buf,
        inner.x + 1,
        inner.y + 3,
        inner.width.saturating_sub(1),
        app.t("project name"),
        label_style,
    );
    let field = Rect::new(inner.x + 1, inner.y + 4, inner.width.saturating_sub(2), 1);
    widgets::field(buf, field, &state.input, !state.attaching, theme);
    let preview_text = if state.preview_loading {
        format!(
            "{} {}",
            app.spinner(),
            app.t("checking existing Orca projects…")
        )
    } else if let Some(error) = &state.preview_error {
        app.tr(
            "cannot check existing Orca projects: {error}",
            &[("error", error)],
        )
    } else if let Some(preview) = &state.preview {
        let name = state.input.value.trim().to_string();
        if preview.action == "reuse" {
            let existing = preview
                .existing_name
                .clone()
                .unwrap_or_else(|| preview.name.clone());
            if name != existing {
                app.tr(
                    "will reuse existing Orca project “{existing}” and rename it to “{name}”",
                    &[("existing", &existing), ("name", &name)],
                )
            } else {
                app.tr(
                    "will reuse existing Orca project “{existing}”",
                    &[("existing", &existing)],
                )
            }
        } else {
            app.tr(
                "will create a new Orca project named “{name}”",
                &[("name", &name)],
            )
        }
    } else {
        app.t("will check existing Orca projects before attaching")
            .to_string()
    };
    widgets::put(
        buf,
        inner.x + 1,
        inner.y + 6,
        inner.width.saturating_sub(1),
        &preview_text,
        Style::new().fg(theme.accent).bg(theme.panel_bg),
    );
    widgets::put(
        buf,
        inner.x + 1,
        inner.y + 7,
        inner.width.saturating_sub(1),
        app.t("confirming attaches the workspace folder and opens or switches to Orca"),
        Style::new().fg(theme.overlay1).bg(theme.panel_bg),
    );
    let message = state
        .error
        .as_deref()
        .unwrap_or(app.t("the workspace path is added as a folder project"));
    widgets::put(
        buf,
        inner.x + 1,
        inner.y + 9,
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
            inner.y + 10,
            inner.width.saturating_sub(1),
            &format!("{} {}", app.spinner(), app.t("attaching…")),
            Style::new().fg(theme.yellow).bg(theme.panel_bg),
        );
    }
    let primary_label = format!(" {} ", app.tr("↵ {action}", &[("action", app.t("attach"))]));
    let back_label = format!(" {} ", app.tr("esc {action}", &[("action", app.t("back"))]));
    let primary_width = console::measure_text_width(&primary_label) as u16 + 1;
    let back_width = console::measure_text_width(&back_label) as u16 + 1;
    let primary = Rect::new(inner.x, inner.bottom().saturating_sub(1), primary_width, 1);
    let back = Rect::new(
        inner.x + primary_width + 2,
        inner.bottom().saturating_sub(1),
        back_width,
        1,
    );
    widgets::button(
        buf,
        primary,
        &primary_label,
        Style::new()
            .fg(theme.accent_foreground())
            .bg(theme.accent)
            .add_modifier(Modifier::BOLD),
    );
    widgets::button(
        buf,
        back,
        &back_label,
        Style::new().fg(theme.text).bg(theme.surface0),
    );
    hits.push(Hit::new(primary, HitAction::AgentPrimary));
    hits.push(Hit::new(back, HitAction::AgentCancel));
}
