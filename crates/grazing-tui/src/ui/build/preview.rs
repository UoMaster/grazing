use super::*;
use grazing_schema::{BuildConflict, BuildPreview};

struct Line {
    text: String,
    style: LineStyle,
}

enum LineStyle {
    Title,
    Muted,
    Text,
    Error,
}

pub(super) fn content_rows(state: &BuildState) -> u16 {
    if state.preview_loading && state.preview.is_none() {
        return 1;
    }
    if state.preview_error.is_some() {
        return 1;
    }
    let Some(preview) = &state.preview else {
        return 1;
    };
    let conflicts = if preview.conflicts.is_empty() {
        0
    } else {
        2 + preview.conflicts.len()
    };
    let intent = usize::from(preview.intent.is_some());
    (6 + intent + preview.projects.len() + conflicts) as u16
}

fn line_count(preview: &BuildPreview) -> usize {
    let conflicts = if preview.conflicts.is_empty() {
        0
    } else {
        2 + preview.conflicts.len()
    };
    6 + usize::from(preview.intent.is_some()) + preview.projects.len() + conflicts
}

pub(super) fn render(
    app: &App,
    state: &BuildState,
    body: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    theme: &Theme,
) {
    if body.height < 1 {
        return;
    }
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Build)));
    if state.preview_loading && state.preview.is_none() {
        let text = format!("{} {}", app.spinner(), app.t("Loading preview…"));
        widgets::center_lines(
            buf,
            body,
            &[(
                &text,
                Style::new().fg(theme.accent_color()).bg(theme.panel()),
            )],
        );
        return;
    }
    if let Some(error) = &state.preview_error {
        let text = format!("! {error}");
        widgets::center_lines(
            buf,
            body,
            &[(&text, Style::new().fg(theme.danger()).bg(theme.panel()))],
        );
        return;
    }
    let Some(preview) = &state.preview else {
        widgets::center_lines(
            buf,
            body,
            &[(
                app.t("Preview is not ready"),
                Style::new().fg(theme.text_muted()).bg(theme.panel()),
            )],
        );
        return;
    };
    let lines = preview_lines(app, preview);
    debug_assert_eq!(lines.len(), line_count(preview));
    let view = body.height as usize;
    let max_scroll = lines.len().saturating_sub(view);
    let scroll = state.preview_scroll.min(max_scroll);
    for (row, line) in lines.iter().skip(scroll).take(view).enumerate() {
        let y = body.y + row as u16;
        let style = match line.style {
            LineStyle::Title => Style::new()
                .fg(theme.text_primary())
                .bg(theme.panel())
                .add_modifier(Modifier::BOLD),
            LineStyle::Muted => Style::new().fg(theme.text_muted()).bg(theme.panel()),
            LineStyle::Text => Style::new().fg(theme.text_secondary()).bg(theme.panel()),
            LineStyle::Error => Style::new().fg(theme.danger()).bg(theme.panel()),
        };
        widgets::put(buf, body.x, y, body.width, &line.text, style);
    }
    if max_scroll > 0 {
        widgets::scrollbar(
            buf,
            Rect::new(body.right(), body.y, 1, body.height),
            max_scroll.saturating_sub(scroll),
            max_scroll,
            theme,
        );
    }
}

fn pad(text: &str, width: usize) -> String {
    let width_used = console::measure_text_width(text);
    if width_used >= width {
        return text.to_string();
    }
    format!("{text}{}", " ".repeat(width - width_used))
}

fn preview_lines(app: &App, preview: &BuildPreview) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut push = |text: String, style: LineStyle| lines.push(Line { text, style });
    push(
        app.tr(
            "Workspace {workspace}",
            &[("workspace", &preview.workspace)],
        ),
        LineStyle::Title,
    );
    push(
        app.tr(
            "Path: {path}",
            &[(
                "path",
                &crate::util::display_path(std::path::Path::new(&preview.path)),
            )],
        ),
        LineStyle::Muted,
    );
    push(
        app.tr("Branch {branch}", &[("branch", &preview.branch)]),
        LineStyle::Text,
    );
    if let Some(intent) = &preview.intent {
        push(
            app.tr("Intent {intent}", &[("intent", intent)]),
            LineStyle::Text,
        );
    }
    let agents = match &preview.agents {
        Some(path) => app.tr(
            "AGENTS.md copied from {path}",
            &[(
                "path",
                &crate::util::display_path(std::path::Path::new(path)),
            )],
        ),
        None => app.t("No AGENTS.md copied").to_string(),
    };
    push(agents, LineStyle::Text);
    push(String::new(), LineStyle::Muted);
    let project_header = app.t("Project");
    let base_header = app.t("Base");
    let worktree_header = app.t("Worktree");
    let project_width = preview
        .projects
        .iter()
        .map(|project| console::measure_text_width(&project.name))
        .chain(std::iter::once(console::measure_text_width(project_header)))
        .max()
        .unwrap_or(6)
        .max(8)
        + 2;
    let base_width = preview
        .projects
        .iter()
        .map(|project| console::measure_text_width(&project.base))
        .chain(std::iter::once(console::measure_text_width(base_header)))
        .max()
        .unwrap_or(4)
        .max(6)
        + 2;
    push(
        format!(
            "{}{}{}",
            pad(project_header, project_width),
            pad(base_header, base_width),
            worktree_header
        ),
        LineStyle::Muted,
    );
    for project in &preview.projects {
        push(
            format!(
                "{}{}{}",
                pad(&project.name, project_width),
                pad(&project.base, base_width),
                crate::util::display_path(std::path::Path::new(&project.worktree))
            ),
            LineStyle::Text,
        );
    }
    if !preview.conflicts.is_empty() {
        push(String::new(), LineStyle::Muted);
        let count = preview.conflicts.len().to_string();
        push(
            app.tr(
                "{count} conflict(s) must be resolved before continuing",
                &[("count", &count)],
            ),
            LineStyle::Error,
        );
        for conflict in &preview.conflicts {
            push(
                format!("! {}", conflict_text(app, conflict)),
                LineStyle::Error,
            );
        }
    }
    lines
}

fn conflict_text(app: &App, conflict: &BuildConflict) -> String {
    let project = conflict.project.as_deref().unwrap_or("");
    let branch = conflict.branch.as_deref().unwrap_or("");
    let path = conflict
        .path
        .as_deref()
        .map(|path| crate::util::display_path(std::path::Path::new(path)))
        .unwrap_or_default();
    match conflict.code.as_str() {
        "workspace_exists" => app.tr(
            "Workspace directory already exists: {path}",
            &[("path", &path)],
        ),
        "dest_exists" => app.tr(
            "{project}: target directory already exists: {path}",
            &[("project", project), ("path", &path)],
        ),
        "branch_exists" => app.tr(
            "{project}: branch {branch} already exists",
            &[("project", project), ("branch", branch)],
        ),
        "base_missing" => app.tr(
            "{project}: base branch {branch} not found",
            &[("project", project), ("branch", branch)],
        ),
        "workspace_id_exists" => app
            .t("Workspace id already exists; choose another workspace name")
            .to_string(),
        "group_is_workspace" => app.tr(
            "Cannot use {path} as the workspace group because it is an existing workspace",
            &[("path", &path)],
        ),
        "project_in_workspace" => app.tr(
            "{project} is already in the workspace",
            &[("project", project)],
        ),
        "project_missing" => app.tr(
            "{project} is not a Git project in this directory",
            &[("project", project)],
        ),
        "no_commits" => app.tr(
            "{project} has no commits; make an initial commit first",
            &[("project", project)],
        ),
        _ => conflict.message.clone(),
    }
}
