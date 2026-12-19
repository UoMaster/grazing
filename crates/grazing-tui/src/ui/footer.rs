use crate::app::{App, Command, Focus, View};
use crate::build::BuildStep;
use crate::hit::{Hit, HitAction};
use crate::overlay::{AgentStep, Overlay};
use crate::theme::Theme;
use crate::ui::design;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

pub struct Hint {
    pub key: &'static str,
    pub label: String,
    pub command: Option<Command>,
}

pub fn hints(app: &App) -> Vec<Hint> {
    if let Some(overlay) = app.overlays.last() {
        return overlay_hints(app, overlay);
    }
    if app.filter_active {
        return vec![
            hint("type", app.t("filter"), None),
            hint("↑↓", app.t("move"), None),
            hint("↵", app.t("apply"), None),
            hint("esc", app.t("clear"), None),
        ];
    }
    match app.focus {
        Focus::Sidebar => {
            let mut hints = vec![
                hint("j/k", app.t("workspace"), None),
                hint("↵", app.t("main"), None),
                hint("/", app.t("filter"), None),
                hint("n", app.t("new"), Some(Command::NewWorkspace)),
            ];
            if app.multiple_groups() {
                hints.insert(1, hint("h/l", app.t("fold"), None));
            }
            hints
        }
        Focus::Main => match app.view {
            View::Overview => vec![
                hint("j/k", app.t("project"), None),
                hint("↵", app.t("menu"), None),
                hint("d", app.t("changes"), Some(Command::OpenChanges(None))),
                hint("x", app.t("run"), Some(Command::Run)),
                hint("F", app.t("fetch"), Some(Command::Fetch)),
            ],
            View::Changes if app.changes.patch_focus => {
                let mut hints = vec![hint("j/k", app.t("scroll"), None)];
                if app.changes.wrap {
                    hints.push(hint("W", app.t("nowrap"), None));
                } else {
                    hints.push(hint("h/l", app.t("pan"), None));
                    hints.push(hint("W", app.t("wrap"), None));
                }
                if app.changes.fullscreen {
                    hints.push(hint("esc", app.t("exit full"), None));
                } else {
                    hints.push(hint("esc", app.t("files"), None));
                    hints.push(hint("f", app.t("full"), None));
                }
                hints
            }
            View::Changes => {
                let mut hints = vec![
                    hint("j/k", app.t("row"), None),
                    hint("h/l", app.t("fold"), None),
                    hint("↵", app.t("open"), None),
                    hint("w/S/b", app.t("mode"), None),
                ];
                hints.push(if app.changes.fullscreen {
                    hint("f", app.t("exit full"), None)
                } else {
                    hint("f", app.t("full"), None)
                });
                hints.push(hint("A", app.t("scope"), None));
                hints
            }
            View::Activity => {
                let mut hints = vec![
                    hint("j/k", app.t("scroll"), None),
                    hint("g/G", app.t("ends"), None),
                ];
                if app.activity.running() {
                    hints.push(hint("e", app.t("stop"), Some(Command::CancelJob)));
                }
                hints
            }
        },
    }
}

