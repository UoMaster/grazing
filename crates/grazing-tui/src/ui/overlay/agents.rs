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
    let height = match state.step {
        AgentStep::Tools => design::agents_tools_height(area, state.rows(), message.is_some()),
        AgentStep::Name => design::agents_name_height(area),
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
        AgentStep::Tools => {
            render_tools(app, state, &modal, message, buf, hits, &theme);
        }
        AgentStep::Name => render_name(app, state, &modal, buf, hits, &theme),
    }
}

fn render_tools(
    app: &App,
    state: &AgentToolsOverlay,
    modal: &Modal,
    message: Option<(String, ratatui::style::Color)>,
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
    let reserved = 2u16 + if message.is_some() { 2 } else { 0 };
    let list_height = body.height.saturating_sub(reserved);
    if list_height > 0 && body.height >= 2 {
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
                list.x + list.width.saturating_sub(detail_width),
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
    modal::hints(
        buf,
        modal.footer,
        &[
            ("↑↓", app.t("Move")),
            ("↵", app.t("Choose")),
            ("esc", app.t("Skip")),
        ],
        theme,
    );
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
    put_row(buf, body, 0, app.t("Workspace path"), label_style);
    put_value(
        buf,
        body,
        value_x,
        value_width,
        0,
        &state.path,
        Style::new().fg(theme.text_secondary()).bg(theme.panel()),
        true,
    );
    put_row(buf, body, 1, app.t("Tool"), label_style);
    put_value(
        buf,
        body,
        value_x,
        value_width,
        1,
        &tool,
        Style::new().fg(theme.text_primary()).bg(theme.panel()),
        false,
    );
    put_row(
        buf,
        body,
        3,
        app.t("Project name"),
        Style::new()
            .fg(theme.text_primary())
            .bg(theme.panel())
            .add_modifier(Modifier::BOLD),
    );
    if body.height > 4 {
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
                        "Reuse “{existing}” as “{name}”",
                        &[("existing", &existing), ("name", &name)],
                    )
                } else {
                    app.tr(
                        "Reuse Orca project “{existing}”",
                        &[("existing", &existing)],
                    )
                }
            } else {
                app.tr("Create Orca project “{name}”", &[("name", &name)])
            }
        } else {
            app.t("Will check existing Orca projects before attaching")
                .to_string()
        };
        put_row(
            buf,
            body,
            6,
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
    put_row(
        buf,
        body,
        7,
        app.t("Confirming attaches the workspace folder and opens or switches to Orca"),
        Style::new().fg(theme.text_muted()).bg(theme.panel()),
    );
    if body.height > 9 {
        let (message, color) = if let Some(error) = state.error.as_deref() {
            (format!("! {error}"), theme.danger())
        } else if state.attaching {
            (
                format!("{} {}", app.spinner(), app.t("Attaching…")),
                theme.accent_color(),
            )
        } else {
            (
                app.t("The workspace path is added as a folder project")
                    .to_string(),
                theme.text_faint(),
            )
        };
        put_row(
            buf,
            body,
            9,
            &message,
            Style::new().fg(color).bg(theme.panel()),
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

fn put_row(buf: &mut Buffer, body: Rect, row: u16, text: &str, style: Style) {
    let y = body.y.saturating_add(row);
    if y < body.bottom() {
        widgets::put(buf, body.x, y, body.width, text, style);
    }
}

#[allow(clippy::too_many_arguments)]
fn put_value(
    buf: &mut Buffer,
    body: Rect,
    x: u16,
    width: u16,
    row: u16,
    text: &str,
    style: Style,
    elide: bool,
) {
    let y = body.y.saturating_add(row);
    if y < body.bottom() && width > 0 {
        let text = if elide {
            widgets::elide_start(text, width as usize)
        } else {
            text.to_string()
        };
        widgets::put(buf, x, y, width, &text, style);
    }
}
