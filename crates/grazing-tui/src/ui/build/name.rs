use super::*;
use crate::input::fit;

pub(super) fn render_name(
    app: &App,
    state: &BuildState,
    body: Rect,
    buf: &mut Buffer,
    theme: &Theme,
) {
    if body.height < 4 {
        return;
    }
    if state.name.loading {
        widgets::put(
            buf,
            body.x,
            body.y + 1,
            body.width,
            &format!(
                "{} {}",
                app.spinner(),
                app.t("asking the model for three branch names…")
            ),
            Style::new()
                .fg(theme.accent)
                .bg(theme.panel_bg)
                .add_modifier(Modifier::BOLD),
        );
        widgets::put(
            buf,
            body.x,
            body.y + 3,
            body.width,
            &fit(&state.intent.value, body.width as usize),
            Style::new().fg(theme.overlay1).bg(theme.panel_bg),
        );
        widgets::put(
            buf,
            body.x,
            body.y + 4,
            body.width,
            app.t("tab type a name · esc back"),
            Style::new().fg(theme.overlay0).bg(theme.panel_bg),
        );
        return;
    }
    if state.name.manual_mode || state.name.suggestions.is_empty() {
        widgets::put(
            buf,
            body.x,
            body.y + 1,
            body.width,
            app.t("branch name"),
            Style::new()
                .fg(theme.text)
                .bg(theme.panel_bg)
                .add_modifier(Modifier::BOLD),
        );
        let field = Rect::new(body.x, body.y + 2, body.width, 1);
        widgets::field(buf, field, &state.name.manual, true, theme);
        widgets::put(
            buf,
            body.x,
            body.y + 4,
            body.width,
            app.t(
                "lowercase letters, digits, and single hyphens · this is also the directory name",
            ),
            Style::new().fg(theme.overlay1).bg(theme.panel_bg),
        );
        if let Some(error) = &state.name.error {
            widgets::put(
                buf,
                body.x,
                body.y + 5,
                body.width,
                &format!("! {error}"),
                Style::new().fg(theme.red).bg(theme.panel_bg),
            );
        }
        return;
    }
    widgets::put(
        buf,
        body.x,
        body.y + 1,
        body.width,
        app.t("branch name"),
        Style::new()
            .fg(theme.text)
            .bg(theme.panel_bg)
            .add_modifier(Modifier::BOLD),
    );
    for (index, name) in state.name.suggestions.iter().enumerate() {
        let y = body.y + 2 + index as u16;
        if y >= body.bottom().saturating_sub(2) {
            break;
        }
        let selected = index == state.name.selected;
        let bg = if selected {
            theme.active_row_bg
        } else {
            theme.panel_bg
        };
        widgets::put(
            buf,
            body.x,
            y,
            body.width,
            &format!("{} {}  {name}", index + 1, if selected { "●" } else { "○" }),
            Style::new()
                .fg(if selected { theme.text } else { theme.subtext0 })
                .bg(bg)
                .add_modifier(if selected {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        );
    }
    if let Some(error) = &state.name.error {
        widgets::put(
            buf,
            body.x,
            body.y + 6,
            body.width,
            &format!("! {error}"),
            Style::new().fg(theme.red).bg(theme.panel_bg),
        );
    }
    widgets::put(
        buf,
        body.x,
        body.bottom().saturating_sub(1),
        body.width,
        app.t("enter use · r regenerate · tab type a name · esc back"),
        Style::new().fg(theme.overlay0).bg(theme.panel_bg),
    );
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
        body.y + 1,
        body.width,
        app.t("base branches"),
        Style::new()
            .fg(theme.text)
            .bg(theme.panel_bg)
            .add_modifier(Modifier::BOLD),
    );
    widgets::put_right(
        buf,
        Rect::new(body.x, body.y + 1, body.width.saturating_sub(1), 1),
        body.y + 1,
        if state.branches_loading {
            app.t("loading branches…")
        } else {
            app.t("enter change · c preview")
        },
        Style::new().fg(theme.overlay0).bg(theme.panel_bg),
    );
    let projects = state.base_projects();
    let view = body.height.saturating_sub(4) as usize;
    let start = state.base_cursor.saturating_sub(view.saturating_sub(1));
    for (y, (index, project)) in
        (body.y + 2..).zip(projects.iter().enumerate().skip(start).take(view))
    {
        let selected = index == state.base_cursor;
        let bg = if selected {
            theme.active_row_bg
        } else {
            theme.panel_bg
        };
        let rect = Rect::new(body.x, y, body.width, 1);
        widgets::fill(buf, rect, Style::new().bg(bg));
        widgets::put(
            buf,
            body.x + 1,
            y,
            body.width.saturating_sub(1),
            &project.name,
            Style::new()
                .fg(if selected { theme.text } else { theme.subtext0 })
                .bg(bg)
                .add_modifier(if selected {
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
            Rect::new(body.x, y, body.width.saturating_sub(1), 1),
            y,
            &base,
            Style::new().fg(theme.accent).bg(bg),
        );
        hits.push(Hit::new(rect, HitAction::BuildBase(index)));
    }
    if let Some(error) = &state.branch_error {
        widgets::put(
            buf,
            body.x,
            body.bottom().saturating_sub(3),
            body.width,
            &format!("! {error}"),
            Style::new().fg(theme.red).bg(theme.panel_bg),
        );
    }
    if let Some(error) = &state.error {
        widgets::put(
            buf,
            body.x,
            body.bottom().saturating_sub(2),
            body.width,
            &format!("! {error}"),
            Style::new().fg(theme.red).bg(theme.panel_bg),
        );
    }
}
