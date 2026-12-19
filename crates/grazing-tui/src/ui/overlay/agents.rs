use crate::hit::{Hit, HitAction};
use crate::input::fit;
use crate::overlay::{AgentStep, AgentToolsOverlay};
use crate::ui::design;
use crate::ui::design::ModalWidth;
use crate::ui::modal::{self, ButtonKind, Modal, Tone};
use crate::ui::overlay::*;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub(super) fn render(app: &App, state: &AgentToolsOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let max = area.height.saturating_sub(design::MODAL_MARGIN_Y);
    let height = match state.step {
        AgentStep::Tools => (state.rows() as u16 + 6).min(max).max(3),
        AgentStep::Name => design::AGENT_NAME_HEIGHT.min(max).max(3),
    };
    let title = app.tr(
        "Agent tools · {workspace}",
        &[("workspace", &state.workspace)],
    );
    let Some(modal) = Modal::render(
        buf,
        area,
        ModalWidth::Wide,
        height,
        &title,
        Tone::Normal,
        &theme,
    ) else {
        return;
    };
    match state.step {
        AgentStep::Tools => render_tools(app, state, &modal, buf, hits, &theme),
        AgentStep::Name => render_name(app, state, &modal, buf, hits, &theme),
    }
}

fn render_tools(
    app: &App,
    state: &AgentToolsOverlay,
    modal: &Modal,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    let body = modal.body;
    if body.height == 0 {
        return;
    }
    widgets::put(
        buf,
        body.x,
        body.y,
        body.width,
        app.t("Attach this workspace to an agent tool"),
        Style::new().fg(theme.text_muted()).bg(theme.panel()),
    );
    let message = if state.loading {
        Some((
            format!("{} {}", app.spinner(), app.t("Fetching agent tools…")),
            theme.accent_color(),
        ))
    } else {
        state
            .error
            .as_ref()
            .map(|error| (format!("! {error}"), theme.danger()))
    };
    let list_height = body.height.saturating_sub(2 + u16::from(message.is_some()));
    if list_height > 0 {
        let rows = state.rows();
        let visible = (rows as u16).min(list_height) as usize;
        let start = state.selected.saturating_sub(visible.saturating_sub(1));
        let list = Rect::new(body.x, body.y + 2, body.width, list_height);
        for offset in 0..visible {
            let index = start + offset;
            if index >= rows {
                break;
            }
            let y = list.y + offset as u16;
            let selected = index == state.selected;
            let bg = if selected {
                theme.selection()
            } else {
                theme.panel()
            };
            let fg = if selected {
                theme.selection_fg()
            } else {
                theme.text_primary()
            };
            let rect = Rect::new(list.x, y, list.width, 1);
            widgets::fill(buf, rect, Style::new().fg(fg).bg(bg));
            widgets::put(
                buf,
                list.x,
                y,
                2,
                if selected { "▸" } else { " " },
                Style::new().fg(fg).bg(bg),
            );
            let tool = index.checked_sub(1).and_then(|tool| state.tools.get(tool));
            let (label, detail, available) = match tool {
                Some(tool) => {
                    let detail = if tool.available {
                        if tool.id == "orca" {
                            app.t("Create an Orca project for this workspace")
                                .to_string()
                        } else {
                            tool.description.clone()
                        }
                    } else {
                        tool.reason
                            .clone()
                            .unwrap_or_else(|| app.t("Not available").to_string())
                    };
                    (tool.name.clone(), detail, tool.available)
                }
                None => (
                    app.t("Nothing").to_string(),
                    app.t("Skip").to_string(),
                    true,
                ),
            };
            let detail_max = list.width.saturating_sub(4 + 12 + 2);
            let detail = fit(&detail, detail_max as usize);
            let detail_width = console::measure_text_width(&detail) as u16;
            let label_width = list.width.saturating_sub(4 + detail_width + 2).max(4);
            widgets::put(
                buf,
                list.x + 2,
                y,
                label_width,
                &label,
                Style::new()
                    .fg(if available {
                        fg
                    } else if selected {
                        theme.selection_fg()
                    } else {
                        theme.text_muted()
                    })
                    .bg(bg)
                    .add_modifier(if selected {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            );
            widgets::put(
                buf,
                list.x + list.width.saturating_sub(1 + detail_width),
                y,
                detail_width,
                &detail,
                Style::new()
                    .fg(if selected {
                        theme.selection_fg()
                    } else if tool.is_some_and(|tool| !tool.available) {
                        theme.danger()
                    } else {
                        theme.text_muted()
                    })
                    .bg(bg),
            );
            hits.push(Hit::new(rect, HitAction::AgentTool(index)));
        }
    }
    if let Some((text, color)) = message
        && body.height >= 3
    {
        widgets::put(
            buf,
            body.x,
            body.bottom().saturating_sub(1),
            body.width,
            &text,
            Style::new().fg(color).bg(theme.panel()),
        );
    }
    let hint = format!(
        "↑↓ {} · ↵ {} · esc {}",
        app.t("Move"),
        app.t("Choose"),
        app.t("Skip")
    );
    modal::footer_hint(buf, modal.footer, &hint, theme);
    hits.push(Hit::new(modal.footer, HitAction::OverlayClose));
}

fn render_name(
    app: &App,
    state: &AgentToolsOverlay,
    modal: &Modal,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    let body = modal.body;
    let tool = state
        .current_tool()
        .map(|tool| tool.name.clone())
        .unwrap_or_default();
    let label_style = Style::new().fg(theme.text_muted()).bg(theme.panel());
    let value_x = body.x + 16;
    let value_width = body.width.saturating_sub(16);
    if body.height > 0 {
        widgets::put(
            buf,
            body.x,
            body.y,
            body.width,
            app.t("Workspace path"),
            label_style,
        );
        widgets::put(
            buf,
            value_x,
            body.y,
            value_width,
            &state.path,
            Style::new().fg(theme.text_secondary()).bg(theme.panel()),
        );
    }
    if body.height > 1 {
        widgets::put(
            buf,
            body.x,
            body.y + 1,
            body.width,
            app.t("Tool"),
            label_style,
        );
        widgets::put(
            buf,
            value_x,
            body.y + 1,
            value_width,
            &tool,
            Style::new().fg(theme.text_primary()).bg(theme.panel()),
        );
    }
    if body.height > 4 {
        widgets::put(
            buf,
            body.x,
            body.y + 3,
            body.width,
            app.t("Project name"),
            label_style,
        );
        let field = Rect::new(body.x, body.y + 4, body.width, 1);
        widgets::field(buf, field, &state.input, !state.attaching, theme);
    }
    if body.height > 6 {
        let preview_text = if state.preview_loading {
            format!(
                "{} {}",
                app.spinner(),
                app.t("Checking existing Orca projects…")
            )
        } else if let Some(error) = &state.preview_error {
            app.tr(
                "Cannot check existing Orca projects: {error}",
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
                        "Will reuse existing Orca project “{existing}” and rename it to “{name}”",
                        &[("existing", &existing), ("name", &name)],
                    )
                } else {
                    app.tr(
                        "Will reuse existing Orca project “{existing}”",
                        &[("existing", &existing)],
                    )
                }
            } else {
                app.tr(
                    "Will create a new Orca project named “{name}”",
                    &[("name", &name)],
                )
            }
        } else {
            app.t("Will check existing Orca projects before attaching")
                .to_string()
        };
        widgets::put(
            buf,
            body.x,
            body.y + 6,
            body.width,
            &preview_text,
            Style::new()
                .fg(if state.preview_error.is_some() {
                    theme.danger()
                } else {
                    theme.accent_color()
                })
                .bg(theme.panel()),
        );
    }
    if body.height > 7 {
        widgets::put(
            buf,
            body.x,
            body.y + 7,
            body.width,
            app.t("Confirming attaches the workspace folder and opens or switches to Orca"),
            Style::new().fg(theme.text_muted()).bg(theme.panel()),
        );
    }
    if body.height > 9 {
        let message = state
            .error
            .as_deref()
            .unwrap_or(app.t("The workspace path is added as a folder project"));
        widgets::put(
            buf,
            body.x,
            body.y + 9,
            body.width,
            message,
            Style::new()
                .fg(if state.error.is_some() {
                    theme.danger()
                } else {
                    theme.text_faint()
                })
                .bg(theme.panel()),
        );
    }
    if state.attaching && body.height > 10 {
        let text = format!("{} {}", app.spinner(), app.t("Attaching…"));
        widgets::put(
            buf,
            body.x,
            body.y + 10,
            body.width,
            &text,
            Style::new().fg(theme.accent_color()).bg(theme.panel()),
        );
    }
    let primary_label = format!("↵ {}", app.t("Attach"));
    let back_label = format!("esc {}", app.t("Back"));
    let rects = modal::button_row(
        buf,
        modal.footer.x,
        modal.footer.y,
        modal.footer.right(),
        &[
            (&primary_label, ButtonKind::Primary),
            (&back_label, ButtonKind::Secondary),
        ],
        theme,
    );
    if let Some(rect) = rects.first() {
        hits.push(Hit::new(*rect, HitAction::AgentPrimary));
    }
    if let Some(rect) = rects.get(1) {
        hits.push(Hit::new(*rect, HitAction::AgentCancel));
    }
}
