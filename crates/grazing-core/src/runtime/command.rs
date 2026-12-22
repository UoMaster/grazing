use crate::events::EventBus;
use crate::process::{sanitize, shell_command, terminate};
use crate::runtime::log::RuntimeLogs;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};

#[derive(Clone, Debug, Default)]
pub struct CommandOutcome {
    pub exit_code: Option<i32>,
    pub success: bool,
    pub timed_out: bool,
    pub error: Option<String>,
}

pub struct CommandRequest {
    pub source: String,
    pub command: String,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
    pub timeout: Duration,
}

pub async fn run_shell(
    events: &EventBus,
    logs: &RuntimeLogs,
    request: CommandRequest,
) -> CommandOutcome {
    let mut command = shell_command(&request.command);
    command
        .current_dir(&request.cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("GRAZING_TUI", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .kill_on_drop(true);
    for (key, value) in &request.env {
        command.env(key, value);
    }
    #[cfg(unix)]
    {
        command.process_group(0);
    }
    #[cfg(windows)]
    crate::jobs::tree::configure(&mut command);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            return CommandOutcome {
                exit_code: None,
                success: false,
                timed_out: false,
                error: Some(error.to_string()),
            };
        }
    };
    let _tree = crate::jobs::tree::TreeGuard::new(&mut child).ok();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let out = tokio::spawn(read_lines(
        stdout,
        "stdout",
        request.source.clone(),
        events.clone(),
        logs.clone(),
    ));
    let err = tokio::spawn(read_lines(
        stderr,
        "stderr",
        request.source.clone(),
        events.clone(),
        logs.clone(),
    ));
    let mut timed_out = false;
    let status = if request.timeout.is_zero() {
        child.wait().await
    } else {
        match tokio::time::timeout(request.timeout, child.wait()).await {
            Ok(result) => result,
            Err(_) => {
                timed_out = true;
                if let Some(pid) = child.id() {
                    terminate(pid);
                }
                let _ = tokio::time::timeout(Duration::from_millis(500), child.wait()).await;
                let _ = child.kill().await;
                child.wait().await
            }
        }
    };
    let _ = out.await;
    let _ = err.await;
    match status {
        Ok(status) => CommandOutcome {
            exit_code: status.code(),
            success: !timed_out && status.success(),
            timed_out,
            error: None,
        },
        Err(error) => CommandOutcome {
            exit_code: None,
            success: false,
            timed_out,
            error: Some(error.to_string()),
        },
    }
}

async fn read_lines<R>(
    reader: Option<R>,
    stream: &'static str,
    source: String,
    events: EventBus,
    logs: RuntimeLogs,
) where
    R: AsyncRead + Unpin,
{
    let Some(reader) = reader else {
        return;
    };
    let mut lines = BufReader::new(reader).lines();
    loop {
        match lines.next_line().await {
            Ok(Some(line)) => {
                let line = sanitize(&line);
                if line.is_empty() {
                    continue;
                }
                logs.push(&events, &source, stream, line);
            }
            Ok(None) => break,
            Err(_) => break,
        }
    }
}
