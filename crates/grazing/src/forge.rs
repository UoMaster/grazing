use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Output};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckState {
    Passing,
    Pending,
    Failing,
    None,
}

#[derive(Clone, Debug, Serialize)]
pub struct Check {
    pub name: String,
    pub state: String,
    pub link: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PullRequest {
    pub number: u64,
    pub url: String,
    pub state: String,
    pub is_draft: bool,
    pub mergeable: String,
    pub merge_state: String,
    pub review_decision: Option<String>,
    pub checks: Vec<Check>,
    pub check_state: CheckState,
    pub ready: bool,
}

pub fn create(
    dir: &Path,
    title: &str,
    body: &str,
    base: Option<&str>,
    draft: bool,
    labels: &[String],
    reviewers: &[String],
) -> Result<(u64, String)> {
    let mut args = vec![
        "pr".to_string(),
        "create".to_string(),
        "--title".to_string(),
        title.to_string(),
        "--body".to_string(),
        body.to_string(),
    ];
    if let Some(base) = base {
        args.push("--base".to_string());
        args.push(base.to_string());
    }
    if draft {
        args.push("--draft".to_string());
    }
    for label in labels {
        args.push("--label".to_string());
        args.push(label.clone());
    }
    for reviewer in reviewers {
        args.push("--reviewer".to_string());
        args.push(reviewer.clone());
    }
    let text = run_checked(dir, &args)?;
    parse_pr_url(&text).with_context(|| {
        format!(
            "gh did not print a pull request URL for {}; output: {}",
            dir.display(),
            text.trim()
        )
    })
}

pub fn edit_body(dir: &Path, number: u64, body: &str) -> Result<()> {
    let args = vec![
        "pr".to_string(),
        "edit".to_string(),
        number.to_string(),
        "--body".to_string(),
        body.to_string(),
    ];
    run_checked(dir, &args).map(|_| ())
}

pub fn view(dir: &Path, number: u64) -> Result<PullRequest> {
    let args = vec![
        "pr".to_string(),
        "view".to_string(),
        number.to_string(),
        "--json".to_string(),
        "number,url,state,isDraft,mergeable,mergeStateStatus,reviewDecision,statusCheckRollup"
            .to_string(),
    ];
    let text = run_checked(dir, &args)?;
    parse_view(&text)
}

pub fn merge(dir: &Path, number: u64, method: &str) -> Result<()> {
    let flag = match method {
        "merge" => "--merge",
        "rebase" => "--rebase",
        _ => "--squash",
    };
    let args = vec![
        "pr".to_string(),
        "merge".to_string(),
        number.to_string(),
        flag.to_string(),
    ];
    run_checked(dir, &args).map(|_| ())
}

pub fn parse_pr_url(text: &str) -> Option<(u64, String)> {
    for line in text.lines() {
        let line = line.trim().trim_end_matches(['.', ',', ')', ']']);
        let Some(index) = line.find("/pull/") else {
            continue;
        };
        let digits = line[index + 6..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>();
        if let Ok(number) = digits.parse::<u64>() {
            return Some((number, line.to_string()));
        }
    }
    None
}

pub fn parse_view(text: &str) -> Result<PullRequest> {
    let value: Value = serde_json::from_str(text).context("gh returned invalid JSON")?;
    let number = value
        .get("number")
        .and_then(Value::as_u64)
        .context("gh response has no pull request number")?;
    let url = value
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let state = value
        .get("state")
        .and_then(Value::as_str)
        .unwrap_or("OPEN")
        .to_string();
    let is_draft = value
        .get("isDraft")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mergeable = value
        .get("mergeable")
        .and_then(Value::as_str)
        .unwrap_or("UNKNOWN")
        .to_string();
    let merge_state = value
        .get("mergeStateStatus")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let review_decision = value
        .get("reviewDecision")
        .and_then(Value::as_str)
        .map(str::to_string);
    let checks = value
        .get("statusCheckRollup")
        .and_then(Value::as_array)
        .map(|entries| entries.iter().filter_map(parse_check).collect::<Vec<_>>())
        .unwrap_or_default();
    let check_state = overall(&checks);
    let ready = ready(
        &state,
        is_draft,
        &mergeable,
        &merge_state,
        review_decision.as_deref(),
        check_state,
    );
    Ok(PullRequest {
        number,
        url,
        state,
        is_draft,
        mergeable,
        merge_state,
        review_decision,
        checks,
        check_state,
        ready,
    })
}

fn parse_check(value: &Value) -> Option<Check> {
    let name = value
        .get("name")
        .or_else(|| value.get("context"))
        .and_then(Value::as_str)
        .unwrap_or("check")
        .to_string();
    let raw = value
        .get("conclusion")
        .or_else(|| value.get("state"))
        .or_else(|| value.get("status"))
        .and_then(Value::as_str)
        .unwrap_or("PENDING")
        .to_ascii_uppercase();
    let state = match raw.as_str() {
        "SUCCESS" | "NEUTRAL" | "SKIPPED" => "pass",
        "FAILURE" | "CANCELLED" | "TIMED_OUT" | "ACTION_REQUIRED" | "ERROR" | "STARTUP_FAILURE" => {
            "fail"
        }
        _ => "pending",
    }
    .to_string();
    let link = value
        .get("detailsUrl")
        .or_else(|| value.get("targetUrl"))
        .and_then(Value::as_str)
        .map(str::to_string);
    Some(Check { name, state, link })
}

fn overall(checks: &[Check]) -> CheckState {
    if checks.is_empty() {
        return CheckState::None;
    }
    if checks.iter().any(|check| check.state == "fail") {
        return CheckState::Failing;
    }
    if checks.iter().any(|check| check.state == "pending") {
        return CheckState::Pending;
    }
    CheckState::Passing
}

fn ready(
    state: &str,
    is_draft: bool,
    mergeable: &str,
    merge_state: &str,
    review: Option<&str>,
    checks: CheckState,
) -> bool {
    if state.eq_ignore_ascii_case("MERGED") {
        return true;
    }
    if !state.eq_ignore_ascii_case("OPEN") || is_draft {
        return false;
    }
    if mergeable.eq_ignore_ascii_case("CONFLICTING")
        || merge_state.eq_ignore_ascii_case("DIRTY")
        || merge_state.eq_ignore_ascii_case("DRAFT")
        || merge_state.eq_ignore_ascii_case("BLOCKED")
    {
        return false;
    }
    if review == Some("CHANGES_REQUESTED") {
        return false;
    }
    matches!(checks, CheckState::Passing | CheckState::None)
}

pub fn ensure() -> Result<()> {
    let output = run(Path::new("."), &["--version".to_string()])?;
    if !output.status.success() {
        bail!("gh --version failed");
    }
    Ok(())
}

fn command() -> String {
    std::env::var("GRAZING_GH").unwrap_or_else(|_| "gh".to_string())
}

fn run(dir: &Path, args: &[String]) -> Result<Output> {
    let binary = command();
    match Command::new(&binary)
        .current_dir(dir)
        .args(args)
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .env("NO_COLOR", "1")
        .output()
    {
        Ok(output) => Ok(output),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            bail!("GitHub CLI (gh) is required; install it or set GRAZING_GH")
        }
        Err(error) => {
            Err(error).with_context(|| format!("failed to run {binary} in {}", dir.display()))
        }
    }
}

fn run_checked(dir: &Path, args: &[String]) -> Result<String> {
    let output = run(dir, args)?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        if message.is_empty() {
            bail!("gh {} failed in {}", args.join(" "), dir.display());
        }
        bail!(
            "gh {} failed in {}: {message}",
            args.join(" "),
            dir.display()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::{CheckState, parse_pr_url, parse_view};

    #[test]
    fn parses_a_pull_request_url() {
        let text = "Creating pull request\n\nhttps://github.com/acme/api/pull/42\n";
        let (number, url) = parse_pr_url(text).unwrap();
        assert_eq!(number, 42);
        assert_eq!(url, "https://github.com/acme/api/pull/42");
    }

    #[test]
    fn parses_a_passing_pull_request() {
        let text = r#"{
            "number": 7,
            "url": "https://github.com/acme/api/pull/7",
            "state": "OPEN",
            "isDraft": false,
            "mergeable": "MERGEABLE",
            "mergeStateStatus": "CLEAN",
            "reviewDecision": "APPROVED",
            "statusCheckRollup": [
                {"name": "ci", "status": "COMPLETED", "conclusion": "SUCCESS"},
                {"context": "lint", "state": "SUCCESS"}
            ]
        }"#;
        let pull = parse_view(text).unwrap();
        assert_eq!(pull.number, 7);
        assert_eq!(pull.checks.len(), 2);
        assert_eq!(pull.check_state, CheckState::Passing);
        assert!(pull.ready);
    }

    #[test]
    fn parses_pending_and_failing_checks() {
        let text = r#"{
            "number": 8,
            "url": "https://github.com/acme/api/pull/8",
            "state": "OPEN",
            "isDraft": false,
            "mergeable": "MERGEABLE",
            "mergeStateStatus": "UNSTABLE",
            "statusCheckRollup": [
                {"name": "ci", "status": "IN_PROGRESS"},
                {"name": "lint", "status": "COMPLETED", "conclusion": "FAILURE"}
            ]
        }"#;
        let pull = parse_view(text).unwrap();
        assert_eq!(pull.check_state, CheckState::Failing);
        assert!(!pull.ready);
    }

    #[test]
    fn a_draft_or_conflicting_pull_request_is_not_ready() {
        let text = r#"{
            "number": 9,
            "url": "https://github.com/acme/api/pull/9",
            "state": "OPEN",
            "isDraft": true,
            "mergeable": "CONFLICTING",
            "mergeStateStatus": "DIRTY",
            "statusCheckRollup": []
        }"#;
        let pull = parse_view(text).unwrap();
        assert!(!pull.ready);
        assert_eq!(pull.check_state, CheckState::None);
    }

    #[test]
    fn a_blocked_merge_state_is_not_ready() {
        let text = r#"{
            "number": 10,
            "url": "https://github.com/acme/api/pull/10",
            "state": "OPEN",
            "isDraft": false,
            "mergeable": "MERGEABLE",
            "mergeStateStatus": "BLOCKED",
            "reviewDecision": "REVIEW_REQUIRED",
            "statusCheckRollup": [
                {"name": "ci", "status": "COMPLETED", "conclusion": "SUCCESS"}
            ]
        }"#;
        let pull = parse_view(text).unwrap();
        assert!(!pull.ready);
        assert_eq!(pull.check_state, CheckState::Passing);
    }
}
