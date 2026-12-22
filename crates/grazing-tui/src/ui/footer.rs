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
            hint("type", app.t("Filter"), None),
            hint("↑↓", app.t("Move"), None),
            hint("↵", app.t("Apply"), None),
            hint("esc", app.t("Clear"), None),
        ];
    }
    match app.focus {
        Focus::Sidebar => {
            let mut hints = vec![
                hint("j/k", app.t("Workspace"), None),
                hint("↵", app.t("Main"), None),
                hint("/", app.t("Filter"), None),
                hint("n", app.t("New"), Some(Command::NewWorkspace)),
            ];
            if app.multiple_groups() {
                hints.insert(1, hint("h/l", app.t("Fold"), None));
            }
            hints
        }
        Focus::Main => match app.view {
            View::Overview => {
                let mut hints = vec![
                    hint("j/k", app.t("Project"), None),
                    hint("↵", app.t("Menu"), None),
                    hint("d", app.t("Changes"), Some(Command::OpenChanges(None))),
                    hint("x", app.t("Run"), Some(Command::Run)),
                    hint("F", app.t("Fetch"), Some(Command::Fetch)),
                ];
                if app.selected_runtime().is_some() {
                    hints.push(hint("R", app.t("Runtime"), Some(Command::RuntimeRun)));
                    hints.push(hint("v", app.t("Log"), Some(Command::RuntimeLog)));
                }
                hints
            }
            View::Changes if app.changes.patch_focus => {
                let mut hints = vec![hint("j/k", app.t("Scroll"), None)];
                if app.changes.wrap {
                    hints.push(hint("W", app.t("No wrap"), None));
                } else {
                    hints.push(hint("h/l", app.t("Pan"), None));
                    hints.push(hint("W", app.t("Wrap"), None));
                }
                if app.changes.fullscreen {
                    hints.push(hint("esc", app.t("Exit full"), None));
                } else {
                    hints.push(hint("esc", app.t("Files"), None));
                    hints.push(hint("f", app.t("Full"), None));
                }
                hints
            }
            View::Changes => {
                let mut hints = vec![
                    hint("j/k", app.t("Row"), None),
                    hint("h/l", app.t("Fold"), None),
                    hint("↵", app.t("Open"), None),
                    hint("w/S/b", app.t("Mode"), None),
                ];
                hints.push(if app.changes.fullscreen {
                    hint("f", app.t("Exit full"), None)
                } else {
                    hint("f", app.t("Full"), None)
                });
                hints.push(hint("A", app.t("Scope"), None));
                hints
            }
            View::Activity => {
                let mut hints = vec![
                    hint("j/k", app.t("Scroll"), None),
                    hint("g/G", app.t("Ends"), None),
                ];
                if app.activity.running() {
                    hints.push(hint("e", app.t("Stop"), Some(Command::CancelJob)));
                }
                hints
            }
        },
    }
}

