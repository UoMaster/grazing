use crate::app::{App, Command};
use crate::hit::{Hit, HitAction};
use crate::ui::design;
use crate::ui::widgets;
use grazing_schema::{RuntimePhase, RuntimeProjectStatus};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LineKind {
    Section,
    Text,
    Muted,
    Accent,
    Success,
    Warning,
    Danger,
    LogOut,
    LogErr,
}

pub(super) struct RuntimeLine {
    pub(super) text: String,
    pub(super) kind: LineKind,
}

impl RuntimeLine {
    pub(super) fn new(text: impl Into<String>, kind: LineKind) -> Self {
        Self {
            text: text.into(),
            kind,
        }
    }
}

pub fn render_overview_strip(app: &App, area: Rect, buf: &mut Buffer, hits: &mut Vec<Hit>) {
    let Some(runtime) = app.selected_runtime() else {
        return;
    };
    let (text, style) = overview_line(app, runtime);
    let page_x = area.x + design::PAGE_PAD;
    let page_width = area.width.saturating_sub(design::PAGE_PAD * 2);
    widgets::put(buf, page_x, area.y, page_width, &text, style);
    if page_width >= 4 {
        hits.push(Hit::new(
            Rect::new(page_x, area.y, page_width, 1),
            HitAction::Footer(Command::RuntimeLog),
        ));
    }
}

fn overview_line(app: &App, runtime: &RuntimeProjectStatus) -> (String, Style) {
    let theme = app.theme;
    let page = theme.page();
    if !runtime.configured {
        return match &runtime.config_error {
            Some(error) => (
                app.tr("! Invalid runtime config · {error}", &[("error", error)]),
                Style::new().fg(theme.danger()).bg(page),
            ),
            None => (
                app.t("○ Not configured · add .grazing/runtime.toml")
                    .to_string(),
                Style::new().fg(theme.text_muted()).bg(page),
            ),
        };
    }
    let active = runtime
        .active
        .as_ref()
        .map(|active| active.reference.as_str())
        .unwrap_or("-");
    match runtime.phase {
        RuntimePhase::Unconfigured => (
            app.t("○ Not configured · add .grazing/runtime.toml")
                .to_string(),
            Style::new().fg(theme.text_muted()).bg(page),
        ),
        RuntimePhase::Stopped => (
            match runtime.active.as_ref() {
                Some(active) => {
                    app.tr("○ Stopped {reference}", &[("reference", &active.reference)])
                }
                None => app.t("○ Stopped").to_string(),
            },
            Style::new().fg(theme.text_muted()).bg(page),
        ),
        RuntimePhase::Switching => {
            let reference = runtime
                .pending
                .as_ref()
                .map(|pending| pending.reference.as_str())
                .unwrap_or("-");
            (
                app.tr("● Switching to {reference}", &[("reference", reference)]),
                Style::new().fg(theme.accent_color()).bg(page),
            )
        }
        RuntimePhase::Stopping => (
            match runtime.active.as_ref() {
                Some(active) => app.tr(
                    "● Stopping {reference}",
                    &[("reference", &active.reference)],
                ),
                None => format!("● {}", app.t("Stopping")),
            },
            Style::new().fg(theme.accent_color()).bg(page),
        ),
        RuntimePhase::Running => {
            let mut text = app.tr("● Running {reference}", &[("reference", active)]);
            if let Some(summary) = service_summary(app, runtime) {
                text.push_str(" · ");
                text.push_str(&summary);
            }
            (text, Style::new().fg(theme.success()).bg(page))
        }
        RuntimePhase::Degraded => {
            let mut text = app.tr("! Degraded {reference}", &[("reference", active)]);
            if let Some(detail) =
                service_summary(app, runtime).or_else(|| runtime.last_error.clone())
            {
                text.push_str(" · ");
                text.push_str(&detail);
            }
            (text, Style::new().fg(theme.warning()).bg(page))
        }
        RuntimePhase::Failed => {
            let error = runtime
                .last_error
                .clone()
                .unwrap_or_else(|| app.t("Failed").to_string());
            let active = runtime
                .active
                .as_ref()
                .map(|active| active.reference.as_str());
            let text = match active {
                Some(reference) => app.tr(
                    "✕ Failed {reference} · {error}",
                    &[("reference", reference), ("error", &error)],
                ),
                None => app.tr("✕ Failed · {error}", &[("error", &error)]),
            };
            (text, Style::new().fg(theme.danger()).bg(page))
        }
    }
}

fn service_summary(app: &App, runtime: &RuntimeProjectStatus) -> Option<String> {
    if runtime.services.is_empty() {
        return None;
    }
    let total = runtime.services.len();
    let healthy = runtime
        .services
        .iter()
        .filter(|service| service.healthy == Some(true))
        .count();
    let healthy = healthy.to_string();
    let total = total.to_string();
    Some(app.tr(
        "{healthy}/{total} services healthy",
        &[("healthy", &healthy), ("total", &total)],
    ))
}

mod chrome;
mod overlay;
mod params;

pub(crate) use chrome::{badge_style, render_chrome, sidebar_badge};
pub(crate) use overlay::render_overlay;
pub(crate) use params::render_params;
