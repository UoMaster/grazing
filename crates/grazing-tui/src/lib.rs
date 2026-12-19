mod actions;
mod app;
mod branch;
mod build;
mod clipboard;
pub(crate) mod data;
mod format;
mod hit;
mod i18n;
mod input;
mod keys;
mod msg;
mod overlay;
mod select;
pub(crate) mod task;
mod text;
mod theme;
mod time;
mod tree;
mod ui;
mod update;
mod util;

use anyhow::{Context, Result};
use crossterm::cursor::{Hide, Show};
use crossterm::event::{
    DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
    EnableFocusChange, EnableMouseCapture, Event, KeyEventKind,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use std::io::{Stdout, stdout};
use std::sync::mpsc;
use std::time::Duration;

struct Screen {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl Screen {
    fn enter() -> Result<Self> {
        enable_raw_mode().context("cannot enable raw mode")?;
        let mut out = stdout();
        if let Err(error) = execute!(
            out,
            EnterAlternateScreen,
            EnableMouseCapture,
            EnableFocusChange,
            EnableBracketedPaste,
            Hide
        ) {
            let _ = disable_raw_mode();
            return Err(error).context("cannot enter the alternate screen");
        }
        let mut terminal = match Terminal::new(CrosstermBackend::new(out)) {
            Ok(terminal) => terminal,
            Err(error) => {
                let _ = disable_raw_mode();
                let _ = execute!(stdout(), LeaveAlternateScreen, Show);
                return Err(error).context("cannot create the terminal");
            }
        };
        if let Err(error) = terminal.clear() {
            let _ = disable_raw_mode();
            let _ = execute!(stdout(), LeaveAlternateScreen, Show);
            return Err(error).context("cannot clear the terminal");
        }
        Ok(Screen { terminal })
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut out = stdout();
        let _ = execute!(
            out,
            DisableBracketedPaste,
            DisableFocusChange,
            DisableMouseCapture,
            LeaveAlternateScreen,
            Show
        );
    }
}

pub fn run() -> Result<()> {
    let client = grazing_client::ensure()?;
    let snapshot = client.snapshot()?;
    let (tx, rx) = mpsc::channel();
    let mut app = app::App::new(snapshot.workspaces, tx.clone(), client.clone());
    match client.settings() {
        Ok(payload) => app.apply_settings(payload),
        Err(error) => {
            app.set_language(grazing_schema::Language::system_default());
            app.activity
                .push(app::LogKind::Error, &format!("settings: {error:#}"));
        }
    }
    let (theme_config, theme_diagnostics) = theme::load();
    app.apply_theme_config(theme_config, theme_diagnostics);
    task::spawn_events(tx, client);
    let mut screen = Screen::enter()?;
    for warning in &snapshot.warnings {
        app.activity.push(app::LogKind::Error, warning);
    }
    app.start();
    loop {
        while let Ok(message) = rx.try_recv() {
            app.handle(message);
        }
        app.tick();
        if app.quit {
            break;
        }
        if app.dirty {
            let mut hits = Vec::new();
            screen.terminal.draw(|frame| {
                hits = ui::render(&mut app, frame);
            })?;
            app.hits = hits;
            app.dirty = false;
        }
        if crossterm::event::poll(Duration::from_millis(ui::design::SPINNER_INTERVAL_MS))? {
            match crossterm::event::read()? {
                Event::Key(key)
                    if matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) =>
                {
                    keys::key(&mut app, key);
                }
                Event::Mouse(mouse) => keys::mouse(&mut app, mouse),
                Event::Paste(text) => keys::paste(&mut app, text),
                Event::Resize(_, _) => {
                    app.mouse_state.reset();
                    app.dirty = true;
                }
                Event::FocusGained => {
                    app.focus_refresh();
                }
                Event::FocusLost => {
                    app.mouse = (u16::MAX, u16::MAX);
                    app.mouse_state.reset();
                    app.dirty = true;
                }
                _ => {}
            }
        }
    }
    drop(screen);
    Ok(())
}