fn overlay_hints(app: &App, overlay: &Overlay) -> Vec<Hint> {
    match overlay {
        Overlay::Help(_) => vec![
            hint("j/k", app.t("Scroll"), None),
            hint("esc", app.t("Close"), None),
        ],
        Overlay::Palette(_) => vec![
            hint("type", app.t("Filter"), None),
            hint("↑↓", app.t("Select"), None),
            hint("↵", app.t("Run"), None),
            hint("esc", app.t("Close"), None),
        ],
        Overlay::Context(_) => vec![
            hint("↑↓", app.t("Move"), None),
            hint("↵", app.t("Run"), None),
            hint("esc", app.t("Close"), None),
        ],
        Overlay::Picker(_) => vec![
            hint("type", app.t("Filter"), None),
            hint("↑↓", app.t("Move"), None),
            hint("↵", app.t("Choose"), None),
            hint("esc", app.t("Back"), None),
        ],
        Overlay::Input(input) => vec![
            hint("↵", app.t(input.action.primary()), None),
            hint("↑↓", app.t("History"), None),
            hint("esc", app.t("Cancel"), None),
        ],
        Overlay::Confirm(confirm) => {
            let mut hints = vec![
                hint("↵", app.t("Confirm"), None),
                hint("esc", app.t("Cancel"), None),
            ];
            if confirm.toggles {
                hints.push(hint("f", app.t("Force"), None));
                hints.push(hint("b", app.t("Branches"), None));
                hints.push(hint("x", app.t("Force branch"), None));
            }
            if confirm.action.removal() {
                hints.insert(0, hint("j/k", app.t("Scroll"), None));
            }
            hints
        }
        Overlay::Theme(_) => vec![
            hint("j/k", app.t("Preview"), None),
            hint("↵", app.t("Apply"), None),
            hint("esc", app.t("Cancel"), None),
        ],
        Overlay::Settings(_) => vec![
            hint("j/k", app.t("Move"), None),
            hint("↵", app.t("Change"), None),
            hint("esc", app.t("Close"), None),
        ],
        Overlay::AgentTools(state) => match state.step {
            AgentStep::Tools => vec![
                hint("↑↓", app.t("Move"), None),
                hint("↵", app.t("Choose"), None),
                hint("esc", app.t("Skip"), None),
            ],
            AgentStep::Name => vec![
                hint("type", app.t("Name"), None),
                hint("↵", app.t("Attach"), None),
                hint("esc", app.t("Back"), None),
            ],
        },
        Overlay::Runtime(_) => vec![
            hint("j/k", app.t("Scroll"), None),
            hint("g/G", app.t("Ends"), None),
            hint("esc", app.t("Close"), None),
        ],
        Overlay::RuntimeParams(_) => vec![
            hint("tab", app.t("Fields"), None),
            hint("↵", app.t("Switch"), None),
            hint("esc", app.t("Cancel"), None),
        ],
        Overlay::Build(state) => match state.step {
            BuildStep::Projects if state.dir_focus => vec![
                hint("↵", app.t("Scan"), None),
                hint("tab", app.t("Projects"), None),
                hint("esc", app.t("Close"), None),
            ],
            BuildStep::Projects if state.filtering => {
                vec![
                    hint("type", app.t("Filter"), None),
                    hint("esc", app.t("Clear"), None),
                ]
            }
            BuildStep::Projects => vec![
                hint("space", app.t("Select"), None),
                hint("a", app.t("All"), None),
                hint("↵", app.t("Next"), None),
                hint("tab", app.t("Directory"), None),
                hint("esc", app.t("Close"), None),
            ],
            BuildStep::Intent => vec![
                hint("↵", app.t("3 names"), None),
                hint("tab", app.t("Type a name"), None),
                hint("esc", app.t("Back"), None),
            ],
            BuildStep::Name if state.name.manual_mode => vec![
                hint("↵", app.t("Confirm"), None),
                hint("tab", app.t("Suggestions"), None),
                hint("esc", app.t("Back"), None),
            ],
            BuildStep::Name if state.name.loading => {
                vec![
                    hint("tab", app.t("Type a name"), None),
                    hint("esc", app.t("Back"), None),
                ]
            }
            BuildStep::Name => vec![
                hint("↵", app.t("Use"), None),
                hint("r", app.t("Regenerate"), None),
                hint("tab", app.t("Type a name"), None),
                hint("esc", app.t("Back"), None),
            ],
            BuildStep::Bases => vec![
                hint("↵", app.t("Base"), None),
                hint("c", app.t("Preview"), None),
                hint("esc", app.t("Back"), None),
            ],
            BuildStep::Preview => vec![
                hint("↑↓", app.t("Scroll"), None),
                hint("↵", app.t("Confirm"), None),
                hint("esc", app.t("Back"), None),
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
    let mut right = area.right().saturating_sub(design::PAGE_PAD);
    let global = [
        ("?", app.t("Keys"), Command::Help),
        ("^p", app.t("Command"), Command::Palette),
        ("t", app.t("Theme"), Command::Theme),
        ("s", app.t("Settings"), Command::Settings),
        ("q", app.t("Quit"), Command::Quit),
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
    let limit = right.saturating_sub(design::INLINE_GAP);
    let mut x = area.x + design::PAGE_PAD;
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
