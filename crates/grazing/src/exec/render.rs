use super::process::Outcome;
use crate::registry::ProjectRecord;
use console::{Color, Style};
use serde::Serialize;

#[derive(Serialize)]
pub struct Output<'a> {
    pub workspace: &'a str,
    pub id: &'a str,
    pub branch: &'a str,
    pub command: &'a [String],
    pub shell: bool,
    pub projects: Vec<&'a Outcome>,
    pub summary: Summary,
}

#[derive(Serialize, Default)]
pub struct Summary {
    pub projects: usize,
    pub skipped: usize,
    pub ok: usize,
    pub failed: usize,
    pub timed_out: usize,
}

#[derive(Serialize)]
struct Line<'a> {
    workspace: &'a str,
    #[serde(flatten)]
    outcome: &'a Outcome,
}

pub fn print_line(workspace: &str, outcome: &Outcome) {
    let line = Line { workspace, outcome };
    if let Ok(text) = serde_json::to_string(&line) {
        println!("{text}");
    }
}

pub fn print_json(
    record: &crate::registry::WorkspaceRecord,
    reference: &str,
    command: &[String],
    shell: bool,
    outcomes: Vec<(usize, Outcome)>,
    summary: Summary,
) -> anyhow::Result<()> {
    let output = Output {
        workspace: reference,
        id: &record.id,
        branch: &record.branch,
        command,
        shell,
        projects: outcomes.iter().map(|(_, outcome)| outcome).collect(),
        summary,
    };
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}

pub fn summarize(outcomes: &[(usize, Outcome)], skipped: usize) -> Summary {
    let mut summary = Summary {
        projects: outcomes.len(),
        skipped,
        ..Summary::default()
    };
    for (_, outcome) in outcomes {
        if outcome.success() {
            summary.ok += 1;
        } else {
            summary.failed += 1;
        }
        if outcome.timed_out {
            summary.timed_out += 1;
        }
    }
    summary
}

pub fn print_summary(outcomes: &[(usize, Outcome)], summary: &Summary) {
    let show = outcomes.len() > 1
        || summary.skipped > 0
        || outcomes.iter().any(|(_, outcome)| !outcome.success());
    if !show {
        return;
    }
    for (_, outcome) in outcomes {
        if let Some(error) = &outcome.error {
            eprintln!("[{}] {error}", outcome.project);
        }
    }
    let name_width = outcomes
        .iter()
        .map(|(_, outcome)| outcome.project.chars().count())
        .chain(std::iter::once("PROJECT".len()))
        .max()
        .unwrap_or(0);
    let status_width = outcomes
        .iter()
        .map(|(_, outcome)| status_label(outcome).chars().count())
        .chain(std::iter::once("STATUS".len()))
        .max()
        .unwrap_or(0);
    eprintln!();
    for (_, outcome) in outcomes {
        eprintln!(
            "{:<name_width$}  {:<status_width$}  {}",
            outcome.project,
            status_label(outcome),
            duration_label(outcome.duration_ms)
        );
    }
    let mut parts = vec![
        project_count(summary.projects),
        format!("{} ok", summary.ok),
        format!("{} failed", summary.failed),
    ];
    if summary.timed_out > 0 {
        parts.push(format!("{} timed out", summary.timed_out));
    }
    if summary.skipped > 0 {
        parts.push(format!("{} skipped", summary.skipped));
    }
    eprintln!();
    eprintln!("{}", parts.join("  ·  "));
}

fn status_label(outcome: &Outcome) -> String {
    if outcome.error.is_some() {
        return "error".to_string();
    }
    if outcome.timed_out {
        return "timeout".to_string();
    }
    match (outcome.exit_code, outcome.signal) {
        (Some(0), _) => "ok".to_string(),
        (Some(code), _) => format!("exit {code}"),
        (None, Some(signal)) => format!("signal {signal}"),
        _ => "failed".to_string(),
    }
}

fn duration_label(milliseconds: u64) -> String {
    if milliseconds < 1_000 {
        format!("{milliseconds}ms")
    } else {
        format!("{:.1}s", milliseconds as f64 / 1_000.0)
    }
}

fn project_count(count: usize) -> String {
    format!("{} project{}", count, if count == 1 { "" } else { "s" })
}

pub fn prefix_width(projects: &[&ProjectRecord]) -> usize {
    projects
        .iter()
        .map(|project| project.name.chars().count())
        .max()
        .unwrap_or(0)
}

pub fn prefix(name: &str, width: usize, index: usize) -> String {
    let label = format!("[{name:<width$}]");
    Style::new()
        .fg(COLORS[index % COLORS.len()])
        .apply_to(label)
        .to_string()
}

const COLORS: [Color; 6] = [
    Color::Cyan,
    Color::Green,
    Color::Yellow,
    Color::Magenta,
    Color::Blue,
    Color::Red,
];

#[cfg(test)]
mod tests {
    use super::super::process::Outcome;
    use super::{duration_label, status_label, summarize};

    fn outcome(exit_code: Option<i32>, timed_out: bool, error: Option<&str>) -> Outcome {
        Outcome {
            project: "api".to_string(),
            worktree: String::new(),
            exit_code,
            signal: None,
            timed_out,
            duration_ms: 10,
            error: error.map(str::to_string),
            stdout: None,
            stderr: None,
        }
    }

    #[test]
    fn summarizes_outcomes() {
        let outcomes = vec![
            (0, outcome(Some(0), false, None)),
            (1, outcome(Some(2), false, None)),
            (2, outcome(None, true, None)),
        ];
        let summary = summarize(&outcomes, 1);
        assert_eq!(summary.projects, 3);
        assert_eq!(summary.skipped, 1);
        assert_eq!(summary.ok, 1);
        assert_eq!(summary.failed, 2);
        assert_eq!(summary.timed_out, 1);
    }

    #[test]
    fn labels_outcomes() {
        assert_eq!(status_label(&outcome(Some(0), false, None)), "ok");
        assert_eq!(status_label(&outcome(Some(7), false, None)), "exit 7");
        assert_eq!(status_label(&outcome(None, true, None)), "timeout");
        assert_eq!(
            status_label(&outcome(None, false, Some("missing"))),
            "error"
        );
    }

    #[test]
    fn formats_durations() {
        assert_eq!(duration_label(12), "12ms");
        assert_eq!(duration_label(1_250), "1.2s");
    }
}
