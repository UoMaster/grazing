use super::{LineKind, RuntimeLine};
use crate::app::App;
use crate::hit::{Hit, HitAction, ScrollArea};
use crate::overlay::RuntimeOverlay;
use crate::theme::Theme;
use crate::ui::design::{self, ModalWidth};
use crate::ui::modal::{self, Modal, Tone};
use crate::ui::overlay::confirm::wrap_text;
use crate::ui::widgets;
use grazing_schema::{RuntimeLogLine, RuntimePhase, RuntimeProjectStatus};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

const LOG_VIEW_LIMIT: usize = 1000;

pub fn render_overlay(app: &App, overlay: &RuntimeOverlay, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let theme = app.theme;
    let area = buf.area;
    let raw = build_lines(app);
    let content_width = ModalWidth::Wide
        .width(area)
        .saturating_sub(2 + design::MODAL_PAD_X * 2) as usize;
    let mut lines = Vec::with_capacity(raw.len());
    for line in raw {
        if matches!(line.kind, LineKind::LogOut | LineKind::LogErr) || content_width < 8 {
            lines.push(line);
        } else {
            for text in wrap_text(&line.text, content_width) {
                lines.push(RuntimeLine {
                    text,
                    kind: line.kind,
                });
            }
        }
    }
    let height = design::runtime_overlay_height(area, lines.len());
    let reference = app
        .selected_details()
        .map(|details| details.reference.clone())
        .unwrap_or_else(|| app.t("Runtime").to_string());
    let title = app.tr("Runtime · {reference}", &[("reference", &reference)]);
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
    let body = modal.body;
    hits.push(Hit::new(body, HitAction::Scroll(ScrollArea::Runtime)));
    let view = body.height as usize;
    let max_scroll = lines.len().saturating_sub(view);
    let wanted = if overlay.follow {
        0
    } else {
        overlay.scroll_from_bottom.min(max_scroll)
    };
    let end = lines.len().saturating_sub(wanted);
    let start = end.saturating_sub(view);
    for (row, line) in lines[start..end].iter().enumerate() {
        let y = body.y + row as u16;
        if y >= body.bottom() {
            break;
        }
        let style = line_style(line.kind, &theme);
        widgets::put(buf, body.x, y, body.width, &line.text, style);
    }
    if max_scroll > 0 {
        widgets::scrollbar(
            buf,
            Rect::new(body.right().saturating_sub(1), body.y, 1, body.height),
            wanted,
            max_scroll,
            &theme,
        );
    }
    modal::hints(
        buf,
        modal.footer,
        &[
            ("j/k", app.t("Scroll")),
            ("g/G", app.t("Ends")),
            ("esc", app.t("Close")),
        ],
        &theme,
    );
}

fn line_style(kind: LineKind, theme: &Theme) -> Style {
    let bg = theme.panel();
    match kind {
        LineKind::Section => Style::new()
            .fg(theme.accent_color())
            .bg(bg)
            .add_modifier(ratatui::style::Modifier::BOLD),
        LineKind::Text => Style::new().fg(theme.text_primary()).bg(bg),
        LineKind::Muted => Style::new().fg(theme.text_muted()).bg(bg),
        LineKind::Accent => Style::new().fg(theme.accent_color()).bg(bg),
        LineKind::Success => Style::new().fg(theme.success()).bg(bg),
        LineKind::Warning => Style::new().fg(theme.warning()).bg(bg),
        LineKind::Danger => Style::new().fg(theme.danger()).bg(bg),
        LineKind::LogOut => Style::new().fg(theme.text_secondary()).bg(bg),
        LineKind::LogErr => Style::new().fg(theme.warning()).bg(bg),
    }
}

