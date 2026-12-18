use crate::app::App;
use crate::build::{BuildState, BuildStep};
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::theme::Theme;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

mod name;
mod preview;

pub fn render(app: &App, state: &BuildState, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let area = buf.area;
    let width = (area.width.saturating_sub(6)).clamp(50, 92);
    let height = (area.height.saturating_sub(4)).clamp(14, 30);
    let Some(rect) = widgets::centered(area, width, height) else {
        return;
    };
    let theme = app.theme;
    let border = Style::new().fg(theme.accent).bg(theme.panel_bg);
    let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel_bg)) else {
        return;
    };
    widgets::panel_title(
        buf,
        rect,
        app.t(state.title()),
        Style::new()
            .fg(theme.accent)
            .bg(theme.panel_bg)
            .add_modifier(Modifier::BOLD),
        Style::new().bg(theme.panel_bg),
    );
    render_steps(app, state, inner, buf, &theme);
    widgets::hline(
        buf,
        Rect::new(inner.x, inner.y + 1, inner.width, 1),
        inner.y + 1,
        Style::new().fg(theme.surface1).bg(theme.panel_bg),
    );
    let body = Rect::new(
        inner.x,
        inner.y + 2,
        inner.width,
        inner.height.saturating_sub(4),
    );
    match state.step {
        BuildStep::Projects => render_projects(app, state, body, buf, hits, &theme),
        BuildStep::Intent => render_intent(app, state, body, buf, &theme),
        BuildStep::Name => name::render_name(app, state, body, buf, &theme),
        BuildStep::Bases => name::render_bases(app, state, body, buf, hits, &theme),
        BuildStep::Preview => preview::render(app, state, body, buf, hits, &theme),
    }
    render_buttons(app, state, inner, buf, hits, &theme);
}

