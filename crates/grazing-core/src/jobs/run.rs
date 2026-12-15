use super::state::JobInner;
use crate::cli::Cli;
use crate::events::EventBus;
use anyhow::Result;
use grazing_protocol::event;
use grazing_schema::{JobSnapshot, JobStatus, LogLine};
use serde_json::json;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;

pub async fn run(
    cli: Cli,
    events: EventBus,
    id: String,
    inner: Arc<Mutex<JobInner>>,
    args: Vec<String>,
) -> Result<()> {
    let mut command = Command::new(cli.path());
    command
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("GRAZING_TUI", "1")
        .env("GRAZING_JOB_ID", &id)
        .env("GIT_TERMINAL_PROMPT", "0")
        .kill_on_drop(true);
    #[cfg(unix)]
    {
        command.process_group(0);
    }
    #[cfg(windows)]
    super::tree::configure(&mut command);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            let snapshot = finish(&inner, JobStatus::Failed, None, Some(error.to_string()));
            events.publish(event::JOB_FINISHED, &snapshot);
            return Ok(());
        }
    };
    let _tree = super::tree::TreeGuard::new(&mut child).ok();
    let pid = child.id();
    let started = {
        let mut inner = inner.lock().unwrap();
        inner.start(pid);
        inner.snapshot.clone()
    };
    events.publish(event::JOB_STARTED, &started);
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let out = tokio::spawn(read(
        stdout,
        "stdout",
        id.clone(),
        events.clone(),
        inner.clone(),
    ));
    let err = tokio::spawn(read(
        stderr,
        "stderr",
        id.clone(),
        events.clone(),
        inner.clone(),
    ));
    let status = child.wait().await;
    let _ = out.await;
    let _ = err.await;
    let (status, exit_code, error) = match status {
        Ok(status) => {
            let cancelled = inner.lock().unwrap().cancel_requested;
            if cancelled {
                (JobStatus::Cancelled, status.code(), None)
            } else if status.success() {
                (JobStatus::Succeeded, status.code(), None)
            } else {
                (
                    JobStatus::Failed,
                    status.code(),
                    Some(format!("grazing {} exited with {status}", args.join(" "))),
                )
            }
        }
        Err(error) => (JobStatus::Failed, None, Some(error.to_string())),
    };
    let snapshot = finish(&inner, status, exit_code, error);
    events.publish(event::JOB_FINISHED, &snapshot);
    if let Some(workspace) = &snapshot.workspace {
        events.publish(event::WORKSPACE_UPDATED, &json!({ "id": workspace }));
    }
    Ok(())
}

fn finish(
    inner: &Arc<Mutex<JobInner>>,
    status: JobStatus,
    exit_code: Option<i32>,
    error: Option<String>,
) -> JobSnapshot {
    let mut inner = inner.lock().unwrap();
    inner.finish(status, exit_code, error);
    inner.snapshot.clone()
}

async fn read<R>(
    reader: Option<R>,
    stream: &'static str,
    id: String,
    events: EventBus,
    inner: Arc<Mutex<JobInner>>,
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
                {
                    let mut inner = inner.lock().unwrap();
                    inner.push_line(LogLine {
                        stream: stream.to_string(),
                        text: line.clone(),
                    });
                }
                let client_id = inner.lock().unwrap().snapshot.client_id;
                events.publish(
                    event::JOB_OUTPUT,
                    &json!({ "job": id, "client_id": client_id, "stream": stream, "line": line }),
                );
            }
            Ok(None) => break,
            Err(_) => break,
        }
    }
}

pub fn terminate(pid: u32) {
    #[cfg(unix)]
    unsafe {
        let group = -(pid as i32);
        if libc::kill(group, libc::SIGTERM) != 0 {
            let _ = libc::kill(pid as i32, libc::SIGTERM);
        }
    }
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn sanitize(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '\u{1b}' {
            match chars.next() {
                Some('[') => {
                    for next in chars.by_ref() {
                        if next.is_ascii_alphabetic() {
                            break;
                        }
                    }
                }
                Some(']') => {
                    for next in chars.by_ref() {
                        if next == '\u{7}' {
                            break;
                        }
                    }
                }
                Some(_) | None => {}
            }
            continue;
        }
        if character == '\r' {
            if chars.peek() != Some(&'\n') {
                output.clear();
            }
            continue;
        }
        output.push(character);
    }
    output.trim_end().to_string()
}
