use crate::branch;
use crate::deepseek;
use crate::input::{self, TextEvent};
use crate::model;
use crate::report;
use crate::util;
use anyhow::{Context as _, Result, bail};
use console::{Key, Term, truncate_str};
use dialoguer::theme::ColorfulTheme;

pub struct Context<'a> {
    pub projects: &'a [String],
    pub avoid: &'a [String],
}

enum ManualEvent {
    Name(String),
    Toggle(String),
}

enum ChooseEvent {
    Select(usize),
    Manual,
    Regenerate,
    Cancel,
}

pub fn interactive(
    context: &Context<'_>,
    theme: &ColorfulTheme,
) -> Result<(String, Option<String>)> {
    let term = Term::stderr();
    if !term.is_term() {
        bail!(
            "cannot prompt for a branch name without a terminal; pass it as the first argument or use --describe --pick"
        );
    }
    let _guard = CursorGuard::new(&term)?;
    let provider = match model::active_provider() {
        Ok(Some(provider)) => Some(provider),
        Ok(None) => {
            report::warning("no model configured; run `grazing model login` for AI branch names");
            None
        }
        Err(error) => {
            report::warning(&format!("cannot read model config: {error:#}"));
            None
        }
    };
    let Some(provider) = provider else {
        return match manual_loop(&term, theme, "", "enter confirm · esc cancel", false)? {
            ManualEvent::Name(name) => {
                finish(&term, theme, &name)?;
                Ok((name, None))
            }
            ManualEvent::Toggle(_) => unreachable!(),
        };
    };

    let client = deepseek::Client::new(&provider);
    let mut description = String::new();
    let mut manual = String::new();
    let mut mode = "describe";
    loop {
        if mode == "describe" {
            match input::text_input(
                &term,
                theme,
                "What are you working on?",
                &description,
                "enter generate 3 names · tab type a name · esc cancel",
            )? {
                TextEvent::Submit(value) => {
                    description = value;
                    if description.is_empty() {
                        report::warning("describe the work first");
                        continue;
                    }
                    match generate(&term, theme, &client, &description, context, true) {
                        Ok(suggestions) => {
                            let name = edit_or_choose(
                                &term,
                                theme,
                                &client,
                                &description,
                                suggestions,
                                context,
                            )?;
                            return Ok((name, intent(&description)));
                        }
                        Err(error) => report::warning(&format!("{error:#}")),
                    }
                }
                TextEvent::Toggle => mode = "manual",
                TextEvent::Cancel => bail!("branch name selection cancelled"),
            }
        } else {
            match manual_loop(
                &term,
                theme,
                &manual,
                "enter confirm · tab describe with AI · esc cancel",
                true,
            )? {
                ManualEvent::Name(name) => {
                    finish(&term, theme, &name)?;
                    return Ok((name, intent(&description)));
                }
                ManualEvent::Toggle(value) => {
                    manual = value;
                    mode = "describe";
                }
            }
        }
    }
}

pub fn intent(value: &str) -> Option<String> {
    let value = value
        .chars()
        .filter(|ch| !ch.is_control() || ch.is_whitespace())
        .collect::<String>();
    let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if value.is_empty() {
        None
    } else {
        Some(value.chars().take(2000).collect())
    }
}

pub fn from_description(
    description: &str,
    pick: Option<usize>,
    context: &Context<'_>,
    theme: &ColorfulTheme,
) -> Result<String> {
    let provider = model::active_provider()?
        .context("no model configured; run `grazing model login` to generate branch names")?;
    let client = deepseek::Client::new(&provider);
    let term = Term::stderr();
    let terminal = term.is_term();
    let interactive = util::is_interactive() && terminal;
    let choose = interactive && pick.is_none();
    let _guard = if choose {
        Some(CursorGuard::new(&term)?)
    } else {
        None
    };
    let suggestions = generate(&term, theme, &client, description, context, interactive)?;
    if choose {
        edit_or_choose(&term, theme, &client, description, suggestions, context)
    } else {
        pick_suggestion(&suggestions, pick.unwrap_or(1))
    }
}

fn pick_suggestion(suggestions: &[String], pick: usize) -> Result<String> {
    if suggestions.is_empty() {
        bail!("DeepSeek returned no usable branch names");
    }
    if pick == 0 || pick > suggestions.len() {
        bail!(
            "suggestion {pick} is not available; DeepSeek returned {}: {}",
            suggestions.len(),
            suggestions.join(", ")
        );
    }
    Ok(suggestions[pick - 1].clone())
}

fn generate(
    term: &Term,
    theme: &ColorfulTheme,
    client: &deepseek::Client,
    description: &str,
    context: &Context<'_>,
    progress: bool,
) -> Result<Vec<String>> {
    if progress {
        let width = term.size().1 as usize;
        let text = format!("asking {} for 3 branch names...", client.model());
        let text = truncate_str(&text, width.saturating_sub(4), "…");
        term.write_line(&format!("  {}", theme.hint_style.apply_to(text)))?;
        term.flush()?;
    }
    let result = client.suggest(description, context.projects, context.avoid);
    if progress {
        term.clear_last_lines(1)?;
    }
    result
}