fn build_lines(app: &App) -> Vec<RuntimeLine> {
    let mut lines = Vec::new();
    if !app.runtime_loaded {
        if app.runtime_loading {
            lines.push(RuntimeLine::new(
                format!("{} {}", app.spinner(), app.t("Loading runtime…")),
                LineKind::Muted,
            ));
        } else if let Some(error) = &app.runtime_error {
            lines.push(RuntimeLine::new(format!("! {error}"), LineKind::Danger));
        } else {
            lines.push(RuntimeLine::new(app.t("Loading runtime…"), LineKind::Muted));
        }
        return lines;
    }
    let Some(runtime) = app.selected_runtime() else {
        let source = app
            .selected_details()
            .map(|details| details.source.clone())
            .unwrap_or_default();
        lines.push(RuntimeLine::new(
            app.tr(
                "! Not configured · add .grazing/runtime.toml to {source}",
                &[("source", &source)],
            ),
            LineKind::Warning,
        ));
        return lines;
    };
    if !runtime.configured {
        match &runtime.config_error {
            Some(error) => lines.push(RuntimeLine::new(
                format!(
                    "! {}",
                    app.tr("Invalid runtime config · {error}", &[("error", error)])
                ),
                LineKind::Danger,
            )),
            None => lines.push(RuntimeLine::new(
                app.tr(
                    "! Not configured · add .grazing/runtime.toml to {source}",
                    &[("source", &runtime.source)],
                ),
                LineKind::Warning,
            )),
        }
        return lines;
    }
    lines.push(RuntimeLine::new(app.t("Status"), LineKind::Section));
    lines.push(RuntimeLine::new(
        phase_line(app, runtime),
        phase_kind(runtime.phase),
    ));
    if let Some(active) = &runtime.active {
        lines.push(RuntimeLine::new(
            app.tr("Active {reference}", &[("reference", &active.reference)]),
            LineKind::Text,
        ));
    } else if let Some(pending) = &runtime.pending {
        lines.push(RuntimeLine::new(
            app.tr(
                "Switching to {reference}",
                &[("reference", &pending.reference)],
            ),
            LineKind::Accent,
        ));
    } else {
        lines.push(RuntimeLine::new(
            app.tr("Active {reference}", &[("reference", "-")]),
            LineKind::Muted,
        ));
    }
    if let Some(params) = params_text(app, runtime) {
        lines.push(RuntimeLine::new(
            app.tr("Params {params}", &[("params", &params)]),
            LineKind::Muted,
        ));
    }
    if let Some(verify) = &runtime.verify {
        if verify.ok {
            lines.push(RuntimeLine::new(app.t("Verify passed"), LineKind::Success));
        } else {
            let error = verify
                .error
                .clone()
                .unwrap_or_else(|| app.t("Verify failed").to_string());
            lines.push(RuntimeLine::new(
                app.tr("Verify failed · {error}", &[("error", &error)]),
                LineKind::Danger,
            ));
        }
    }
    if let Some(error) = &runtime.last_error {
        lines.push(RuntimeLine::new(
            app.tr("! {error}", &[("error", error)]),
            LineKind::Danger,
        ));
    }
    lines.push(RuntimeLine::new(app.t("Services"), LineKind::Section));
    if runtime.services.is_empty() {
        lines.push(RuntimeLine::new(
            app.t("No services declared"),
            LineKind::Muted,
        ));
    } else {
        for service in &runtime.services {
            let (marker, detail, kind) = match service.healthy {
                Some(true) => {
                    let detail = match service.latency_ms {
                        Some(latency) => format!("{} · {latency}ms", app.t("healthy")),
                        None => app.t("healthy").to_string(),
                    };
                    ("●", detail, LineKind::Success)
                }
                Some(false) => {
                    let detail = service
                        .error
                        .clone()
                        .or_else(|| service.status_code.map(|code| format!("HTTP {code}")))
                        .unwrap_or_else(|| app.t("unhealthy").to_string());
                    ("✕", detail, LineKind::Danger)
                }
                None => ("○", app.t("not checked").to_string(), LineKind::Muted),
            };
            lines.push(RuntimeLine::new(
                format!("{marker} {} · {} · {detail}", service.name, service.url),
                kind,
            ));
        }
    }
    lines.push(RuntimeLine::new(app.t("Log"), LineKind::Section));
    let logs = app.runtime_logs.get(&runtime.source);
    if app.runtime_log_loading.contains(&runtime.source)
        && logs.is_none_or(|lines| lines.is_empty())
    {
        lines.push(RuntimeLine::new(
            format!("{} {}", app.spinner(), app.t("Loading log…")),
            LineKind::Muted,
        ));
    } else if logs.is_none_or(|lines| lines.is_empty()) {
        lines.push(RuntimeLine::new(app.t("No log lines yet"), LineKind::Muted));
    } else if let Some(logs) = logs {
        let start = logs.len().saturating_sub(LOG_VIEW_LIMIT);
        for line in &logs[start..] {
            push_log_line(&mut lines, line);
        }
    }
    lines
}

