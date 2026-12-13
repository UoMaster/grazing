use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::process::Command;

#[derive(Clone, Debug)]
pub struct Cli {
    path: PathBuf,
}

impl Cli {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub async fn json<I, S>(&self, args: I) -> Result<Value>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.run_json(args, false).await
    }

    pub async fn json_allow_failure<I, S>(&self, args: I) -> Result<Value>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.run_json(args, true).await
    }

    async fn run_json<I, S>(&self, args: I, allow_failure: bool) -> Result<Value>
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
        let output = Command::new(&self.path)
            .args(&args)
            .stdin(Stdio::null())
            .env("GRAZING_TUI", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .await
            .with_context(|| format!("cannot run {} {display}", self.path.display()))?;
        let value = serde_json::from_slice(&output.stdout).ok();
        if !output.status.success() {
            if allow_failure && let Some(value) = value {
                return Ok(value);
            }
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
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
