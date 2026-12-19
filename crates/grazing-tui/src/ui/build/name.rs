use super::*;
use crate::input::fit;

pub(super) fn render_name(
    app: &App,
    state: &BuildState,
    body: Rect,
    buf: &mut Buffer,
    theme: &Theme,
) {
    if body.height < 3 {
        return;
    }
    if state.name.loading {
        let text = format!(
            "{} {}",
            app.spinner(),
            app.t("Asking the model for three branch names…")
        );
        widgets::put(
            buf,
            body.x,
            body.y,
            body.width,
            &text,
            Style::new()
                .fg(theme.accent_color())
                .bg(theme.panel())
                .add_modifier(Modifier::BOLD),
        );
        if body.height > 2 {
            widgets::put(
                buf,
                body.x,
                body.y + 2,
                body.width,
                &fit(&state.intent.value, body.width as usize),
                Style::new().fg(theme.text_muted()).bg(theme.panel()),
            );
        }
        return;
    }
    if state.name.manual_mode || state.name.suggestions.is_empty() {
        widgets::put(
            buf,
            body.x,
            body.y,
            body.width,
            app.t("Branch name"),
            Style::new()
                .fg(theme.text_primary())
                .bg(theme.panel())
                .add_modifier(Modifier::BOLD),
        );
        if body.height > 1 {
            let field = Rect::new(body.x, body.y + 1, body.width, 1);
            widgets::field(buf, field, &state.name.manual, true, theme);
        }
        if body.height > 3 {
            widgets::put(
                buf,
                body.x,
                body.y + 3,
                body.width,
                app.t(
                    "Lowercase letters, digits, and single hyphens · this is also the directory name",
                ),
                Style::new().fg(theme.text_muted()).bg(theme.panel()),
            );
        }
        if let Some(error) = &state.name.error
            && body.height > 4
        {
            widgets::put(
                buf,
                body.x,
                body.y + 4,
                body.width,
                &format!("! {error}"),
                Style::new().fg(theme.danger()).bg(theme.panel()),
            );
        }
        return;
    }
    widgets::put(
        buf,
        body.x,
        body.y,
        body.width,
        app.t("Branch name"),
        Style::new()
            .fg(theme.text_primary())
            .bg(theme.panel())
            .add_modifier(Modifier::BOLD),
    );
    let names = state.name.suggestions.len().min(3);
    for (index, name) in state.name.suggestions.iter().take(names).enumerate() {
        let y = body.y + 1 + index as u16;
        if y >= body.bottom() {
            break;
        }
        let selected = index == state.name.selected;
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
        let row = Rect::new(body.x, y, body.width, 1);
        widgets::fill(buf, row, Style::new().fg(fg).bg(bg));
        widgets::put(
            buf,
            body.x,
            y,
            2,
            if selected { "▸" } else { " " },
            Style::new().fg(fg).bg(bg),
        );
        widgets::put(
            buf,
            body.x + 2,
            y,
            body.width.saturating_sub(2),
            &format!("{} {} {name}", index + 1, if selected { "●" } else { "○" }),
            Style::new().fg(fg).bg(bg).add_modifier(if selected {
                Modifier::BOLD
            } else {
                Modifier::empty()
            }),
        );
    }
    if let Some(error) = &state.name.error {
        let y = body.y + 2 + names as u16;
        if y < body.bottom() {
            widgets::put(
                buf,
                body.x,
                y,
                body.width,
                &format!("! {error}"),
                Style::new().fg(theme.danger()).bg(theme.panel()),
            );
        }
    }
    let hint_y = body.y + 2 + names as u16 + u16::from(state.name.error.is_some());
    if hint_y < body.bottom() {
        modal::hints(
            buf,
            Rect::new(body.x, hint_y, body.width, 1),
            &[
                ("1/2/3", app.t("Choose")),
                ("r", app.t("Regenerate")),
                ("tab", app.t("Type a name")),
            ],
            theme,
        );
    }
}

pub(super) fn render_bases(
    app: &App,
    state: &BuildState,
    body: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    if body.height < 3 {
        return;
    }
    widgets::put(
        buf,
        body.x,
        body.y,
        body.width,
        app.t("Base branches"),
        Style::new()
            .fg(theme.text_primary())
            .bg(theme.panel())
            .add_modifier(Modifier::BOLD),
    );
    if state.branches_loading {
        widgets::put_right(
            buf,
            Rect::new(body.x, body.y, body.width, 1),
            body.y,
            &format!("{} {}", app.spinner(), app.t("Loading branches…")),
            Style::new().fg(theme.accent_color()).bg(theme.panel()),
        );
    } else {
        modal::hint_right(
            buf,
            Rect::new(body.x, body.y, body.width, 1),
            "enter",
            app.t("Change"),
            theme,
        );
    }
    let projects = state.base_projects();
    let rows = projects.len().max(1) as u16;
    let errors = base_errors(state);
    let show_errors = !errors.is_empty();
    let list_height = body.height.saturating_sub(
        2 + if show_errors {
            1 + errors.len() as u16
        } else {
            0
        },
    );
    let view = list_height as usize;
    let start = state.base_cursor.saturating_sub(view.saturating_sub(1));
    for (y, (index, project)) in
        (body.y + 2..).zip(projects.iter().enumerate().skip(start).take(view))
    {
        if y >= body.bottom() {
            break;
        }
        let selected = index == state.base_cursor;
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
        let rect = Rect::new(body.x, y, body.width, 1);
        widgets::fill(buf, rect, Style::new().fg(fg).bg(bg));
        widgets::put(
            buf,
            body.x,
            y,
            2,
            if selected { "▸" } else { " " },
            Style::new().fg(fg).bg(bg),
        );
        widgets::put(
            buf,
            body.x + 2,
            y,
            body.width.saturating_sub(2),
            &project.name,
            Style::new().fg(fg).bg(bg).add_modifier(if selected {
                Modifier::BOLD
            } else {
                Modifier::empty()
            }),
        );
        let base = state
            .bases
            .get(&project.name)
            .cloned()
            .unwrap_or_else(|| "-".to_string());
        widgets::put_right(
            buf,
            Rect::new(body.x, y, body.width, 1),
            y,
            &base,
            Style::new()
                .fg(if selected {
                    theme.selection_fg()
                } else {
                    theme.accent_color()
                })
                .bg(bg),
        );
        hits.push(Hit::new(rect, HitAction::BuildBase(index)));
    }
    if show_errors {
        let blank_y = body.y + 2 + rows;
        let error_start = blank_y + 1;
        for (offset, error) in errors.iter().enumerate() {
            let y = error_start + offset as u16;
            if y >= body.bottom() {
                break;
            }
            widgets::put(
                buf,
                body.x,
                y,
                body.width,
                &format!("! {error}"),
                Style::new().fg(theme.danger()).bg(theme.panel()),
            );
        }
    }
}

fn base_errors(state: &BuildState) -> Vec<&str> {
    let mut errors = Vec::new();
    if let Some(error) = state.branch_error.as_deref() {
        errors.push(error);
    }
    if let Some(error) = state.error.as_deref() {
        errors.push(error);
    }
    errors
}
