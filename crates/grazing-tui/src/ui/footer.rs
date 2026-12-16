use crate::app::{App, Command, Focus, View};
use crate::build::BuildStep;
use crate::hit::{Hit, HitAction};
use crate::overlay::{AgentStep, Overlay};
use crate::theme::Theme;
use crate::ui::widgets;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

pub struct Hint {
    pub key: &'static str,
    pub label: &'static str,
    pub command: Option<Command>,
}

pub fn hints(app: &App) -> Vec<Hint> {
    if let Some(overlay) = app.overlays.last() {
        return overlay_hints(overlay);
    }
    if app.filter_active {
        return vec![
            hint("type", "filter", None),
            hint("↑↓", "move", None),
            hint("↵", "apply", None),
            hint("esc", "clear", None),
        ];
    }
    match app.focus {
        Focus::Sidebar => {
            let mut hints = vec![
                hint("j/k", "workspace", None),
                hint("↵", "main", None),
                hint("/", "filter", None),
                hint("n", "new", Some(Command::NewWorkspace)),
            ];
            if app.multiple_groups() {
                hints.insert(1, hint("h/l", "fold", None));
            }
            hints
        }
        Focus::Main => match app.view {
            View::Overview => vec![
                hint("j/k", "project", None),
                hint("↵", "menu", None),
                hint("d", "changes", Some(Command::OpenChanges(None))),
                hint("s", "sync", Some(Command::SyncWorkspace)),
                hint("S", "ship", Some(Command::ShipWorkspace)),
                hint("x", "run", Some(Command::Run)),
            ],
            View::Changes if app.changes.patch_focus => {
                let mut hints = vec![hint("j/k", "scroll", None)];
                if app.changes.wrap {
                    hints.push(hint("W", "nowrap", None));
                } else {
                    hints.push(hint("h/l", "pan", None));
                    hints.push(hint("W", "wrap", None));
                }
                if app.changes.fullscreen {
                    hints.push(hint("esc", "exit full", None));
                } else {
                    hints.push(hint("esc", "files", None));
                    hints.push(hint("f", "full", None));
                }
                hints
            }
            View::Changes => {
                let mut hints = vec![
                    hint("j/k", "row", None),
                    hint("h/l", "fold", None),
                    hint("↵", "open", None),
                    hint("w/S/b", "mode", None),
                ];
                hints.push(if app.changes.fullscreen {
                    hint("f", "exit full", None)
                } else {
                    hint("f", "full", None)
                });
                hints.push(hint("A", "scope", None));
                hints
            }
            View::Activity => {
                let mut hints = vec![hint("j/k", "scroll", None), hint("g/G", "ends", None)];
                if app.activity.running() {
                    hints.push(hint("e", "stop", Some(Command::CancelJob)));
                }
                hints
            }
            View::Ship => vec![
                hint("j/k", "project", None),
                hint("↵", "menu", None),
                hint("S", "ship", Some(Command::ShipWorkspace)),
                hint("C", "check", Some(Command::CheckWorkspace)),
                hint("L", "land", Some(Command::LandWorkspace)),
                hint("r", "refresh", Some(Command::Refresh)),
            ],
        },
    }
}

