use super::*;

pub(super) fn diff_notice(app: &App) -> Option<String> {
    let snapshot = app.changes.snapshot.as_ref()?;
    let mut parts = Vec::new();
    match app.changes.mode {
        DiffMode::Working => {
            if snapshot.staged > 0 {
                let count = snapshot.staged.to_string();
                if snapshot.staged == 1 {
                    parts
                        .push(app.tr("1 staged change not shown · S Staged", &[("count", &count)]));
                } else {
                    parts.push(app.tr(
                        "{count} staged changes not shown · S Staged",
                        &[("count", &count)],
                    ));
                }
            }
        }
        DiffMode::Base => {
            if !snapshot.bases.is_empty() {
                let mut labels = Vec::new();
                for item in &snapshot.bases {
                    let resolved = &item.resolved;
                    let mut label = resolved.recorded.clone();
                    if let Some(name) = &resolved.ref_name
                        && name != &resolved.recorded
                    {
                        label.push('→');
                        label.push_str(name);
                    }
                    let short = &resolved.merge_base[..resolved.merge_base.len().min(12)];
                    label.push('@');
                    label.push_str(short);
                    if !labels.contains(&label) {
                        labels.push(label);
                    }
                }
                let mut base = labels.join(" · ");
                if let Some(warning) = snapshot
                    .bases
                    .iter()
                    .find_map(|item| item.resolved.warning.as_deref())
                {
                    base.push_str(" · ");
                    base.push_str(warning);
                }
                parts.push(app.tr("base {base}", &[("base", &base)]));
            }
        }
        DiffMode::Staged => {}
    }
    if snapshot.untracked_truncated {
        let count = snapshot.untracked.to_string();
        parts.push(app.tr(
            "{count} untracked files total · list truncated",
            &[("count", &count)],
        ));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" · "))
    }
}

pub(super) fn render_header(
    app: &mut App,
    area: Rect,
    buf: &mut Buffer,
    hits: &mut Vec<Hit>,
    notice: Option<&str>,
    theme: &Theme,
) {
    let page_x = area.x + design::PAGE_PAD;
    let page_width = area.width.saturating_sub(design::PAGE_PAD * 2);
    let inner_right = area.right().saturating_sub(design::PAGE_PAD);
    let mut x = page_x;
    for mode in [DiffMode::Working, DiffMode::Staged, DiffMode::Base] {
        let label = app.t(match mode {
            DiffMode::Working => "Working",
            DiffMode::Staged => "Staged",
            DiffMode::Base => "Base",
        });
        let width = console::measure_text_width(label) as u16 + design::BUTTON_PAD * 2;
        if width < 4 || x + width > inner_right {
            break;
        }
        let rect = Rect::new(x, area.y, width, 1);
        let active = app.changes.mode == mode;
        let style = if active {
            theme.mode_active()
        } else {
            theme.mode_idle()
        };
        if active {
            widgets::fill(buf, rect, style);
        }
        widgets::put(
            buf,
            rect.x + design::BUTTON_PAD,
            rect.y,
            width.saturating_sub(design::BUTTON_PAD * 2),
            label,
            style,
        );
        hits.push(Hit::new(
            rect,
            HitAction::Footer(Command::SetDiffMode(mode)),
        ));
        x = rect.right();
    }
    let mode_end = x;
    let full_label = app.t(if app.changes.fullscreen {
        "Exit full"
    } else {
        "Full"
    });
    let full_text_width = 2 + console::measure_text_width(full_label) as u16;
    let full_fits = mode_end + design::INLINE_GAP + full_text_width + 2 <= inner_right + 1;
    let full_text_x = inner_right.saturating_sub(full_text_width);
    let mut info_end = inner_right;
    if full_fits {
        let rect = Rect::new(
            full_text_x.saturating_sub(1).max(area.x),
            area.y,
            full_text_width + 2,
            1,
        );
        widgets::put(
            buf,
            full_text_x,
            area.y,
            1,
            "f",
            Style::new()
                .fg(theme.accent_color())
                .bg(theme.page())
                .add_modifier(Modifier::BOLD),
        );
        widgets::put(
            buf,
            full_text_x + 2,
            area.y,
            full_text_width.saturating_sub(2),
            full_label,
            Style::new().fg(theme.text_muted()).bg(theme.page()),
        );
        hits.push(Hit::new(rect, HitAction::ToggleFullscreen));
        info_end = full_text_x.saturating_sub(design::INLINE_GAP);
    }
    let (files, additions, deletions) = app.changes.totals();
    let stats = stats_text(app, files, additions, deletions);
    let age = app.diff_updated_ago();
    let age = lower_first_age(&age);
    let diff_age = app.tr("Diff {age}", &[("age", &age)]);
    let scope = app
        .changes
        .project
        .clone()
        .unwrap_or_else(|| app.t("All projects").to_string());
    let full_info = format!("{diff_age} · {stats} · {scope}");
    let compact_info = format!("{diff_age} · {stats}");
    let budget = info_end.saturating_sub(mode_end + design::INLINE_GAP) as usize;
    let info = if console::measure_text_width(&full_info) <= budget {
        Some(full_info)
    } else if console::measure_text_width(&compact_info) <= budget {
        Some(compact_info)
    } else if console::measure_text_width(&stats) <= budget {
        Some(stats)
    } else {
        None
    };
    if let Some(info) = info {
        widgets::put_right(
            buf,
            Rect::new(page_x, area.y, info_end.saturating_sub(page_x), 1),
            area.y,
            &info,
            Style::new().fg(theme.text_muted()).bg(theme.page()),
        );
    }
    if let Some(notice) = notice {
        let text = format!("! {notice}");
        widgets::put(
            buf,
            page_x,
            area.y + 1,
            page_width,
            &text,
            Style::new().fg(theme.warning()).bg(theme.page()),
        );
    }
    let rule_y = area.bottom().saturating_sub(1);
    widgets::hline(
        buf,
        Rect::new(page_x, rule_y, page_width, 1),
        rule_y,
        Style::new().fg(theme.divider()).bg(theme.page()),
    );
}

pub(super) fn stats_text(app: &App, files: usize, additions: usize, deletions: usize) -> String {
    let additions = additions.to_string();
    let deletions = deletions.to_string();
    if files == 1 {
        app.tr(
            "1 file +{additions} −{deletions}",
            &[("additions", &additions), ("deletions", &deletions)],
        )
    } else {
        let files = files.to_string();
        app.tr(
            "{files} files +{additions} −{deletions}",
            &[
                ("files", &files),
                ("additions", &additions),
                ("deletions", &deletions),
            ],
        )
    }
}
