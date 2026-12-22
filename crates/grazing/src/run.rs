use anyhow::{Context, Result, anyhow, bail};
use clap::{ArgAction, Args, Subcommand};
use grazing_client::{Client, RuntimeLogsPayload, SnapshotPayload};
use grazing_schema::{RuntimePhase, RuntimeProjectStatus, WorkspaceDetails};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug, Args)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
pub struct RunArgs {
    #[command(subcommand)]
    pub command: Option<RunCommand>,
    #[arg(value_name = "WORKSPACE", help = "Workspace to activate")]
    pub workspace: Option<String>,
    #[arg(
        long = "param",
        value_name = "KEY=VALUE",
        action = ArgAction::Append,
        help = "Override a runtime parameter; repeat for several parameters"
    )]
    pub params: Vec<String>,
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

#[derive(Debug, Subcommand)]
pub enum RunCommand {
    #[command(about = "Show runtime status")]
    Status {
        #[arg(long, help = "Print the result as JSON")]
        json: bool,
    },
    #[command(about = "Stop the active runtime")]
    Stop {
        #[arg(long, help = "Print the result as JSON")]
        json: bool,
        #[arg(value_name = "WORKSPACE", help = "Workspace to stop")]
        workspace: Option<String>,
    },
    #[command(about = "Show runtime logs")]
    Logs {
        #[arg(long, help = "Print the result as JSON")]
        json: bool,
        #[arg(
            value_name = "WORKSPACE",
            help = "Workspace whose project logs to show"
        )]
        workspace: Option<String>,
        #[arg(long, value_name = "N", help = "Show only the last N lines")]
        limit: Option<usize>,
    },
}

pub fn run(args: RunArgs) -> Result<()> {
    let client = grazing_client::ensure()?;
    match args.command {
        Some(RunCommand::Status { json }) => status(&client, json),
        Some(RunCommand::Stop { json, workspace }) => stop(&client, workspace.as_deref(), json),
        Some(RunCommand::Logs {
            json,
            workspace,
            limit,
        }) => logs(&client, workspace.as_deref(), limit, json),
        None => {
            let workspace = args.workspace.as_deref().context(
                "missing workspace; use `grazing run <workspace>` or `grazing run status`",
            )?;
            let params = parse_params(&args.params)?;
            activate(&client, workspace, &params, args.json)
        }
    }
}

fn parse_params(values: &[String]) -> Result<BTreeMap<String, String>> {
    let mut params = BTreeMap::new();
    for value in values {
        let (key, item) = value
            .split_once('=')
            .with_context(|| format!("invalid --param {value:?}; expected KEY=VALUE"))?;
        let key = key.trim();
        if key.is_empty() {
            bail!("invalid --param {value:?}; key cannot be empty");
        }
        params.insert(key.to_string(), item.to_string());
    }
    Ok(params)
}

fn activate(
    client: &Client,
    target: &str,
    params: &BTreeMap<String, String>,
    json: bool,
) -> Result<()> {
    let snapshot = client.snapshot()?;
    let workspace = resolve_target(&snapshot, target)?;
    let accepted = client.activate_runtime(&workspace.id, params)?;
    let final_status = wait_runtime(client, &workspace.id, &accepted.source, json, |line| {
        print_log_line(&line.stream, &line.text);
    })?;
    if json {
        println!("{}", serde_json::to_string_pretty(&final_status)?);
    } else {
        print_status_summary(&final_status);
    }
    ensure_running(&final_status)
}

fn stop(client: &Client, target: Option<&str>, json: bool) -> Result<()> {
    let snapshot = client.snapshot()?;
    let workspace = resolve_or_infer(client, &snapshot, target, true)?;
    let accepted = client.stop_runtime(&workspace.id)?;
    let final_status = wait_runtime(client, &workspace.id, &accepted.source, json, |line| {
        print_log_line(&line.stream, &line.text);
    })?;
    if json {
        println!("{}", serde_json::to_string_pretty(&final_status)?);
    } else {
        print_status_summary(&final_status);
    }
    if final_status.phase == RuntimePhase::Failed {
        let error = final_status
            .last_error
            .unwrap_or_else(|| "runtime stop failed".to_string());
        return Err(anyhow!(error));
    }
    Ok(())
}

