use super::*;
use crate::overlay::{ConfirmAction, ConfirmLine, ConfirmLineKind, ConfirmOverlay};
use grazing_schema::RemovalPlan;

pub(super) fn render(app: &App, confirm: &ConfirmOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let lines = display_lines(app, confirm);
    let toggle_rows = if confirm.toggles { 3 } else { 0 };
    let height = (lines.len() as u16 + toggle_rows + 6).clamp(9, area.height.saturating_sub(2));
    let Some(rect) = rect_for(area, 72, height) else {
        return;
    };
    let accent = if confirm.danger {
        theme.red
    } else {
        theme.accent
    };
    let border = Style::new().fg(accent).bg(theme.panel_bg);
    let Some(inner) = widgets::panel(buf, rect, border, Style::new().bg(theme.panel_bg)) else {
        return;
    };
    let title = match &confirm.action {
        ConfirmAction::RemoveWorkspace { .. } => app.t("remove workspace").to_string(),
        ConfirmAction::RemoveProject { project, .. } => {
            app.tr("remove {project}", &[("project", project)])
        }
        _ => confirm.title.clone(),
    };
    widgets::panel_title(
        buf,
        rect,
        &title,
        Style::new()
            .fg(accent)
            .bg(theme.panel_bg)
            .add_modifier(Modifier::BOLD),
        Style::new().bg(theme.panel_bg),
    );
    let reserved = 1 + toggle_rows + if toggle_rows > 0 { 1 } else { 0 };
    let body_height = inner.height.saturating_sub(reserved).max(1);
    let body = Rect::new(inner.x, inner.y, inner.width, body_height);
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Confirm)));
    let view = body.height as usize;
    let max_scroll = lines.len().saturating_sub(view);
    let scroll = confirm.scroll.min(max_scroll);
    for (row, line) in lines.iter().skip(scroll).take(view).enumerate() {
        let y = body.y + row as u16;
        let style = match line.kind {
            ConfirmLineKind::Text => Style::new().fg(theme.text).bg(theme.panel_bg),
            ConfirmLineKind::Muted => Style::new().fg(theme.overlay1).bg(theme.panel_bg),
            ConfirmLineKind::Warning => Style::new().fg(theme.yellow).bg(theme.panel_bg),
            ConfirmLineKind::Error => Style::new().fg(theme.red).bg(theme.panel_bg),
        };
        widgets::put(
            buf,
            inner.x + 1,
            y,
            inner.width.saturating_sub(2),
            &line.text,
            style,
        );
    }
    if max_scroll > 0 {
        widgets::scrollbar(
            buf,
            Rect::new(body.right().saturating_sub(1), body.y, 1, body.height),
            max_scroll.saturating_sub(scroll),
            max_scroll,
            &theme,
        );
    }
    if confirm.toggles {
        let mut y = inner.bottom().saturating_sub(4);
        render_toggle(
            buf,
            hits,
            Rect::new(inner.x, y, inner.width, 1),
            "b",
            app.t("keep branches in the source project"),
            confirm.keep_branches,
            HitAction::ConfirmToggleKeep,
            &theme,
        );
        y += 1;
        render_toggle(
            buf,
            hits,
            Rect::new(inner.x, y, inner.width, 1),
            "f",
            app.t("force removal of dirty worktrees"),
            confirm.force,
            HitAction::ConfirmToggleForce,
            &theme,
        );
        y += 1;
        render_toggle(
            buf,
            hits,
            Rect::new(inner.x, y, inner.width, 1),
            "x",
            app.t("force-delete branches with unpushed or unmerged commits"),
            confirm.force_branch && !confirm.keep_branches,
            HitAction::ConfirmToggleForceBranch,
            &theme,
        );
    }
    let buttons = Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1);
    let confirm_label = format!(
        " {} ",
        app.tr("↵ {action}", &[("action", app.t("confirm"))])
    );
    let cancel_label = format!(
        " {} ",
        app.tr("esc {action}", &[("action", app.t("cancel"))])
    );
    let primary_width = console::measure_text_width(&confirm_label) as u16 + 1;
    let cancel_width = console::measure_text_width(&cancel_label) as u16 + 1;
    let primary = Rect::new(buttons.x, buttons.y, primary_width, 1);
    let cancel = Rect::new(buttons.x + primary_width + 2, buttons.y, cancel_width, 1);
    widgets::button(
        buf,
        primary,
        &confirm_label,
        Style::new()
            .fg(theme.accent_foreground())
            .bg(accent)
            .add_modifier(Modifier::BOLD),
    );
    widgets::button(
        buf,
        cancel,
        &cancel_label,
        Style::new().fg(theme.text).bg(theme.surface0),
    );
    hits.push(Hit::new(primary, HitAction::ConfirmPrimary));
    hits.push(Hit::new(cancel, HitAction::ConfirmCancel));
}

