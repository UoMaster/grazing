use super::*;
use crate::overlay::{ConfirmAction, ConfirmLine, ConfirmLineKind, ConfirmOverlay};
use crate::ui::design;
use crate::ui::design::ModalWidth;
use crate::ui::modal::{self, ButtonKind, Modal, Tone};
use grazing_schema::RemovalPlan;

pub(super) fn render(app: &App, confirm: &ConfirmOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let lines = display_lines(app, confirm);
    let height = design::confirm_height(area, lines.len(), confirm.toggles);
    let Some(modal) = Modal::render(
        buf,
        area,
        ModalWidth::Regular,
        height,
        &confirm_title(app, confirm),
        if confirm.danger {
            Tone::Danger
        } else {
            Tone::Normal
        },
        &theme,
    ) else {
        return;
    };
    let body = modal.body;
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Confirm)));
    let view = design::confirm_body_height(modal.rect.height, confirm.toggles);
    let visible = (view as u16).min(body.height) as usize;
    let max_scroll = lines.len().saturating_sub(visible);
    let scroll = confirm.scroll.min(max_scroll);
    for (row, line) in lines.iter().skip(scroll).take(visible).enumerate() {
        let y = body.y + row as u16;
        let style = match line.kind {
            ConfirmLineKind::Text => Style::new().fg(theme.text_primary()).bg(theme.panel()),
            ConfirmLineKind::Muted => Style::new().fg(theme.text_muted()).bg(theme.panel()),
            ConfirmLineKind::Warning => Style::new().fg(theme.warning()).bg(theme.panel()),
            ConfirmLineKind::Error => Style::new().fg(theme.danger()).bg(theme.panel()),
        };
        widgets::put(buf, body.x, y, body.width, &line.text, style);
    }
    if max_scroll > 0 {
        widgets::scrollbar(
            buf,
            Rect::new(body.right(), body.y, 1, visible as u16),
            max_scroll.saturating_sub(scroll),
            max_scroll,
            &theme,
        );
    }
    if confirm.toggles && body.height >= 4 {
        let start = body.bottom().saturating_sub(3);
        render_toggle(
            buf,
            hits,
            Rect::new(body.x, start, body.width, 1),
            "b",
            app.t("keep branches"),
            confirm.keep_branches,
            false,
            HitAction::ConfirmToggleKeep,
            &theme,
        );
        render_toggle(
            buf,
            hits,
            Rect::new(body.x, start + 1, body.width, 1),
            "f",
            app.t("force dirty worktrees"),
            confirm.force,
            false,
            HitAction::ConfirmToggleForce,
            &theme,
        );
        render_toggle(
            buf,
            hits,
            Rect::new(body.x, start + 2, body.width, 1),
            "x",
            app.t("force branch delete"),
            confirm.force_branch && !confirm.keep_branches,
            confirm.keep_branches,
            HitAction::ConfirmToggleForceBranch,
            &theme,
        );
    }
    let primary_label = format!("↵ {}", app.t("confirm"));
    let cancel_label = format!("esc {}", app.t("cancel"));
    let rects = modal::button_row(
        buf,
        modal.footer.x,
        modal.footer.y,
        modal.footer.right(),
        &[
            (
                &primary_label,
                if confirm.danger {
                    ButtonKind::Danger
                } else {
                    ButtonKind::Primary
                },
            ),
            (&cancel_label, ButtonKind::Secondary),
        ],
        &theme,
    );
    if let Some(rect) = rects.first() {
        hits.push(Hit::new(*rect, HitAction::ConfirmPrimary));
    }
    if let Some(rect) = rects.get(1) {
        hits.push(Hit::new(*rect, HitAction::ConfirmCancel));
    }
}

fn confirm_title(app: &App, confirm: &ConfirmOverlay) -> String {
    match &confirm.action {
        ConfirmAction::RemoveWorkspace { .. } => app.t("remove workspace").to_string(),
        ConfirmAction::RemoveProject { project, .. } => {
            app.tr("remove {project}", &[("project", project)])
        }
        _ => confirm.title.clone(),
    }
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
    disabled: bool,
    action: HitAction,
    theme: &Theme,
) {
    let color = if disabled {
        theme.text_faint()
    } else if value {
        theme.accent_color()
    } else {
        theme.text_muted()
    };
    let label_color = if disabled {
        theme.text_faint()
    } else if value {
        theme.text_primary()
    } else {
        theme.text_secondary()
    };
    widgets::put(
        buf,
        rect.x,
        rect.y,
        2,
        if value { "●" } else { "○" },
        Style::new().fg(color).bg(theme.panel()),
    );
    widgets::put(
        buf,
        rect.x + 2,
        rect.y,
        4,
        key,
        Style::new()
            .fg(color)
            .bg(theme.panel())
            .add_modifier(Modifier::BOLD),
    );
    widgets::put(
        buf,
        rect.x + 4,
        rect.y,
        rect.width.saturating_sub(4),
        label,
        Style::new().fg(label_color).bg(theme.panel()),
    );
    hits.push(Hit::new(rect, action));
}

fn line(text: impl Into<String>, kind: ConfirmLineKind) -> ConfirmLine {
    ConfirmLine {
        text: text.into(),
        kind,
    }
}