fn render_steps(app: &App, state: &BuildState, inner: Rect, buf: &mut Buffer, theme: &Theme) {
    let current = state.step_index();
    let mut x = inner.x;
    for (index, step) in state.steps().iter().enumerate() {
        let style = if index == current {
            Style::new()
                .fg(theme.accent)
                .bg(theme.panel_bg)
                .add_modifier(Modifier::BOLD)
        } else if index < current {
            Style::new().fg(theme.green).bg(theme.panel_bg)
        } else {
            Style::new().fg(theme.overlay0).bg(theme.panel_bg)
        };
        let text = format!("{}. {}", index + 1, app.t(step));
        let width = console::measure_text_width(&text) as u16;
        widgets::put(
            buf,
            x,
            inner.y,
            inner.width.saturating_sub(x - inner.x),
            &text,
            style,
        );
        x += width + 1;
        if index + 1 < state.steps().len() {
            widgets::put(
                buf,
                x,
                inner.y,
                inner.width.saturating_sub(x - inner.x),
                "›",
                Style::new().fg(theme.overlay0).bg(theme.panel_bg),
            );
            x += 2;
        }
    }
    if let Some(error) = &state.error {
        let width = console::measure_text_width(error) as u16;
        if width + x < inner.right() {
            widgets::put(
                buf,
                inner.right().saturating_sub(width),
                inner.y,
                width,
                error,
                Style::new().fg(theme.red).bg(theme.panel_bg),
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
        app.t("directory"),
        Style::new().fg(theme.overlay1).bg(theme.panel_bg),
    );
    widgets::put_right(
        buf,
        Rect::new(body.x, body.y, body.width.saturating_sub(1), 1),
        body.y,
        app.t("enter scan · tab projects"),
        Style::new().fg(theme.overlay0).bg(theme.panel_bg),
    );
    let field = Rect::new(body.x, body.y + 1, body.width, 1);
    widgets::field(buf, field, &state.dir, state.dir_focus, theme);
    hits.push(Hit::new(field, HitAction::BuildDirFocus));
    let mut y = body.y + 2;
    if state.scan_loading {
        widgets::put(
            buf,
            body.x,
            y,
            body.width,
            &format!("{} {}", app.spinner(), app.t("scanning directory…")),
            Style::new().fg(theme.accent).bg(theme.panel_bg),
        );
    } else if let Some(error) = &state.scan_error {
        widgets::put(
            buf,
            body.x,
            y,
            body.width,
            &format!("! {error}"),
            Style::new().fg(theme.red).bg(theme.panel_bg),
        );
    } else if let Some(error) = &state.error {
        widgets::put(
            buf,
            body.x,
            y,
            body.width,
            &format!("! {error}"),
            Style::new().fg(theme.red).bg(theme.panel_bg),
        );
    } else {
        let count = state.scan.len().to_string();
        let selected = state.selected.len().to_string();
        let text = app.tr(
            "{count} projects · {selected} selected",
            &[("count", &count), ("selected", &selected)],
        );
        widgets::put(
            buf,
            body.x,
            y,
            body.width,
            &text,
            Style::new().fg(theme.overlay1).bg(theme.panel_bg),
        );
    }
    y += 1;
    let header = Rect::new(body.x, y, body.width, 1);
    if state.filtering {
        widgets::field(buf, header, &state.filter, true, theme);
        hits.push(Hit::new(header, HitAction::BuildFilterFocus));
    } else {
        widgets::put(
            buf,
            body.x,
            y,
            body.width,
            app.t("projects"),
            Style::new()
                .fg(theme.overlay1)
                .bg(theme.panel_bg)
                .add_modifier(Modifier::BOLD),
        );
        widgets::put_right(
            buf,
            Rect::new(body.x, y, body.width.saturating_sub(1), 1),
            y,
            &format!(" / {}", app.t("filter")),
            Style::new().fg(theme.overlay0).bg(theme.panel_bg),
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
        widgets::put(
            buf,
            list.x + 1,
            list.y,
            list.width.saturating_sub(1),
            if state.scan_loading {
                app.t("scanning…")
            } else {
                app.t("no projects · change the directory")
            },
            Style::new().fg(theme.overlay0).bg(theme.panel_bg),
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
            theme.active_row_bg
        } else {
            theme.panel_bg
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
        let marker_color = if exists {
            theme.overlay0
        } else if checked {
            theme.accent
        } else {
            theme.overlay0
        };
        widgets::put(
            buf,
            list.x + 1,
            y,
            list.width.saturating_sub(1),
            marker,
            Style::new().fg(marker_color).bg(bg),
        );
        let status = if exists {
            app.t("in workspace").to_string()
        } else if !project.has_commits {
            app.t("no commits").to_string()
        } else if project.changes == 0 {
            app.t("clean").to_string()
        } else {
            let changes = project.changes.to_string();
            app.tr("{count} changes", &[("count", &changes)])
        };
        let status_width = console::measure_text_width(&status).min(18) as u16 + 1;
        widgets::put(
            buf,
            list.x + 3,
            y,
            list.width.saturating_sub(4 + status_width),
            &project.name,
            Style::new()
                .fg(if exists {
                    theme.overlay0
                } else if selected {
                    theme.text
                } else {
                    theme.subtext0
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
                .fg(if !project.has_commits && !exists {
                    theme.red
                } else if project.changes > 0 && !exists {
                    theme.yellow
                } else {
                    theme.overlay1
                })
                .bg(bg),
        );
        hits.push(Hit::new(rect, HitAction::BuildProject(row)));
    }
}

fn render_intent(app: &App, state: &BuildState, body: Rect, buf: &mut Buffer, theme: &Theme) {
    if body.height < 4 {
        return;
    }
    widgets::put(
        buf,
        body.x,
        body.y + 1,
        body.width,
        app.t("what are you working on?"),
        Style::new()
            .fg(theme.text)
            .bg(theme.panel_bg)
            .add_modifier(Modifier::BOLD),
    );
    let field = Rect::new(body.x, body.y + 2, body.width, 1);
    widgets::field(buf, field, &state.intent, true, theme);
    widgets::put(
        buf,
        body.x,
        body.y + 4,
        body.width,
        app.t("describe the change in any language · the model returns three branch names"),
        Style::new().fg(theme.overlay1).bg(theme.panel_bg),
    );
    widgets::put(
        buf,
        body.x,
        body.y + 5,
        body.width,
        app.t("enter generate · tab type a name yourself · esc back"),
        Style::new().fg(theme.overlay0).bg(theme.panel_bg),
    );
}

fn render_buttons(
    app: &App,
    state: &BuildState,
    inner: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    let y = inner.bottom().saturating_sub(1);
    let mut x = inner.x;
    let back = Rect::new(x, y, 11, 1);
    let back_label = if state.step == BuildStep::Projects {
        app.tr("esc {action}", &[("action", app.t("close"))])
    } else {
        app.tr("esc {action}", &[("action", app.t("back"))])
    };
    let back_text = format!(" {back_label} ");
    widgets::button(
        buf,
        back,
        &back_text,
        Style::new().fg(theme.text).bg(theme.surface0),
    );
    hits.push(Hit::new(back, HitAction::BuildBack));
    x += 12;
    if state.step == BuildStep::Projects {
        let all = Rect::new(x, y, 8, 1);
        let all_text = format!(" a {} ", app.t("all"));
        widgets::button(
            buf,
            all,
            &all_text,
            Style::new().fg(theme.text).bg(theme.surface0),
        );
        hits.push(Hit::new(all, HitAction::BuildToggleAll));
    }
    let next = Rect::new(inner.right().saturating_sub(14), y, 14, 1);
    let label = match state.step {
        BuildStep::Projects if state.dir_focus => {
            format!(" {} ", app.tr("↵ {action}", &[("action", app.t("scan"))]))
        }
        BuildStep::Bases => format!(" c {} ", app.t("preview")),
        BuildStep::Preview => format!(
            " {} ",
            app.tr("↵ {action}", &[("action", app.t("confirm"))])
        ),
        _ => format!(" {} ", app.tr("↵ {action}", &[("action", app.t("next"))])),
    };
    widgets::button(
        buf,
        next,
        &label,
        Style::new()
            .fg(theme.accent_foreground())
            .bg(theme.accent)
            .add_modifier(Modifier::BOLD),
    );
    let action = if state.step == BuildStep::Bases {
        HitAction::BuildPreview
    } else {
        HitAction::BuildNext
    };
    hits.push(Hit::new(next, action));
}