fn overlay_hints(overlay: &Overlay) -> Vec<Hint> {
    match overlay {
        Overlay::Help(_) => vec![hint("j/k", "scroll", None), hint("esc", "close", None)],
        Overlay::Palette(_) => vec![
            hint("type", "filter", None),
            hint("↑↓", "select", None),
            hint("↵", "run", None),
            hint("esc", "close", None),
        ],
        Overlay::Context(_) => vec![
            hint("↑↓", "move", None),
            hint("↵", "run", None),
            hint("esc", "close", None),
        ],
        Overlay::Picker(_) => vec![
            hint("type", "filter", None),
            hint("↑↓", "move", None),
            hint("↵", "choose", None),
            hint("esc", "back", None),
        ],
        Overlay::Input(input) => vec![
            hint("↵", input.action.primary(), None),
            hint("↑↓", "history", None),
            hint("esc", "cancel", None),
        ],
        Overlay::Confirm(confirm) => {
            let mut hints = vec![hint("↵", "confirm", None), hint("esc", "cancel", None)];
            if confirm.toggles {
                hints.push(hint("f", "force", None));
                hints.push(hint("b", "branches", None));
            }
            if confirm.sync_toggle {
                hints.push(hint("a", "autostash", None));
            }
            hints
        }
        Overlay::Theme(_) => vec![
            hint("j/k", "preview", None),
            hint("↵", "apply", None),
            hint("esc", "cancel", None),
        ],
        Overlay::AgentTools(state) => match state.step {
            AgentStep::Tools => vec![
                hint("↑↓", "choose", None),
                hint("↵", "choose", None),
                hint("esc", "skip", None),
            ],
            AgentStep::Name => vec![
                hint("type", "name", None),
                hint("↵", "attach", None),
                hint("esc", "back", None),
            ],
        },
        Overlay::Build(state) => match state.step {
            BuildStep::Projects if state.dir_focus => vec![
                hint("↵", "scan", None),
                hint("tab", "projects", None),
                hint("esc", "close", None),
            ],
            BuildStep::Projects if state.filtering => {
                vec![hint("type", "filter", None), hint("esc", "clear", None)]
            }
            BuildStep::Projects => vec![
                hint("space", "select", None),
                hint("a", "all", None),
                hint("↵", "next", None),
                hint("tab", "directory", None),
                hint("esc", "close", None),
            ],
            BuildStep::Intent => vec![
                hint("↵", "3 names", None),
                hint("tab", "type a name", None),
                hint("esc", "back", None),
            ],
            BuildStep::Name if state.name.manual_mode => vec![
                hint("↵", "confirm", None),
                hint("tab", "suggestions", None),
                hint("esc", "back", None),
            ],
            BuildStep::Name if state.name.loading => {
                vec![hint("tab", "type a name", None), hint("esc", "back", None)]
            }
            BuildStep::Name => vec![
                hint("↵", "use", None),
                hint("r", "regenerate", None),
                hint("tab", "type a name", None),
                hint("esc", "back", None),
            ],
            BuildStep::Bases => vec![
                hint("↵", "base", None),
                hint("c", "create", None),
                hint("esc", "back", None),
            ],
        },
    }
}

fn hint(key: &'static str, label: &'static str, command: Option<Command>) -> Hint {
    Hint {
        key,
        label,
        command,
    }
}

pub fn render(buf: &mut Buffer, area: Rect, hints: &[Hint], hits: &mut Vec<Hit>, theme: Theme) {
    widgets::fill(buf, area, Style::new().bg(theme.panel_bg));
    let mut right = area.right().saturating_sub(1);
    let global = [
        ("?", "keys", Command::Help),
        ("^p", "command", Command::Palette),
        ("t", "theme", Command::Theme),
        ("q", "quit", Command::Quit),
    ];
    let mut right_edges = Vec::new();
    for (key, label, command) in global.into_iter().rev() {
        let width =
            (console::measure_text_width(key) + 1 + console::measure_text_width(label)) as u16;
        if right < area.x + width + 2 {
            break;
        }
        let start = right - width;
        right_edges.push((start, width, command));
        right = start.saturating_sub(2);
    }
    for (start, width, command) in right_edges {
        let (key, label) = match command {
            Command::Help => ("?", "keys"),
            Command::Palette => ("^p", "command"),
            Command::Theme => ("t", "theme"),
            Command::Quit => ("q", "quit"),
            _ => ("", ""),
        };
        widgets::put(
            buf,
            start,
            area.y,
            width,
            key,
            Style::new().fg(theme.accent).bg(theme.panel_bg),
        );
        widgets::put(
            buf,
            start + console::measure_text_width(key) as u16 + 1,
            area.y,
            width,
            label,
            Style::new().fg(theme.overlay1).bg(theme.panel_bg),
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
            + console::measure_text_width(hint.label)) as u16;
        if x + width > limit {
            break;
        }
        widgets::put(
            buf,
            x,
            area.y,
            width,
            hint.key,
            Style::new().fg(theme.accent).bg(theme.panel_bg),
        );
        widgets::put(
            buf,
            x + console::measure_text_width(hint.key) as u16 + 1,
            area.y,
            width,
            hint.label,
            Style::new().fg(theme.overlay1).bg(theme.panel_bg),
        );
        if let Some(command) = &hint.command {
            hits.push(Hit::new(
                Rect::new(x, area.y, width, 1),
                HitAction::Footer(command.clone()),
            ));
        }
        x += width + 2;
    }
}
