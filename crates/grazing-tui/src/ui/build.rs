use crate::app::App;
use crate::build::{BuildState, BuildStep};
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::theme::Theme;
use crate::ui::design;
use crate::ui::design::ModalWidth;
use crate::ui::modal::{Modal, Tone};
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

mod name;
mod preview;

pub fn render(app: &App, state: &BuildState, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let area = buf.area;
    let height = design::build_height(area.height);
    let theme = app.theme;
    let title = app.t(state.title());
    let Some(modal) = Modal::render(
        buf,
        area,
        ModalWidth::Wide,
        height,
        title,
        Tone::Normal,
        &theme,
    ) else {
        return;
    };
    let body = modal.body;
    if body.height < 2 {
        return;
    }
    render_steps(app, state, body, buf, &theme);
    widgets::hline(
        buf,
        Rect::new(body.x, body.y + 1, body.width, 1),
        body.y + 1,
        Style::new().fg(theme.divider()).bg(theme.panel()),
    );
    let content = Rect::new(
        body.x,
        body.y + 2,
        body.width,
        body.height.saturating_sub(3),
    );
    match state.step {
        BuildStep::Projects => render_projects(app, state, content, buf, hits, &theme),
        BuildStep::Intent => render_intent(app, state, content, buf, &theme),
        BuildStep::Name => name::render_name(app, state, content, buf, &theme),
        BuildStep::Bases => name::render_bases(app, state, content, buf, hits, &theme),
        BuildStep::Preview => preview::render(app, state, content, buf, hits, &theme),
    }
    render_buttons(app, state, &modal, buf, hits, &theme);
}

fn render_steps(app: &App, state: &BuildState, area: Rect, buf: &mut Buffer, theme: &Theme) {
    let current = state.step_index();
    let mut x = area.x;
    for (index, step) in state.steps().iter().enumerate() {
        let style = if index == current {
            Style::new()
                .fg(theme.accent_color())
                .bg(theme.panel())
                .add_modifier(Modifier::BOLD)
        } else if index < current {
            Style::new().fg(theme.success()).bg(theme.panel())
        } else {
            Style::new().fg(theme.text_faint()).bg(theme.panel())
        };
        if index > 0 {
            let separator = " › ";
            widgets::put(
                buf,
                x,
                area.y,
                area.right().saturating_sub(x),
                separator,
                Style::new().fg(theme.text_faint()).bg(theme.panel()),
            );
            x += console::measure_text_width(separator) as u16;
        }
        let text = format!("{}. {}", index + 1, app.t(step));
        let width = console::measure_text_width(&text) as u16;
        widgets::put(buf, x, area.y, area.right().saturating_sub(x), &text, style);
        x += width;
    }
    if let Some(error) = &state.error {
        let text = format!("! {error}");
        let width = console::measure_text_width(&text) as u16;
        if x + 2 < area.right().saturating_sub(width) {
            widgets::put_right(
                buf,
                Rect::new(area.x, area.y, area.width, 1),
                area.y,
                &text,
                Style::new().fg(theme.danger()).bg(theme.panel()),
            );
        }
    }
}

