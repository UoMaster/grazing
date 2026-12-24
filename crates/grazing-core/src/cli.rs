use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_OUTPUT_LIMIT: usize = 8 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Cli {
    path: PathBuf,
    timeout: Duration,
    output_limit: usize,
}

impl Cli {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            timeout: DEFAULT_TIMEOUT,
            output_limit: DEFAULT_OUTPUT_LIMIT,
        }
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_output_limit(mut self, output_limit: usize) -> Self {
        self.output_limit = output_limit;
        self
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub async fn json<I, S>(&self, args: I) -> Result<Value>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let args = args
            .into_iter()
            .map(|arg| arg.as_ref().to_os_string())
            .collect::<Vec<OsString>>();
        let display = args
            .iter()
            .map(|arg| arg.to_string_lossy())
            .collect::<Vec<_>>()
            .join(" ");
        let mut command = Command::new(&self.path);
        command
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("GRAZING_TUI", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .kill_on_drop(true);
        #[cfg(unix)]
        command.process_group(0);
        let mut child = command
            .spawn()
            .with_context(|| format!("cannot run {} {display}", self.path.display()))?;
        let pid = child.id();
        let stdout_task = tokio::spawn(capture(child.stdout.take(), self.output_limit, pid));
        let stderr_task = tokio::spawn(capture(child.stderr.take(), self.output_limit, pid));
        let status = match tokio::time::timeout(self.timeout, child.wait()).await {
            Ok(result) => result
                .with_context(|| format!("cannot wait for {} {display}", self.path.display()))?,
            Err(_) => {
                terminate_tree(pid);
                let _ = tokio::time::timeout(Duration::from_secs(1), child.kill()).await;
                stdout_task.abort();
                stderr_task.abort();
                bail!(
                    "grazing {display} timed out after {} ms",
                    self.timeout.as_millis()
                );
            }
        };
        let stdout = stdout_task
            .await
            .context("cannot read command stdout")?
            .with_context(|| format!("grazing {display} stdout"))?;
        let stderr = stderr_task
            .await
            .context("cannot read command stderr")?
            .with_context(|| format!("grazing {display} stderr"))?;
        let value = serde_json::from_slice(&stdout).ok();
        if !status.success() {
            let stderr = String::from_utf8_lossy(&stderr);
            let stdout = String::from_utf8_lossy(&stdout);
            let detail = if stderr.trim().is_empty() {
                stdout.trim().to_string()
            } else {
                stderr.trim().to_string()
            };
            bail!("grazing {display} failed: {detail}");
        }
        value.with_context(|| format!("grazing {display} did not return JSON"))
    }
}

async fn capture<R>(reader: Option<R>, limit: usize, pid: Option<u32>) -> Result<Vec<u8>>
where
    R: AsyncRead + Unpin,
{
    let Some(mut reader) = reader else {
        return Ok(Vec::new());
    };
    let mut output = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        let read = reader.read(&mut buffer).await?;
        if read == 0 {
            break;
        }
        if output.len().saturating_add(read) > limit {
            terminate_tree(pid);
            bail!("output exceeded {limit} bytes");
        }
        output.extend_from_slice(&buffer[..read]);
    }
    Ok(output)
}

#[cfg(unix)]
fn terminate_tree(pid: Option<u32>) {
    if let Some(pid) = pid {
        unsafe {
            libc::kill(-(pid as i32), libc::SIGKILL);
        }
    }
}

#[cfg(not(unix))]
fn terminate_tree(_pid: Option<u32>) {}

#[cfg(all(test, unix))]
mod tests {
    use super::Cli;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::time::{Duration, Instant};

    fn script(dir: &Path, name: &str, body: &str) -> std::path::PathBuf {
        let path = dir.join(name);
        fs::write(&path, body).unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&path, permissions).unwrap();
        path
    }

    #[tokio::test]
    async fn times_out_and_kills_the_process_group() {
        let dir = tempfile::tempdir().unwrap();
        let pid_file = dir.path().join("pid");
        let body = format!("#!/bin/sh\necho $$ > '{}'\nsleep 5\n", pid_file.display());
        let cli = script(dir.path(), "slow", &body);
        let started = Instant::now();
        let error = Cli::new(cli)
            .with_timeout(Duration::from_millis(150))
            .json(["api", "diff"])
            .await
            .unwrap_err();
        let message = format!("{error:#}");
        assert!(message.contains("timed out"), "{message}");
        assert!(started.elapsed() < Duration::from_secs(2));
        if let Ok(text) = fs::read_to_string(&pid_file)
            && let Ok(pid) = text.trim().parse::<i32>()
        {
            let mut alive = true;
            for _ in 0..20 {
                alive = unsafe { libc::kill(pid, 0) == 0 };
                if !alive {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            assert!(!alive, "timed out process {pid} is still alive");
        }
    }

    #[tokio::test]
    async fn rejects_output_above_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        fs::write(&data, "x".repeat(65_536)).unwrap();
        let body = format!("#!/bin/sh\ncat '{}'\n", data.display());
        let cli = script(dir.path(), "big", &body);
        let error = Cli::new(cli)
            .with_output_limit(1024)
            .json(["api", "diff"])
            .await
            .unwrap_err();
        let message = format!("{error:#}");
        assert!(message.contains("exceeded 1024 bytes"), "{message}");
    }
}