fn edit_or_choose(
    term: &Term,
    theme: &ColorfulTheme,
    client: &deepseek::Client,
    description: &str,
    mut suggestions: Vec<String>,
    context: &Context<'_>,
) -> Result<String> {
    let mut selected = 0usize;
    let mut manual = String::new();
    let mut mode = "choose";
    loop {
        if mode == "choose" {
            match choose_input(term, theme, description, &suggestions, selected)? {
                ChooseEvent::Select(index) => {
                    let name = suggestions[index].clone();
                    finish(term, theme, &name)?;
                    return Ok(name);
                }
                ChooseEvent::Manual => {
                    mode = "manual";
                }
                ChooseEvent::Regenerate => {
                    let mut avoid = context.avoid.to_vec();
                    avoid.extend(suggestions.iter().cloned());
                    let context = Context {
                        projects: context.projects,
                        avoid: &avoid,
                    };
                    match generate(term, theme, client, description, &context, true) {
                        Ok(names) => {
                            suggestions = names;
                            selected = 0;
                        }
                        Err(error) => report::warning(&format!("{error:#}")),
                    }
                }
                ChooseEvent::Cancel => bail!("branch name selection cancelled"),
            }
        } else {
            match manual_loop(
                term,
                theme,
                &manual,
                "enter confirm · tab back to suggestions · esc cancel",
                true,
            )? {
                ManualEvent::Name(name) => {
                    finish(term, theme, &name)?;
                    return Ok(name);
                }
                ManualEvent::Toggle(value) => {
                    manual = value;
                    mode = "choose";
                }
            }
        }
    }
}

fn choose_input(
    term: &Term,
    theme: &ColorfulTheme,
    description: &str,
    suggestions: &[String],
    selected: usize,
) -> Result<ChooseEvent> {
    if suggestions.is_empty() {
        bail!("DeepSeek returned no usable branch names");
    }
    let mut selected = selected.min(suggestions.len() - 1);
    let mut previous = 0usize;
    loop {
        if previous > 0 {
            term.clear_last_lines(previous)?;
        }
        previous = render_choices(term, theme, description, suggestions, selected)?;
        term.flush()?;
        match term.read_key()? {
            Key::Enter => {
                term.clear_last_lines(previous)?;
                return Ok(ChooseEvent::Select(selected));
            }
            Key::Escape | Key::CtrlC => {
                term.clear_last_lines(previous)?;
                return Ok(ChooseEvent::Cancel);
            }
            Key::ArrowUp => {
                selected = if selected == 0 {
                    suggestions.len() - 1
                } else {
                    selected - 1
                };
            }
            Key::ArrowDown => selected = (selected + 1) % suggestions.len(),
            Key::Tab => {
                term.clear_last_lines(previous)?;
                return Ok(ChooseEvent::Manual);
            }
            Key::Char('r') | Key::Char('R') => {
                term.clear_last_lines(previous)?;
                return Ok(ChooseEvent::Regenerate);
            }
            Key::Char(ch) if ch.is_ascii_digit() => {
                if let Some(index) = ch
                    .to_digit(10)
                    .map(|digit| digit as usize)
                    .filter(|index| *index >= 1 && *index <= suggestions.len())
                {
                    term.clear_last_lines(previous)?;
                    return Ok(ChooseEvent::Select(index - 1));
                }
            }
            _ => {}
        }
    }
}

fn render_choices(
    term: &Term,
    theme: &ColorfulTheme,
    description: &str,
    suggestions: &[String],
    selected: usize,
) -> Result<usize> {
    let width = term.size().1 as usize;
    term.write_line(&format!(
        "{} {} {}",
        theme.prompt_prefix,
        theme.prompt_style.apply_to("Branch name"),
        theme.prompt_suffix
    ))?;
    let description = truncate_str(description, width.saturating_sub(4), "…");
    term.write_line(&format!("  {}", theme.hint_style.apply_to(description)))?;
    for (index, name) in suggestions.iter().enumerate() {
        let label = format!("{}  {}", index + 1, name);
        let label = truncate_str(&label, width.saturating_sub(4), "…");
        if index == selected {
            term.write_line(&format!(
                "{} {}",
                theme.active_item_prefix,
                theme.active_item_style.apply_to(label)
            ))?;
        } else {
            term.write_line(&format!(
                "{} {}",
                theme.inactive_item_prefix,
                theme.inactive_item_style.apply_to(label)
            ))?;
        }
    }
    let hint = truncate_str(
        "↑↓ select · enter confirm · tab type a name · r regenerate · esc cancel",
        width.saturating_sub(2),
        "…",
    );
    term.write_line(&format!("  {}", theme.hint_style.apply_to(hint)))?;
    Ok(suggestions.len() + 3)
}

fn manual_loop(
    term: &Term,
    theme: &ColorfulTheme,
    initial: &str,
    hint: &str,
    allow_toggle: bool,
) -> Result<ManualEvent> {
    let mut value = initial.to_string();
    loop {
        match input::text_input(term, theme, "Branch name", &value, hint)? {
            TextEvent::Submit(input) => {
                value = input;
                match branch::validate(&value) {
                    Ok(()) => return Ok(ManualEvent::Name(value)),
                    Err(error) => report::warning(&format!("{error:#}")),
                }
            }
            TextEvent::Toggle if allow_toggle => return Ok(ManualEvent::Toggle(value)),
            TextEvent::Toggle => {
                report::warning(
                    "no model configured; run `grazing model login` to use AI branch names",
                );
            }
            TextEvent::Cancel => bail!("branch name selection cancelled"),
        }
    }
}

fn finish(term: &Term, theme: &ColorfulTheme, name: &str) -> Result<()> {
    let width = term.size().1 as usize;
    let shown = truncate_str(name, width.saturating_sub(24).max(1), "…");
    term.write_line(&format!(
        "{} {} {} {}",
        theme.success_prefix,
        theme.prompt_style.apply_to("Branch name"),
        theme.success_suffix,
        theme.values_style.apply_to(shown)
    ))?;
    Ok(())
}

struct CursorGuard;

impl CursorGuard {
    fn new(term: &Term) -> Result<Self> {
        term.hide_cursor()?;
        Ok(CursorGuard)
    }
}

impl Drop for CursorGuard {
    fn drop(&mut self) {
        let _ = Term::stderr().show_cursor();
    }
}