pub(crate) fn display_lines(app: &App, confirm: &ConfirmOverlay) -> Vec<ConfirmLine> {
    if !confirm.action.removal() {
        return confirm
            .lines
            .iter()
            .map(|line| ConfirmLine {
                text: line.text.clone(),
                kind: line.kind,
            })
            .collect();
    }
    let mut lines = Vec::new();
    if confirm.plan_loading && confirm.plan.is_none() {
        lines.push(line(
            format!("{} {}", app.spinner(), app.t("loading removal plan…")),
            ConfirmLineKind::Muted,
        ));
        return lines;
    }
    if let Some(error) = &confirm.plan_error {
        lines.push(line(format!("! {error}"), ConfirmLineKind::Error));
    }
    let Some(plan) = &confirm.plan else {
        if lines.is_empty() {
            lines.push(line(
                app.t("removal plan is not ready").to_string(),
                ConfirmLineKind::Muted,
            ));
        }
        return lines;
    };
    plan_lines(app, plan, confirm, &mut lines);
    lines
}

fn plan_lines(
    app: &App,
    plan: &RemovalPlan,
    confirm: &ConfirmOverlay,
    lines: &mut Vec<ConfirmLine>,
) {
    lines.push(line(
        app.tr("workspace {workspace}", &[("workspace", &plan.workspace)]),
        ConfirmLineKind::Text,
    ));
    lines.push(line(
        app.tr(
            "path: {path}",
            &[(
                "path",
                &crate::util::display_path(std::path::Path::new(&plan.path)),
            )],
        ),
        ConfirmLineKind::Muted,
    ));
    let is_workspace = matches!(confirm.action, ConfirmAction::RemoveWorkspace { .. });
    if is_workspace {
        lines.push(line(
            app.t("deletes the entire workspace directory, including non-Git files (AGENTS.md, ignored files)"),
            ConfirmLineKind::Warning,
        ));
    } else {
        lines.push(line(
            app.t("removes the project worktree, including non-Git files in it"),
            ConfirmLineKind::Warning,
        ));
    }
    if confirm.keep_branches {
        lines.push(line(
            app.t("branches are kept in their source projects"),
            ConfirmLineKind::Muted,
        ));
    } else {
        lines.push(line(
            app.t("branches will be deleted from their source projects"),
            ConfirmLineKind::Warning,
        ));
    }
    lines.push(line("", ConfirmLineKind::Muted));
    for project in &plan.projects {
        let branch = project.branch_label();
        lines.push(line(
            app.tr(
                "{project} · branch {branch}",
                &[("project", &project.name), ("branch", &branch)],
            ),
            ConfirmLineKind::Text,
        ));
        lines.push(line(
            format!(
                "  {}",
                crate::util::display_path(std::path::Path::new(&project.worktree))
            ),
            ConfirmLineKind::Muted,
        ));
        let changes = project.changes.to_string();
        let unpushed = project.unpushed.to_string();
        let unmerged = project.unmerged_label();
        let base = project.base.as_deref().unwrap_or("-");
        let action = if confirm.keep_branches {
            app.t("keep").to_string()
        } else {
            match &project.delete_branch {
                Some(branch) => app.tr("delete {branch}", &[("branch", branch)]),
                None => "-".to_string(),
            }
        };
        lines.push(line(
            app.tr(
                "  {action} · changes {changes} · unpushed {unpushed} · unmerged {unmerged} (base {base})",
                &[
                    ("action", &action),
                    ("changes", &changes),
                    ("unpushed", &unpushed),
                    ("unmerged", &unmerged),
                    ("base", base),
                ],
            ),
            ConfirmLineKind::Muted,
        ));
        if !project.present {
            lines.push(line(
                format!("  ! {}", app.t("worktree is missing")),
                ConfirmLineKind::Warning,
            ));
        }
        if project.source_missing {
            lines.push(line(
                format!("  ! {}", app.t("source project directory is missing")),
                ConfirmLineKind::Warning,
            ));
        }
        if let Some(path) = &project.branch_in_use {
            lines.push(line(
                format!(
                    "  ! {}",
                    app.tr("branch is checked out in {path}", &[("path", path)])
                ),
                ConfirmLineKind::Warning,
            ));
        }
    }
    let blockers = localized_blockers(app, plan, confirm);
    if !blockers.is_empty() {
        lines.push(line("", ConfirmLineKind::Muted));
        for blocker in blockers {
            lines.push(line(format!("! {blocker}"), ConfirmLineKind::Warning));
        }
    }
}