fn overlay_hints(app: &App, overlay: &Overlay) -> Vec<Hint> {
    match overlay {
        Overlay::Help(_) => vec![
            hint("j/k", app.t("scroll"), None),
            hint("esc", app.t("close"), None),
        ],
        Overlay::Palette(_) => vec![
            hint("type", app.t("filter"), None),
            hint("↑↓", app.t("select"), None),
            hint("↵", app.t("run"), None),
            hint("esc", app.t("close"), None),
        ],
        Overlay::Context(_) => vec![
            hint("↑↓", app.t("move"), None),
            hint("↵", app.t("run"), None),
            hint("esc", app.t("close"), None),
        ],
        Overlay::Picker(_) => vec![
            hint("type", app.t("filter"), None),
            hint("↑↓", app.t("move"), None),
            hint("↵", app.t("choose"), None),
            hint("esc", app.t("back"), None),
        ],
        Overlay::Input(input) => vec![
            hint("↵", app.t(input.action.primary()), None),
            hint("↑↓", app.t("history"), None),
            hint("esc", app.t("cancel"), None),
        ],
        Overlay::Confirm(confirm) => {
            let mut hints = vec![
                hint("↵", app.t("confirm"), None),
                hint("esc", app.t("cancel"), None),
            ];
            if confirm.toggles {
                hints.push(hint("f", app.t("force"), None));
                hints.push(hint("b", app.t("branches"), None));
                hints.push(hint("x", app.t("force branch"), None));
            }
            if confirm.action.removal() {
                hints.insert(0, hint("j/k", app.t("scroll"), None));
            }
            hints
        }
        Overlay::Theme(_) => vec![
            hint("j/k", app.t("preview"), None),
            hint("↵", app.t("apply"), None),
            hint("esc", app.t("cancel"), None),
        ],
        Overlay::Settings(_) => vec![
            hint("j/k", app.t("move"), None),
            hint("↵", app.t("change"), None),
            hint("esc", app.t("close"), None),
        ],
        Overlay::AgentTools(state) => match state.step {
            AgentStep::Tools => vec![
                hint("↑↓", app.t("move"), None),
                hint("↵", app.t("choose"), None),
                hint("esc", app.t("skip"), None),
            ],
            AgentStep::Name => vec![
                hint("type", app.t("name"), None),
                hint("↵", app.t("attach"), None),
                hint("esc", app.t("back"), None),
            ],
        },
        Overlay::Build(state) => match state.step {
            BuildStep::Projects if state.dir_focus => vec![
                hint("↵", app.t("scan"), None),
                hint("tab", app.t("projects"), None),
                hint("esc", app.t("close"), None),
            ],
            BuildStep::Projects if state.filtering => {
                vec![
                    hint("type", app.t("filter"), None),
                    hint("esc", app.t("clear"), None),
                ]
            }
            BuildStep::Projects => vec![
                hint("space", app.t("select"), None),
                hint("a", app.t("all"), None),
                hint("↵", app.t("next"), None),
                hint("tab", app.t("directory"), None),
                hint("esc", app.t("close"), None),
            ],
            BuildStep::Intent => vec![
                hint("↵", app.t("3 names"), None),
                hint("tab", app.t("type a name"), None),
                hint("esc", app.t("back"), None),
            ],
            BuildStep::Name if state.name.manual_mode => vec![
                hint("↵", app.t("confirm"), None),
                hint("tab", app.t("suggestions"), None),
                hint("esc", app.t("back"), None),
            ],
            BuildStep::Name if state.name.loading => {
                vec![
                    hint("tab", app.t("type a name"), None),
                    hint("esc", app.t("back"), None),
                ]
            }
            BuildStep::Name => vec![
                hint("↵", app.t("use"), None),
                hint("r", app.t("regenerate"), None),
                hint("tab", app.t("type a name"), None),
                hint("esc", app.t("back"), None),
            ],
            BuildStep::Bases => vec![
                hint("↵", app.t("base"), None),
                hint("c", app.t("preview"), None),
                hint("esc", app.t("back"), None),
            ],
            BuildStep::Preview => vec![
                hint("↑↓", app.t("scroll"), None),
                hint("↵", app.t("confirm"), None),
                hint("esc", app.t("back"), None),
            ],
        },
    }
}

fn hint(key: &'static str, label: impl Into<String>, command: Option<Command>) -> Hint {
    Hint {
        key,
        label: label.into(),
        command,
    }
}

pub fn render(
    buf: &mut Buffer,
    area: Rect,
    hints: &[Hint],
    hits: &mut Vec<Hit>,
    theme: Theme,
    app: &App,
) {
    widgets::fill(buf, area, Style::new().bg(theme.panel()));
    let mut right = area.right().saturating_sub(1);
    let global = [
        ("?", app.t("keys"), Command::Help),
        ("^p", app.t("command"), Command::Palette),
        ("t", app.t("theme"), Command::Theme),
        ("s", app.t("settings"), Command::Settings),
        ("q", app.t("quit"), Command::Quit),
    ];
    let mut right_edges = Vec::new();
    for (key, label, command) in global.into_iter().rev() {
        let width =
            (console::measure_text_width(key) + 1 + console::measure_text_width(label)) as u16;
        if right < area.x + width + 2 {
            break;
        }
        let start = right - width;
        right_edges.push((start, width, key, label, command));
        right = start.saturating_sub(design::INLINE_GAP);
    }
    for (start, width, key, label, command) in right_edges {
        widgets::put(
            buf,
            start,
            area.y,
            width,
            key,
            Style::new().fg(theme.accent_color()).bg(theme.panel()),
        );
        widgets::put(
            buf,
            start + console::measure_text_width(key) as u16 + 1,
            area.y,
            width,
            label,
            Style::new().fg(theme.text_muted()).bg(theme.panel()),
        );
        hits.push(Hit::new(
            Rect::new(start, area.y, width, 1),
            HitAction::Footer(command),
        ));
    }
    let limit = right.saturating_sub(1);
    let mut x = area.x + 1;
    for hint in hints {
        let width = (console::measure_text_width(hint.key)
            + 1
            + console::measure_text_width(&hint.label)) as u16;
        if x + width > limit {
            break;
        }
        widgets::put(
            buf,
            x,
            area.y,
            width,
            hint.key,
            Style::new().fg(theme.accent_color()).bg(theme.panel()),
        );
        widgets::put(
            buf,
            x + console::measure_text_width(hint.key) as u16 + 1,
            area.y,
            width,
            &hint.label,
            Style::new().fg(theme.text_muted()).bg(theme.panel()),
        );
        if let Some(command) = &hint.command {
            hits.push(Hit::new(
                Rect::new(x, area.y, width, 1),
                HitAction::Footer(command.clone()),
            ));
        }
        x += width + design::INLINE_GAP;
    }
}
