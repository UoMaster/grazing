use crate::util;
use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};
use grazing_schema::Registration;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug, Args)]
pub struct ServiceArgs {
    #[command(subcommand)]
    pub command: ServiceCommand,
}

#[derive(Debug, Subcommand)]
pub enum ServiceCommand {
    #[command(about = "Show the local core service")]
    Status {
        #[arg(long, help = "Print the result as JSON")]
        json: bool,
    },
    #[command(about = "Start the local core service")]
    Start {
        #[arg(long, help = "Port to bind; 0 picks a free port")]
        port: Option<u16>,
    },
    #[command(about = "Stop the local core service")]
    Stop,
    #[command(about = "Restart the local core service")]
    Restart {
        #[arg(long, help = "Port to bind; 0 picks a free port")]
        port: Option<u16>,
    },
}

pub fn run(args: ServiceArgs) -> Result<()> {
    match args.command {
        ServiceCommand::Status { json } => status(json),
        ServiceCommand::Start { port } => {
            let registration = start(port)?;
            println!("{}", registration.url);
            Ok(())
        }
        ServiceCommand::Stop => stop_command(),
        ServiceCommand::Restart { port } => {
            stop_command()?;
            let registration = start(port)?;
            println!("{}", registration.url);
            Ok(())
        }
    }
}

fn status(json: bool) -> Result<()> {
    let path = registration_path()?;
    let Some(registration) = read(&path)? else {
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({"running": false}))?
            );
            return Ok(());
        }
        println!("core is not running");
        return Ok(());
    };
    let healthy = probe(&registration);
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "running": healthy,
                "pid": registration.pid,
                "url": registration.url,
                "version": registration.version,
                "started_at": registration.started_at
            }))?
        );
        return Ok(());
    }
    println!(
        "core {} · {}",
        if healthy { "running" } else { "stale" },
        registration.url
    );
    println!("pid      {}", registration.pid);
    println!("version  {}", registration.version);
    Ok(())
}

fn stop_command() -> Result<()> {
    let path = registration_path()?;
    let Some(registration) = read(&path)? else {
        println!("core is not running");
        return Ok(());
    };
    stop(&registration);
    let _ = std::fs::remove_file(&path);
    println!("core stopped");
    Ok(())
}

fn start(port: Option<u16>) -> Result<Registration> {
    let path = registration_path()?;
    if let Some(registration) = read(&path)?
        && probe(&registration)
    {
        return Ok(registration);
    }
    let mut child = spawn(port)?;
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Some(registration) = read(&path)?
            && probe(&registration)
        {
            return Ok(registration);
        }
        if let Ok(Some(status)) = child.try_wait() {
            bail!("core exited with {status}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    bail!("timed out waiting for the core")
}

fn spawn(port: Option<u16>) -> Result<std::process::Child> {
    let exe = std::env::current_exe().context("cannot locate the grazing executable")?;
    let mut command = Command::new(exe);
    command.args(["serve", "--service"]);
    if let Some(port) = port {
        command.args(["--port", &port.to_string()]);
    }
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    unsafe {
        use std::os::unix::process::CommandExt;
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x00000008);
    }
    command.spawn().context("cannot start the core")
}

fn stop(registration: &Registration) {
    if !probe(registration) {
        return;
    }
    #[cfg(unix)]
    unsafe {
        libc::kill(registration.pid as i32, libc::SIGTERM);
    }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &registration.pid.to_string(), "/T", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if !probe(registration) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    #[cfg(unix)]
    unsafe {
        libc::kill(registration.pid as i32, libc::SIGKILL);
    }
}

fn registration_path() -> Result<PathBuf> {
    Ok(util::home_dir()?.join(".grazing").join("service.json"))
}

fn read(path: &Path) -> Result<Option<Registration>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    Ok(serde_json::from_str(&text).ok())
}

fn probe(registration: &Registration) -> bool {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(2)))
        .http_status_as_error(false)
        .build()
        .into();
    agent
        .get(format!("{}/api/info", registration.url))
        .call()
        .is_ok_and(|response| response.status().is_success())
}