fn logs(client: &Client, target: Option<&str>, limit: Option<usize>, json: bool) -> Result<()> {
    let snapshot = client.snapshot()?;
    let workspace = resolve_or_infer(client, &snapshot, target, false)?;
    let payload = client.runtime_logs(&workspace.id, limit)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&payload)?);
    } else {
        print_logs(&payload);
    }
    Ok(())
}

fn status(client: &Client, json: bool) -> Result<()> {
    let payload = client.runtime()?;
    if json {
        println!("{}", serde_json::to_string_pretty(&payload)?);
        return Ok(());
    }
    if payload.runtimes.is_empty() {
        println!("No runtime projects.");
        return Ok(());
    }
    for runtime in &payload.runtimes {
        let active = runtime
            .active
            .as_ref()
            .map(|active| active.reference.as_str())
            .unwrap_or("-");
        println!("{}  {}  {}", runtime.name, runtime.phase.label(), active);
        if !runtime.configured {
            if let Some(error) = &runtime.config_error {
                println!("  ! {error}");
            } else {
                println!("  ○ Not configured · add .grazing/runtime.toml");
            }
            continue;
        }
        for service in &runtime.services {
            let marker = match service.healthy {
                Some(true) => "●",
                Some(false) => "✕",
                None => "○",
            };
            let detail = match service.healthy {
                Some(true) => "healthy".to_string(),
                Some(false) => service
                    .error
                    .clone()
                    .unwrap_or_else(|| "unhealthy".to_string()),
                None => "not checked".to_string(),
            };
            println!("  {marker} {} {} · {detail}", service.name, service.url);
        }
        if let Some(error) = &runtime.last_error {
            println!("  ! {error}");
        }
    }
    Ok(())
}

fn wait_runtime(
    client: &Client,
    workspace_id: &str,
    source: &str,
    json: bool,
    mut on_line: impl FnMut(grazing_schema::RuntimeLogLine),
) -> Result<RuntimeProjectStatus> {
    let mut last_seq = 0u64;
    let deadline = Instant::now() + Duration::from_secs(1800);
    loop {
        let logs = client.runtime_logs(workspace_id, None)?;
        if !json {
            for line in &logs.lines {
                if line.seq > last_seq {
                    on_line(line.clone());
                }
            }
        }
        last_seq = logs.lines.last().map(|line| line.seq).unwrap_or(last_seq);
        let overview = client.runtime()?;
        let status = overview.runtimes.into_iter().find(|runtime| {
            runtime.source == source || runtime.workspace_ids.iter().any(|id| id == workspace_id)
        });
        let Some(status) = status else {
            bail!("runtime project for workspace {workspace_id} disappeared");
        };
        if !matches!(
            status.phase,
            RuntimePhase::Switching | RuntimePhase::Stopping
        ) {
            let logs = client.runtime_logs(workspace_id, None)?;
            if !json {
                for line in &logs.lines {
                    if line.seq > last_seq {
                        on_line(line.clone());
                    }
                }
            }
            return Ok(status);
        }
        if Instant::now() >= deadline {
            bail!("timed out waiting for the runtime switch");
        }
        std::thread::sleep(Duration::from_millis(120));
    }
}

fn ensure_running(status: &RuntimeProjectStatus) -> Result<()> {
    if status.phase == RuntimePhase::Running {
        return Ok(());
    }
    let error = status
        .last_error
        .clone()
        .unwrap_or_else(|| format!("runtime did not start ({})", status.phase.label()));
    Err(anyhow!(error))
}

fn print_status_summary(status: &RuntimeProjectStatus) {
    let active = status
        .active
        .as_ref()
        .map(|active| active.reference.as_str())
        .unwrap_or("-");
    println!("{}  {}  {}", status.name, status.phase.label(), active);
    for service in &status.services {
        let marker = match service.healthy {
            Some(true) => "●",
            Some(false) => "✕",
            None => "○",
        };
        let detail = match service.healthy {
            Some(true) => "healthy".to_string(),
            Some(false) => service
                .error
                .clone()
                .unwrap_or_else(|| "unhealthy".to_string()),
            None => "not checked".to_string(),
        };
        println!("  {marker} {} {} · {detail}", service.name, service.url);
    }
    if let Some(error) = &status.last_error {
        println!("  ! {error}");
    }
}

