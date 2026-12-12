use anyhow::Result;
use serde::Serialize;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[derive(Clone)]
pub enum Output {
    Inherit,
    Stream(String),
    Capture,
}

pub struct Env<'a> {
    pub workspace: &'a str,
    pub workspace_path: &'a Path,
    pub branch: &'a str,
    pub base: Option<&'a str>,
}

pub struct Options<'a> {
    pub command: &'a [String],
    pub shell: bool,
    pub timeout: Option<Duration>,
    pub env: Env<'a>,
    pub output: Output,
}

#[derive(Serialize)]
pub struct Outcome {
    pub project: String,
    pub worktree: String,
    pub exit_code: Option<i32>,
    pub signal: Option<i32>,
    pub timed_out: bool,
    pub duration_ms: u64,
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stdout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stderr: Option<String>,
}

impl Outcome {
    pub fn success(&self) -> bool {
        self.error.is_none() && !self.timed_out && self.exit_code == Some(0)
    }
}

pub fn run(project: &str, worktree: &Path, options: &Options<'_>) -> Outcome {
    if !worktree.join(".git").is_file() {
        return failure(project, worktree, "worktree is missing");
    }
    if options.command.is_empty() {
        return failure(project, worktree, "missing command");
    }
    let started = Instant::now();
    let mut command = build(worktree, options);
    command
        .env("GRAZING_PROJECT", project)
        .env("GRAZING_PROJECT_PATH", worktree);
    if let Some(base) = options.env.base {
        command.env("GRAZING_BASE", base);
    }
    if matches!(&options.output, Output::Inherit) {
        command
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());
    } else {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
    }
    #[cfg(unix)]
    if options.timeout.is_some() {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            let message = format!("cannot start {}: {error}", options.command[0]);
            return Outcome {
                duration_ms: elapsed(started),
                ..failure(project, worktree, message)
            };
        }
    };
    let mut stream_stdout = None;
    let mut stream_stderr = None;
    let mut capture_stdout = None;
    let mut capture_stderr = None;
    match &options.output {
        Output::Inherit => {}
        Output::Stream(prefix) => {
            if let Some(stdout) = child.stdout.take() {
                stream_stdout = Some(stream(stdout, prefix.clone(), false));
            }
            if let Some(stderr) = child.stderr.take() {
                stream_stderr = Some(stream(stderr, prefix.clone(), true));
            }
        }
        Output::Capture => {
            if let Some(stdout) = child.stdout.take() {
                capture_stdout = Some(capture(stdout));
            }
            if let Some(stderr) = child.stderr.take() {
                capture_stderr = Some(capture(stderr));
            }
        }
    }
    let isolated = options.timeout.is_some();
    let (status, timed_out) = match wait(&mut child, options.timeout) {
        Ok(result) => result,
        Err(error) => {
            terminate(&mut child, isolated);
            let _ = child.wait();
            if let Some(handle) = stream_stdout {
                let _ = handle.join();
            }
            if let Some(handle) = stream_stderr {
                let _ = handle.join();
            }
            let _ = capture_stdout.map(|handle| handle.join());
            let _ = capture_stderr.map(|handle| handle.join());
            let message = format!("cannot wait for the command: {error:#}");
            return Outcome {
                duration_ms: elapsed(started),
                ..failure(project, worktree, message)
            };
        }
    };
    if let Some(handle) = stream_stdout {
        let _ = handle.join();
    }
    if let Some(handle) = stream_stderr {
        let _ = handle.join();
    }
    let stdout = capture_stdout
        .and_then(|handle| handle.join().ok())
        .map(text);
    let stderr = capture_stderr
        .and_then(|handle| handle.join().ok())
        .map(text);
    Outcome {
        project: project.to_string(),
        worktree: worktree.display().to_string(),
        exit_code: status.code(),
        signal: signal(&status),
        timed_out,
        duration_ms: elapsed(started),
        error: None,
        stdout,
        stderr,
    }
}

fn build(worktree: &Path, options: &Options<'_>) -> Command {
    let mut command = if options.shell {
        shell(options.command)
    } else {
        let mut command = Command::new(&options.command[0]);
        command.args(&options.command[1..]);
        command
    };
    command
        .current_dir(worktree)
        .env("GRAZING_WORKSPACE", options.env.workspace)
        .env("GRAZING_WORKSPACE_PATH", options.env.workspace_path)
        .env("GRAZING_BRANCH", options.env.branch);
    command
}

fn shell(command: &[String]) -> Command {
    #[cfg(windows)]
    {
        let mut shell = Command::new("cmd");
        shell.arg("/C").arg(command.join(" "));
        shell
    }
    #[cfg(not(windows))]
    {
        let mut shell = Command::new("sh");
        shell.arg("-c").arg(command.join(" "));
        shell
    }
}

fn wait(child: &mut Child, timeout: Option<Duration>) -> Result<(ExitStatus, bool)> {
    let Some(timeout) = timeout else {
        return Ok((child.wait()?, false));
    };
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok((status, false));
        }
        if started.elapsed() >= timeout {
            terminate(child, true);
            return Ok((child.wait()?, true));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn terminate(child: &mut Child, isolated: bool) {
    #[cfg(unix)]
    if isolated {
        let pid = child.id() as i32;
        if pid > 0 {
            unsafe {
                libc::kill(-pid, libc::SIGKILL);
            }
        }
    }
    #[cfg(windows)]
    if isolated {
        let _ = Command::new("taskkill")
            .args(["/PID", &child.id().to_string(), "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(any(unix, windows)))]
    let _ = isolated;
    let _ = child.kill();
}

fn stream(reader: impl Read + Send + 'static, prefix: String, stderr: bool) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(reader);
        let mut buffer = Vec::new();
        loop {
            buffer.clear();
            match reader.read_until(b'\n', &mut buffer) {
                Ok(0) => break,
                Ok(_) => {
                    let text = String::from_utf8_lossy(&buffer);
                    let text = text.trim_end_matches(['\r', '\n']);
                    if stderr {
                        eprintln!("{prefix} {text}");
                    } else {
                        println!("{prefix} {text}");
                    }
                }
                Err(_) => break,
            }
        }
    })
}

fn capture(mut reader: impl Read + Send + 'static) -> JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = reader.read_to_end(&mut buffer);
        buffer
    })
}

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8_lossy(&bytes).to_string()
}

fn signal(status: &ExitStatus) -> Option<i32> {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status.signal()
    }
    #[cfg(not(unix))]
    {
        let _ = status;
        None
    }
}

fn elapsed(started: Instant) -> u64 {
    started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64
}

fn failure(project: &str, worktree: &Path, error: impl Into<String>) -> Outcome {
    Outcome {
        project: project.to_string(),
        worktree: worktree.display().to_string(),
        exit_code: None,
        signal: None,
        timed_out: false,
        duration_ms: 0,
        error: Some(error.into()),
        stdout: None,
        stderr: None,
    }
}