fn render_projects(
    app: &App,
    state: &BuildState,
    body: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    if body.height < 5 {
        return;
    }
    widgets::put(
        buf,
        body.x,
        body.y,
        body.width,
        app.t("Directory"),
        Style::new().fg(theme.text_muted()).bg(theme.panel()),
    );
    widgets::put_right(
        buf,
        Rect::new(body.x, body.y, body.width, 1),
        body.y,
        app.t("enter Scan · tab Projects"),
        Style::new().fg(theme.text_faint()).bg(theme.panel()),
    );
    let field = Rect::new(body.x, body.y + 1, body.width, 1);
    widgets::field(buf, field, &state.dir, state.dir_focus, theme);
    hits.push(Hit::new(field, HitAction::BuildDirFocus));
    let mut y = body.y + 2;
    if state.scan_loading {
        let text = format!("{} {}", app.spinner(), app.t("Scanning directory…"));
        widgets::put(
            buf,
            body.x,
            y,
            body.width,
            &text,
            Style::new().fg(theme.accent_color()).bg(theme.panel()),
        );
    } else if let Some(error) = &state.scan_error {
        widgets::put(
            buf,
            body.x,
            y,
            body.width,
            &format!("! {error}"),
            Style::new().fg(theme.danger()).bg(theme.panel()),
        );
    } else if let Some(error) = &state.error {
        widgets::put(
            buf,
            body.x,
            y,
            body.width,
            &format!("! {error}"),
            Style::new().fg(theme.danger()).bg(theme.panel()),
        );
    } else {
        let count = state.scan.len().to_string();
        let selected = state.selected.len().to_string();
        let text = if state.scan.len() == 1 {
            app.tr(
                "1 project · {selected} selected",
                &[("selected", &selected)],
            )
        } else {
            app.tr(
                "{count} projects · {selected} selected",
                &[("count", &count), ("selected", &selected)],
            )
        };
        widgets::put(
            buf,
            body.x,
            y,
            body.width,
            &text,
            Style::new().fg(theme.text_muted()).bg(theme.panel()),
        );
    }
    y += 1;
    let header = Rect::new(body.x, y, body.width, 1);
    if state.filtering {
        widgets::field(buf, header, &state.filter, true, theme);
        if state.filter.value.is_empty() {
            widgets::put(
                buf,
                header.x + 1,
                y,
                header.width.saturating_sub(1),
                &format!("/ {}", app.t("Filter")),
                Style::new()
                    .fg(theme.text_faint())
                    .bg(theme.control_active()),
            );
        }
        hits.push(Hit::new(header, HitAction::BuildFilterFocus));
    } else {
        widgets::put(
            buf,
            body.x,
            y,
            body.width,
            app.t("Projects"),
            Style::new()
                .fg(theme.text_muted())
                .bg(theme.panel())
                .add_modifier(Modifier::BOLD),
        );
        widgets::put_right(
            buf,
            Rect::new(body.x, y, body.width, 1),
            y,
            &format!("/ {}", app.t("Filter")),
            Style::new().fg(theme.text_faint()).bg(theme.panel()),
        );
        hits.push(Hit::new(header, HitAction::BuildFilterFocus));
    }
    y += 1;
    let list = Rect::new(body.x, y, body.width, body.bottom().saturating_sub(y));
    hits.push(Hit::new(list, HitAction::Scroll(ScrollArea::Build)));
    let visible = state.visible_projects();
    let view = list.height as usize;
    if view == 0 {
        return;
    }
    if visible.is_empty() {
        widgets::center_lines(
            buf,
            list,
            &[(
                if state.scan_loading {
                    app.t("Scanning…")
                } else {
                    app.t("No projects · change the directory")
                },
                Style::new().fg(theme.text_muted()).bg(theme.panel()),
            )],
        );
        return;
    }
    let start = state.cursor.saturating_sub(view.saturating_sub(1));
    for (row, visible_index) in visible.iter().enumerate().skip(start).take(view) {
        let Some(project) = state.scan.get(*visible_index) else {
            continue;
        };
        let y = list.y + (row - start) as u16;
        let selected = row == state.cursor;
        let bg = if selected {
            theme.selection()
        } else {
            theme.panel()
        };
        let fg = if selected {
            theme.selection_fg()
        } else {
            theme.text_secondary()
        };
        let rect = Rect::new(list.x, y, list.width, 1);
        widgets::fill(buf, rect, Style::new().bg(bg));
        let checked = state.selected.contains(&project.name);
        let exists = state.existing.contains(&project.name);
        let marker = if exists {
            "·"
        } else if checked {
            "●"
        } else {
            "○"
        };
        let marker_color = if selected {
            theme.selection_fg()
        } else if exists {
            theme.text_faint()
        } else if checked {
            theme.accent_color()
        } else {
            theme.text_faint()
        };
        widgets::put(
            buf,
            list.x,
            y,
            2,
            if selected { "▸" } else { " " },
            Style::new().fg(fg).bg(bg),
        );
        widgets::put(
            buf,
            list.x + 2,
            y,
            2,
            marker,
            Style::new().fg(marker_color).bg(bg),
        );
        let status = if exists {
            app.t("In workspace").to_string()
        } else if !project.has_commits {
            app.t("No commits").to_string()
        } else if project.changes == 0 {
            app.t("Clean").to_string()
        } else {
            let changes = project.changes.to_string();
            app.tr("{count} changes", &[("count", &changes)])
        };
        let status_width = console::measure_text_width(&status).min(18) as u16 + 1;
        widgets::put(
            buf,
            list.x + 4,
            y,
            list.width.saturating_sub(4 + status_width),
            &project.name,
            Style::new()
                .fg(if selected {
                    theme.selection_fg()
                } else if exists {
                    theme.text_faint()
                } else {
                    theme.text_secondary()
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
            Rect::new(list.x, y, list.width.saturating_sub(1), 1),
            y,
            &status,
            Style::new()
                .fg(if selected {
                    theme.selection_fg()
                } else if !project.has_commits && !exists {
                    theme.danger()
                } else if project.changes > 0 && !exists {
                    theme.warning()
                } else {
                    theme.text_muted()
                })
                .bg(bg),
        );
        hits.push(Hit::new(rect, HitAction::BuildProject(row)));
    }
}

fn render_intent(app: &App, state: &BuildState, body: Rect, buf: &mut Buffer, theme: &Theme) {
    if body.height < 3 {
        return;
    }
    widgets::put(
        buf,
        body.x,
        body.y,
        body.width,
        app.t("What are you working on?"),
        Style::new()
            .fg(theme.text_primary())
            .bg(theme.panel())
            .add_modifier(Modifier::BOLD),
    );
    let field = Rect::new(body.x, body.y + 1, body.width, 1);
    widgets::field(buf, field, &state.intent, true, theme);
    if body.height > 3 {
        widgets::put(
            buf,
            body.x,
            body.y + 3,
            body.width,
            app.t("Describe the change in any language · the model returns three branch names"),
            Style::new().fg(theme.text_muted()).bg(theme.panel()),
        );
    }
    if body.height > 4 {
        widgets::put(
            buf,
            body.x,
            body.y + 4,
            body.width,
            app.t("enter Generate · tab Type a name yourself · esc Back"),
            Style::new().fg(theme.text_faint()).bg(theme.panel()),
        );
    }
}

fn render_buttons(
    app: &App,
    state: &BuildState,
    modal: &Modal,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    let footer = modal.footer;
    let back_action = if state.step == BuildStep::Projects {
        app.t("Close")
    } else {
        app.t("Back")
    };
    let back_label = format!("esc {back_action}");
    let back_width = widgets::button_width(&back_label);
    let next_label = match state.step {
        BuildStep::Projects if state.dir_focus => {
            format!("↵ {}", app.t("Scan"))
        }
        BuildStep::Bases => format!("c {}", app.t("Preview")),
        BuildStep::Preview => format!("↵ {}", app.t("Confirm")),
        _ => format!("↵ {}", app.t("Next")),
    };
    let next_width = widgets::button_width(&next_label);
    let next_rect = Rect::new(
        footer.right().saturating_sub(next_width),
        footer.y,
        next_width.min(footer.width),
        1,
    );
    let mut x = footer.x;
    if back_width <= next_rect.x.saturating_sub(x) {
        let rect = Rect::new(x, footer.y, back_width, 1);
        widgets::button(buf, rect, &back_label, theme.button_secondary());
        hits.push(Hit::new(rect, HitAction::BuildBack));
        x = rect.right().saturating_add(design::BUTTON_GAP);
    }
    if state.step == BuildStep::Projects {
        let all_label = format!("a {}", app.t("All"));
        let all_width = widgets::button_width(&all_label);
        if x + all_width + design::BUTTON_GAP <= next_rect.x {
            let rect = Rect::new(x, footer.y, all_width, 1);
            widgets::button(buf, rect, &all_label, theme.button_secondary());
            hits.push(Hit::new(rect, HitAction::BuildToggleAll));
        }
    }
    widgets::button(buf, next_rect, &next_label, theme.button_primary());
    let action = if state.step == BuildStep::Bases {
        HitAction::BuildPreview
    } else {
        HitAction::BuildNext
    };
    hits.push(Hit::new(next_rect, action));
}