fn localized_blockers(app: &App, plan: &RemovalPlan, confirm: &ConfirmOverlay) -> Vec<String> {
    let mut blockers = Vec::new();
    for project in &plan.projects {
        if project.present && project.changes > 0 && !confirm.force {
            let count = project.changes.to_string();
            blockers.push(app.tr(
                "{project} has {count} uncommitted change(s); turn on f to force removal",
                &[("project", &project.name), ("count", &count)],
            ));
        }
        if confirm.keep_branches {
            continue;
        }
        if project.source_missing {
            blockers.push(app.tr(
                "cannot delete branch {branch} in {project}: project directory {source} is missing; keep branches",
                &[
                    ("branch", &plan.branch),
                    ("project", &project.name),
                    ("source", &crate::util::display_path(std::path::Path::new(&project.source))),
                ],
            ));
            continue;
        }
        if let Some(path) = &project.branch_in_use {
            blockers.push(app.tr(
                "branch {branch} is checked out in {path}; remove that worktree first",
                &[("branch", &plan.branch), ("path", path)],
            ));
        }
        if project.delete_branch.is_none() || confirm.force_branch {
            continue;
        }
        if project.unpushed > 0 {
            let count = project.unpushed.to_string();
            blockers.push(app.tr(
                "{project} has {count} unpushed commit(s) on branch {branch}; keep branches or turn on x",
                &[
                    ("project", &project.name),
                    ("count", &count),
                    ("branch", &plan.branch),
                ],
            ));
        }
        match project.unmerged {
            Some(0) => {}
            Some(count) => {
                let count = count.to_string();
                let base = project.base.as_deref().unwrap_or("-");
                blockers.push(app.tr(
                    "{project} has {count} commit(s) not merged into base {base}; keep branches or turn on x",
                    &[
                        ("project", &project.name),
                        ("count", &count),
                        ("base", base),
                    ],
                ));
            }
            None => blockers.push(app.tr(
                "{project} has commits on branch {branch} that cannot be compared with a base branch; keep branches or turn on x",
                &[("project", &project.name), ("branch", &plan.branch)],
            )),
        }
    }
    blockers
}

#[allow(clippy::too_many_arguments)]
fn render_toggle(
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    rect: Rect,
    key: &str,
    label: &str,
    value: bool,
    action: HitAction,
    theme: &Theme,
) {
    widgets::put(
        buf,
        rect.x + 1,
        rect.y,
        rect.width.saturating_sub(1),
        if value { "●" } else { "○" },
        Style::new()
            .fg(if value { theme.accent } else { theme.overlay0 })
            .bg(theme.panel_bg),
    );
    widgets::put(
        buf,
        rect.x + 3,
        rect.y,
        rect.width.saturating_sub(3),
        &format!("{key}  {label}"),
        Style::new().fg(theme.subtext0).bg(theme.panel_bg),
    );
    hits.push(Hit::new(rect, action));
}

fn line(text: impl Into<String>, kind: ConfirmLineKind) -> ConfirmLine {
    ConfirmLine {
        text: text.into(),
        kind,
    }
}
