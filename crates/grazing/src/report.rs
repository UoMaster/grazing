use anyhow::Error;
use console::{Style, Term, measure_text_width, truncate_str};

struct Report {
    title: String,
    lines: Vec<String>,
    hint: Option<String>,
}

#[derive(Debug)]
pub struct SilentFailure;

impl std::fmt::Display for SilentFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("command failed")
    }
}

impl std::error::Error for SilentFailure {}

pub fn error(error: &Error) {
    if error.downcast_ref::<SilentFailure>().is_some() {
        return;
    }
    let summary = error.to_string();
    let detail = format!("{error:#}");
    let lower = detail.to_lowercase();
    classify(&summary, &detail, &lower).print();
}

pub fn warning(message: &str) {
    let width = content_width().saturating_sub(2);
    let marker = Style::new().for_stderr().yellow().bold();
    for (index, line) in wrap(message, width).into_iter().enumerate() {
        if index == 0 {
            eprintln!("  {} {line}", marker.apply_to("!"));
        } else {
            eprintln!("    {line}");
        }
    }
}

pub fn usage(title: &str, message: &str) {
    Report::new(title).detail(message).print();
}

impl Report {
    fn new(title: &str) -> Self {
        Report {
            title: title.to_string(),
            lines: Vec::new(),
            hint: None,
        }
    }

    fn line(mut self, line: impl Into<String>) -> Self {
        self.lines.push(line.into());
        self
    }

    fn detail(mut self, text: &str) -> Self {
        self.lines.extend(text.lines().map(str::to_string));
        self
    }

    fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    fn print(self) {
        let width = content_width();
        let border = Style::new().for_stderr().dim();
        let title_style = Style::new().for_stderr().yellow().bold();
        let hint_style = Style::new().for_stderr().dim();
        let title = truncate_str(&self.title, width + 2, "…");

        eprintln!();
        eprintln!(
            "  {} {}",
            border.apply_to("╭─"),
            title_style.apply_to(title)
        );
        eprintln!("  {}", border.apply_to("│"));

        let mut blocks = Vec::new();
        if !self.lines.is_empty() {
            blocks.push((self.lines, false));
        }
        if let Some(hint) = self.hint {
            blocks.push((vec![hint], true));
        }
        for (index, (lines, is_hint)) in blocks.into_iter().enumerate() {
            if index > 0 {
                eprintln!("  {}", border.apply_to("│"));
            }
            for line in lines {
                for wrapped in wrap(&line, width) {
                    if wrapped.is_empty() {
                        eprintln!("  {}", border.apply_to("│"));
                    } else if is_hint {
                        eprintln!(
                            "  {}  {}",
                            border.apply_to("│"),
                            hint_style.apply_to(wrapped)
                        );
                    } else {
                        eprintln!("  {}  {wrapped}", border.apply_to("│"));
                    }
                }
            }
        }

        eprintln!(
            "  {}",
            border.apply_to(format!("╰{}", "─".repeat(width + 4)))
        );
        eprintln!();
    }
}