fn print_logs(payload: &RuntimeLogsPayload) {
    for line in &payload.lines {
        print_log_line(&line.stream, &line.text);
    }
}

fn print_log_line(stream: &str, text: &str) {
    if stream == "stderr" {
        eprintln!("{text}");
    } else {
        println!("{text}");
    }
}

fn resolve_target<'a>(snapshot: &'a SnapshotPayload, target: &str) -> Result<&'a WorkspaceDetails> {
    let path_like = target.starts_with('.')
        || target.starts_with('~')
        || target.contains('\\')
        || Path::new(target).is_absolute();
    if path_like {
        let path = expand_path(target)?;
        let canonical = std::fs::canonicalize(&path).unwrap_or(path);
        let matches: Vec<&WorkspaceDetails> = snapshot
            .workspaces
            .iter()
            .filter(|workspace| {
                let candidate = Path::new(&workspace.path);
                let canonical_candidate =
                    std::fs::canonicalize(candidate).unwrap_or_else(|_| candidate.to_path_buf());
                canonical_candidate == canonical
            })
            .collect();
        return one_match(matches, target);
    }
    if let Some(exact) = snapshot
        .workspaces
        .iter()
        .find(|workspace| workspace.reference == target)
    {
        return Ok(exact);
    }
    if let Some(by_id) = snapshot
        .workspaces
        .iter()
        .find(|workspace| workspace.id == target)
    {
        return Ok(by_id);
    }
    let matches: Vec<&WorkspaceDetails> = snapshot
        .workspaces
        .iter()
        .filter(|workspace| workspace.name == target)
        .collect();
    one_match(matches, target)
}

fn one_match<'a>(matches: Vec<&'a WorkspaceDetails>, target: &str) -> Result<&'a WorkspaceDetails> {
    match matches.len() {
        0 => bail!("workspace {target} not found"),
        1 => Ok(matches[0]),
        _ => {
            let names = matches
                .iter()
                .map(|workspace| workspace.reference.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            bail!("workspace {target} is ambiguous: {names}")
        }
    }
}

fn resolve_or_infer(
    client: &Client,
    snapshot: &SnapshotPayload,
    target: Option<&str>,
    prefer_active: bool,
) -> Result<WorkspaceDetails> {
    if let Some(target) = target {
        return resolve_target(snapshot, target).cloned();
    }
    if let Some(workspace) = infer_from_cwd(snapshot) {
        return Ok(workspace.clone());
    }
    let overview = client.runtime()?;
    if prefer_active {
        let active: Vec<&WorkspaceDetails> = overview
            .runtimes
            .iter()
            .filter_map(|runtime| runtime.active.as_ref())
            .filter_map(|active| {
                snapshot
                    .workspaces
                    .iter()
                    .find(|workspace| workspace.id == active.workspace_id)
            })
            .collect();
        if active.len() == 1 {
            return Ok(active[0].clone());
        }
    }
    if let Some(runtime) = overview.runtimes.iter().find(|runtime| runtime.configured)
        && let Some(workspace) = runtime.workspace_ids.first().and_then(|id| {
            snapshot
                .workspaces
                .iter()
                .find(|workspace| &workspace.id == id)
        })
    {
        return Ok(workspace.clone());
    }
    bail!("no workspace selected; run inside a workspace or pass a workspace argument")
}

fn infer_from_cwd(snapshot: &SnapshotPayload) -> Option<&WorkspaceDetails> {
    let cwd = std::env::current_dir().ok()?;
    let cwd = std::fs::canonicalize(&cwd).unwrap_or(cwd);
    let mut best: Option<(&WorkspaceDetails, usize)> = None;
    for workspace in &snapshot.workspaces {
        let path = Path::new(&workspace.path);
        let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        if cwd.starts_with(&canonical) {
            let len = canonical.as_os_str().len();
            if best.is_none_or(|(_, current)| len > current) {
                best = Some((workspace, len));
            }
        }
    }
    best.map(|(workspace, _)| workspace)
}

fn expand_path(target: &str) -> Result<PathBuf> {
    if let Some(rest) = target.strip_prefix("~/")
        && let Ok(home) = std::env::var("HOME")
    {
        return Ok(PathBuf::from(home).join(rest));
    }
    Ok(PathBuf::from(target))
}