fn phase_line(app: &App, runtime: &RuntimeProjectStatus) -> String {
    match runtime.phase {
        RuntimePhase::Unconfigured => app.t("Not configured").to_string(),
        RuntimePhase::Stopped => app.t("Stopped").to_string(),
        RuntimePhase::Switching => {
            let reference = runtime
                .pending
                .as_ref()
                .map(|pending| pending.reference.as_str())
                .unwrap_or("-");
            app.tr("Switching to {reference}", &[("reference", reference)])
        }
        RuntimePhase::Stopping => {
            let reference = runtime
                .active
                .as_ref()
                .map(|active| active.reference.as_str())
                .unwrap_or("-");
            app.tr("Stopping {reference}", &[("reference", reference)])
        }
        RuntimePhase::Running => app.t("Running").to_string(),
        RuntimePhase::Degraded => app.t("Degraded").to_string(),
        RuntimePhase::Failed => app.t("Failed").to_string(),
    }
}

fn phase_kind(phase: RuntimePhase) -> LineKind {
    match phase {
        RuntimePhase::Unconfigured | RuntimePhase::Stopped => LineKind::Muted,
        RuntimePhase::Switching | RuntimePhase::Stopping => LineKind::Accent,
        RuntimePhase::Running => LineKind::Success,
        RuntimePhase::Degraded => LineKind::Warning,
        RuntimePhase::Failed => LineKind::Danger,
    }
}

fn params_text(app: &App, runtime: &RuntimeProjectStatus) -> Option<String> {
    if runtime.params.is_empty() {
        return None;
    }
    let values = runtime
        .active
        .as_ref()
        .map(|active| active.params.clone())
        .or_else(|| {
            app.selected
                .as_deref()
                .and_then(|id| app.runtime_workspace_params(runtime, id))
                .map(|workspace| workspace.params.clone())
        });
    let values = values.unwrap_or_default();
    let parts: Vec<String> = runtime
        .params
        .iter()
        .map(|param| {
            let value = values
                .get(&param.name)
                .cloned()
                .unwrap_or_else(|| param.default_value().to_string());
            format!("{}={value}", param.name)
        })
        .collect();
    Some(parts.join(" · "))
}

fn push_log_line(lines: &mut Vec<RuntimeLine>, line: &RuntimeLogLine) {
    let kind = match line.stream.as_str() {
        "stderr" => LineKind::LogErr,
        "stdout" => LineKind::LogOut,
        _ => {
            if line.text.starts_with('✓') {
                LineKind::Success
            } else if line.text.starts_with('✕') || line.text.starts_with('!') {
                LineKind::Danger
            } else if line.text.starts_with('↺') {
                LineKind::Warning
            } else if line.text.starts_with('▸') {
                LineKind::Accent
            } else {
                LineKind::Muted
            }
        }
    };
    lines.push(RuntimeLine::new(line.text.clone(), kind));
}