fn classify(summary: &str, detail: &str, lower: &str) -> Report {
    if lower.contains("no workspaces found") {
        return Report::new("No workspaces yet").hint("Create one with `grazing create <name>`.");
    }
    if lower.contains("selection cancelled") {
        return Report::new("Cancelled").line("No changes were made.");
    }
    if lower.contains("no model configured") {
        return Report::new("Model not configured")
            .line(summary)
            .hint("Run `grazing model login` to connect DeepSeek.");
    }
    if lower.contains("rejected the api key") {
        return Report::new("Model authentication failed")
            .line(summary)
            .hint("Check the API key and run `grazing model login` again.");
    }
    if lower.contains("missing deepseek api key") {
        return Report::new("API key required")
            .line(summary)
            .hint("Pass `--api-key` or set `DEEPSEEK_API_KEY`.");
    }
    if lower.contains("base url must start") {
        return Report::new("Invalid base URL")
            .line(summary)
            .hint("Use an http:// or https:// URL.");
    }
    if lower.contains("model") && lower.contains("is not available") {
        return Report::new("Model not available")
            .line(summary)
            .hint("Run `grazing model login` to choose an available model.");
    }
    if lower.contains("rate limit") {
        return Report::new("Model rate limit")
            .line(summary)
            .hint("Wait a moment and try again.");
    }
    if lower.contains("insufficient balance") {
        return Report::new("Model balance")
            .line(summary)
            .hint("Top up the DeepSeek account and try again.");
    }
    if lower.contains("cannot reach deepseek") || lower.contains("did not answer in time") {
        return Report::new("Cannot reach DeepSeek")
            .line(summary)
            .hint("Check your network or proxy and try again.");
    }
    if lower.contains("is unavailable") && lower.contains("deepseek") {
        return Report::new("DeepSeek is unavailable")
            .line(summary)
            .hint("Try again shortly.");
    }
    if lower.contains("deepseek rejected the request") || lower.contains("deepseek request failed")
    {
        return Report::new("Model request failed").line(detail);
    }
    if lower.contains("refusing to delete without --yes") {
        return Report::new("Confirmation required")
            .line("Nothing was deleted.")
            .hint("Add `--yes` to confirm, or `--dry-run` to preview.");
    }
    if lower.contains("cannot remove the last project") {
        return Report::new("Cannot remove the last project").line(summary);
    }
    if lower.contains("is checked out in") {
        return Report::new("Branch is in use")
            .line(summary)
            .hint("Remove the other worktree first.");
    }
    if lower.contains("uncommitted change") {
        return Report::new("Worktree has changes").line(summary);
    }
    if lower.contains("current directory is not inside a registered workspace") {
        return Report::new("Not inside a workspace")
            .line("The current directory is not part of a grazing workspace.")
            .hint("Pass `--workspace <ID|GROUP/NAME>`, or run from inside a workspace.");
    }
    if lower.contains("missing workspace name") {
        return Report::new("Workspace name required")
            .line("Pass a name for the new workspace.")
            .hint("Run `grazing create <name>` or `grazing create --describe \"...\"`.");
    }
    if summary.starts_with("missing workspace") || summary.starts_with("missing --workspace") {
        return Report::new("Workspace required")
            .line("Choose a workspace to work with.")
            .hint("Pass an ID or GROUP/NAME, or run from inside a workspace.");
    }
    if summary.starts_with("missing --project") {
        return Report::new("Project required")
            .line("Choose a project to remove.")
            .hint("Pass `--project NAME`, or run from inside its worktree.");
    }
    if lower.contains("is ambiguous") && lower.contains("workspace") {
        return Report::new("Ambiguous workspace")
            .line(summary)
            .hint("Use GROUP/NAME to choose one.");
    }
    if lower.contains("workspace") && lower.contains("does not exist") {
        return Report::new("Workspace not found")
            .line(summary)
            .hint("Run `grazing ws` to list workspaces.");
    }
    if lower.contains("has no commits") {
        return Report::new("No commits yet").line(summary);
    }
    if lower.contains("no projects selected") {
        return Report::new("No projects selected").line(summary);
    }
    if lower.contains("no projects available to add") {
        return Report::new("Nothing to add")
            .line("Every project with commits is already in this workspace.");
    }
    if lower.contains("no git projects found") {
        return Report::new("No Git projects found")
            .line(detail)
            .hint("Choose a directory that contains Git repositories.");
    }
    if lower.contains("not a git project") {
        return Report::new("Not a Git project")
            .line(summary)
            .hint("Check the project name or choose another directory.");
    }
    if lower.contains("is not in workspace") {
        return Report::new("Project not in workspace")
            .line(summary)
            .hint("Run `grazing ws show` to list the projects in this workspace.");
    }
    if lower.contains("has no projects") {
        return Report::new("No projects").line(summary);
    }
    if lower.contains("worktree is missing") || lower.contains("is missing from disk") {
        return Report::new("Worktree missing")
            .line(summary)
            .hint("Run `grazing ws show` to inspect the workspace.");
    }
    if lower.contains("could not be diffed") {
        return Report::new("Diff incomplete").line(summary);
    }
    if lower.contains("previous sync is still in progress") {
        return Report::new("Sync in progress")
            .line(summary)
            .hint("Resolve the conflicts and run `grazing sync --continue`, or run `grazing sync --abort`.");
    }
    if lower.contains("no sync in progress") {
        return Report::new("No sync in progress").line(summary);
    }
    if lower.contains("not a valid git branch name") || lower.contains("workspace name cannot") {
        return Report::new("Invalid workspace name")
            .line(summary)
            .hint("Use a name that is also a valid Git branch name.");
    }
    if lower.contains("branch ") && lower.contains("already exists") {
        return Report::new("Branch already exists")
            .line(detail)
            .hint("Choose another workspace name, or delete the existing branch.");
    }
    if lower.contains("workspace") && lower.contains("already exists") {
        return Report::new("Workspace already exists")
            .line(summary)
            .hint("Choose another workspace name.");
    }
    if lower.contains("--pick") && lower.contains("--describe") {
        return Report::new("Invalid arguments")
            .line(summary)
            .hint("Use `--pick` together with `--describe`.");
    }
    if lower.contains("--base") || lower.contains("base branch") {
        return Report::new("Base branch problem")
            .line(detail)
            .hint("Check `--base [PROJECT=]BRANCH`.");
    }
    if lower.contains("cannot prompt for a branch name") {
        return Report::new("Interactive selection unavailable")
            .line(summary)
            .hint("Pass a branch name or use `--describe --pick`.");
    }
    if lower.contains("interactive branch selector") {
        return Report::new("Interactive selection unavailable")
            .line(summary)
            .hint("Pass `--base [PROJECT=]BRANCH`.");
    }
    if lower.contains("branch") && lower.contains("does not exist in") {
        return Report::new("Branch not found").line(detail);
    }
    if lower.contains("already in the workspace") {
        return Report::new("Project already in workspace").line(summary);
    }
    if lower.contains("selected more than once") {
        return Report::new("Duplicate project").line(summary);
    }
    if lower.contains("has no branches") {
        return Report::new("No branches").line(summary);
    }
    if lower.contains("cannot delete branch") {
        return Report::new("Cannot delete branch").line(detail);
    }
    if lower.contains("cannot remove worktree") {
        return Report::new("Cannot remove worktree").line(detail);
    }
    if lower.contains("cannot open directory") || lower.contains("no such file") {
        return Report::new("Path not found")
            .line(detail)
            .hint("Check the path and try again.");
    }
    if lower.contains("cannot read directory") {
        return Report::new("Cannot read directory").line(detail);
    }
    if lower.contains("cannot create directory")
        || lower.contains("cannot write")
        || lower.contains("cannot move")
    {
        return Report::new("Cannot write files")
            .line(detail)
            .hint("Check permissions and available disk space.");
    }
    if lower.contains("failed to run git") || lower.contains("git ") {
        return Report::new("Git command failed").line(detail);
    }
    Report::new("Something went wrong").detail(detail)
}

