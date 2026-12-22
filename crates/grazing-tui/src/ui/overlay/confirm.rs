use super::*;
use crate::overlay::{ConfirmAction, ConfirmLine, ConfirmLineKind, ConfirmOverlay};
use crate::ui::design;
use crate::ui::design::ModalWidth;
use crate::ui::modal::{self, ButtonKind, Modal, Tone};
use grazing_schema::RemovalPlan;
use unicode_width::UnicodeWidthChar;

pub(super) fn render(app: &App, confirm: &ConfirmOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let lines = wrapped_lines(app, confirm, area.width);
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
    let list_height = body
        .height
        .saturating_sub(design::confirm_toggle_rows(confirm.toggles));
    let visible = view.min(list_height as usize);
    let max_scroll = lines.len().saturating_sub(view);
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
    if max_scroll > 0 && visible > 0 {
        widgets::scrollbar(
            buf,
            Rect::new(body.right(), body.y, 1, visible as u16),
            max_scroll.saturating_sub(scroll),
            max_scroll,
            &theme,
        );
    }
    if confirm.toggles && body.height >= design::confirm_toggle_rows(confirm.toggles) {
        let start = body.bottom().saturating_sub(3);
        render_toggle(
            buf,
            hits,
            Rect::new(body.x, start, body.width, 1),
            "b",
            app.t("Keep branches"),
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
            app.t("Force dirty worktrees"),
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
            app.t("Force branch delete"),
            confirm.force_branch && !confirm.keep_branches,
            confirm.keep_branches,
            HitAction::ConfirmToggleForceBranch,
            &theme,
        );
    }
    let primary_label = format!("↵ {}", app.t("Confirm"));
    let cancel_label = format!("esc {}", app.t("Cancel"));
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
        ConfirmAction::RemoveWorkspace { .. } => app.t("Remove workspace").to_string(),
        ConfirmAction::RemoveProject { project, .. } => {
            app.tr("Remove {project}", &[("project", project)])
        }
        _ => confirm.title.clone(),
    }
}

pub(crate) fn wrapped_lines(
    app: &App,
    confirm: &ConfirmOverlay,
    area_width: u16,
) -> Vec<ConfirmLine> {
    let lines = display_lines(app, confirm);
    if area_width == 0 {
        return lines;
    }
    let modal_width = design::ModalWidth::Regular.width(Rect::new(0, 0, area_width, 1));
    let content_width = modal_width.saturating_sub(2 + design::MODAL_PAD_X * 2) as usize;
    if content_width < 8 {
        return lines;
    }
    let mut out = Vec::with_capacity(lines.len());
    for line in lines {
        for text in wrap_text(&line.text, content_width) {
            out.push(ConfirmLine {
                text,
                kind: line.kind,
            });
        }
    }
    out
}

pub(crate) fn wrap_text(text: &str, width: usize) -> Vec<String> {
    if width == 0 || console::measure_text_width(text) <= width {
        return vec![text.to_string()];
    }
    let indent = " ".repeat(text.chars().take_while(|ch| *ch == ' ').count());
    let indent_width = console::measure_text_width(&indent);
    let mut out = Vec::new();
    let mut rest = text.to_string();
    let mut first = true;
    loop {
        let avail = if first {
            width
        } else {
            width.saturating_sub(indent_width)
        };
        if console::measure_text_width(&rest) <= avail {
            out.push(if first {
                rest
            } else {
                format!("{indent}{rest}")
            });
            break;
        }
        let mut used = 0usize;
        let mut end = 0usize;
        let mut last_space = None;
        for (idx, ch) in rest.char_indices() {
            let w = ch.width().unwrap_or(0);
            if used + w > avail {
                break;
            }
            used += w;
            end = idx + ch.len_utf8();
            if ch == ' ' {
                last_space = Some(idx);
            }
        }
        if end == 0 {
            end = rest
                .chars()
                .next()
                .map(|ch| ch.len_utf8())
                .unwrap_or(rest.len());
        }
        let split = last_space.filter(|idx| *idx > 0).unwrap_or(end);
        let line = rest[..split].trim_end().to_string();
        out.push(if first {
            line
        } else {
            format!("{indent}{line}")
        });
        rest = rest[split..].trim_start_matches(' ').to_string();
        if rest.is_empty() {
            break;
        }
        first = false;
    }
    out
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
            format!("{} {}", app.spinner(), app.t("Loading removal plan…")),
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
                app.t("Removal plan is not ready").to_string(),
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
        app.tr("Workspace {workspace}", &[("workspace", &plan.workspace)]),
        ConfirmLineKind::Text,
    ));
    lines.push(line(
        app.tr(
            "Path: {path}",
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
            app.t("Deletes the entire workspace directory, including non-Git files (AGENTS.md, ignored files)"),
            ConfirmLineKind::Warning,
        ));
    } else {
        lines.push(line(
            app.t("Removes the project worktree, including non-Git files in it"),
            ConfirmLineKind::Warning,
        ));
    }
    if confirm.keep_branches {
        lines.push(line(
            app.t("Branches are kept in their source projects"),
            ConfirmLineKind::Muted,
        ));
    } else {
        lines.push(line(
            app.t("Branches will be deleted from their source projects"),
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
            app.t("Keep").to_string()
        } else {
            match &project.delete_branch {
                Some(branch) => app.tr("Delete {branch}", &[("branch", branch)]),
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
                format!("  ! {}", app.t("Worktree is missing")),
                ConfirmLineKind::Warning,
            ));
        }
        if project.source_missing {
            lines.push(line(
                format!("  ! {}", app.t("Source project directory is missing")),
                ConfirmLineKind::Warning,
            ));
        }
        if let Some(path) = &project.branch_in_use {
            lines.push(line(
                format!(
                    "  ! {}",
                    app.tr("Branch is checked out in {path}", &[("path", path)])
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
                "Cannot delete branch {branch} in {project}: project directory {source} is missing; keep branches",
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
                "Branch {branch} is checked out in {path}; remove that worktree first",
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
        1,
        if value { "●" } else { "○" },
        Style::new().fg(color).bg(theme.panel()),
    );
    widgets::put(
        buf,
        rect.x + 2,
        rect.y,
        1,
        key,
        Style::new()
            .fg(if disabled {
                theme.text_faint()
            } else {
                theme.accent_color()
            })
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