fn content_width() -> usize {
    let columns = Term::stderr().size().1 as usize;
    let columns = if columns == 0 { 76 } else { columns };
    columns.saturating_sub(6).clamp(12, 68)
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    for raw in text.lines() {
        if raw.trim().is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in raw.split_whitespace() {
            let word_width = measure_text_width(word);
            let line_width = measure_text_width(&line);
            if !line.is_empty() && line_width + 1 + word_width <= width {
                line.push(' ');
                line.push_str(word);
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            if word_width <= width {
                line.push_str(word);
            } else {
                let mut rest = word.to_string();
                while measure_text_width(&rest) > width {
                    let (head, tail) = split_word(&rest, width);
                    lines.push(head);
                    rest = tail;
                }
                line.push_str(&rest);
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn split_word(word: &str, width: usize) -> (String, String) {
    let mut used = 0;
    let mut boundary = 0;
    let mut preferred = 0;
    for (index, ch) in word.char_indices() {
        let char_width = measure_text_width(&ch.to_string());
        if used + char_width > width {
            break;
        }
        used += char_width;
        boundary = index + ch.len_utf8();
        if index > 0 && matches!(ch, '/' | '\\' | '-' | '_' | '.') {
            preferred = boundary;
        }
    }
    if boundary == 0
        && let Some(ch) = word.chars().next()
    {
        boundary = ch.len_utf8();
    }
    let split = if preferred > 0 { preferred } else { boundary };
    (word[..split].to_string(), word[split..].to_string())
}

#[cfg(test)]
mod tests {
    use super::{classify, wrap};

    #[test]
    fn classifies_a_missing_workspace_registry() {
        let text = "no workspaces found; run grazing create first";
        let report = classify(text, text, text);
        assert_eq!(report.title, "No workspaces yet");
        assert!(report.lines.is_empty());
        assert!(report.hint.is_some());
    }

    #[test]
    fn classifies_a_missing_confirmation_flag() {
        let text = "refusing to delete without --yes in a non-interactive session";
        let report = classify(text, text, text);
        assert_eq!(report.title, "Confirmation required");
        assert!(report.lines.iter().any(|line| line.contains("Nothing")));
        assert!(report.hint.is_some());
    }

    #[test]
    fn wraps_words_at_the_limit() {
        assert_eq!(
            wrap("one two three four", 7),
            vec!["one two", "three", "four"]
        );
    }

    #[test]
    fn splits_words_longer_than_the_limit() {
        assert_eq!(wrap("abcdefghij", 4), vec!["abcd", "efgh", "ij"]);
    }

    #[test]
    fn breaks_long_paths_after_separators() {
        assert_eq!(wrap("aaaa/bbbb/cccc", 8), vec!["aaaa/", "bbbb/", "cccc"]);
    }
}
