use super::Client;
use anyhow::{Context, Result, bail};
use grazing_schema::Registration;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub fn ensure_registration(port: Option<u16>) -> Result<Registration> {
    ensure(port)
}

fn ensure(port: Option<u16>) -> Result<Registration> {
    let path = registration_path()?;
    let current = current_executable();
    if let Ok(Some(registration)) = read_registration(&path) {
        let healthy = probe(&registration.url).ok().flatten().is_some();
        let same_version = registration.version == env!("CARGO_PKG_VERSION");
        let same_binary = same_executable(&registration, current.as_deref());
        if same_version && same_binary && healthy {
            return Ok(registration);
        }
        if healthy
            && (!same_version || !same_binary)
            && has_active_jobs(&registration).unwrap_or(false)
        {
            if !same_version {
                bail!(
                    "core {} has active jobs; finish or cancel them before upgrading to {}",
                    registration.version,
                    env!("CARGO_PKG_VERSION")
                );
            }
            bail!(
                "core {} has active jobs; finish or cancel them before restarting",
                registration.version
            );
        }
        stop(&registration);
    }
    let mut child = spawn(port)?;
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Ok(Some(registration)) = read_registration(&path)
            && registration.version == env!("CARGO_PKG_VERSION")
            && same_executable(&registration, current.as_deref())
            && probe(&registration.url).ok().flatten().is_some()
        {
            return Ok(registration);
        }
        if let Some(child) = child.as_mut()
            && let Ok(Some(status)) = child.try_wait()
        {
            bail!("grazing core exited with {status}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    bail!("timed out waiting for the grazing core")
}

fn current_executable() -> Option<PathBuf> {
    let path = std::env::current_exe().ok()?;
    Some(std::fs::canonicalize(&path).unwrap_or(path))
}

fn same_executable(registration: &Registration, current: Option<&Path>) -> bool {
    let (Some(current), Some(recorded)) = (current, registration.executable.as_deref()) else {
        return false;
    };
    let recorded = Path::new(recorded);
    let recorded = std::fs::canonicalize(recorded).unwrap_or_else(|_| recorded.to_path_buf());
    recorded == current
}

fn spawn(port: Option<u16>) -> Result<Option<Child>> {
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
    let mut breakaway = false;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x00000008);
        if windows::current_job_kills_processes_on_close()
            && windows::launch_detached(&command).is_ok()
        {
            return Ok(None);
        }
        if windows::current_job_kills_processes_on_close() {
            command.creation_flags(0x00000008 | 0x01000000);
            breakaway = true;
        }
    }
    let spawned = command.spawn();
    #[cfg(windows)]
    let spawned = if spawned.is_err() && breakaway {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x00000008);
        command.spawn()
    } else {
        spawned
    };
    spawned.map(Some).context("cannot start the grazing core")
}

fn stop(registration: &Registration) {
    if probe(&registration.url).ok().flatten().is_none() {
        return;
    }
    if Client::new(registration.clone()).shutdown().is_ok() {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if probe(&registration.url).ok().flatten().is_none() {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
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
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if probe(&registration.url).ok().flatten().is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn registration_path() -> Result<PathBuf> {
    Ok(home_dir()?.join(".grazing").join("service.json"))
}

fn home_dir() -> Result<PathBuf> {
    #[cfg(windows)]
    {
        env_path("USERPROFILE")
            .or_else(home_drive_path)
            .or_else(|| env_path("HOME"))
            .context("cannot determine the home directory")
    }
    #[cfg(not(windows))]
    {
        env_path("HOME").context("cannot determine the home directory")
    }
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
}

#[cfg(windows)]
fn home_drive_path() -> Option<PathBuf> {
    let drive = std::env::var_os("HOMEDRIVE").filter(|value| !value.is_empty())?;
    let path = std::env::var_os("HOMEPATH").filter(|value| !value.is_empty())?;
    let mut home = PathBuf::from(drive);
    home.push(path);
    Some(home)
}

fn read_registration(path: &Path) -> Result<Option<Registration>> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    Ok(serde_json::from_str(&text).ok())
}

fn probe(url: &str) -> Result<Option<String>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(2)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .get(format!("{url}{}", grazing_protocol::INFO))
        .call()?;
    if !response.status().is_success() {
        return Ok(None);
    }
    let text = response.body_mut().read_to_string()?;
    let value: Value = serde_json::from_str(&text)?;
    Ok(value
        .get("version")
        .and_then(Value::as_str)
        .map(str::to_string))
}

fn has_active_jobs(registration: &Registration) -> Result<bool> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(2)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .get(format!("{}{}", registration.url, grazing_protocol::JOBS))
        .header("Authorization", format!("Bearer {}", registration.token))
        .call()?;
    if !response.status().is_success() {
        return Ok(false);
    }
    let text = response.body_mut().read_to_string()?;
    let value: Value = serde_json::from_str(&text)?;
    Ok(value["jobs"].as_array().is_some_and(|jobs| {
        jobs.iter()
            .any(|job| matches!(job["status"].as_str(), Some("queued") | Some("running")))
    }))
}

#[cfg(windows)]
mod windows {
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::path::PathBuf;
    use std::process::Command;
    use windows_sys::Win32::System::JobObjects::{
        IsProcessInJob, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectExtendedLimitInformation, QueryInformationJobObject,
    };
    use windows_sys::Win32::System::Threading::{DETACHED_PROCESS, GetCurrentProcess};

    pub(super) fn current_job_kills_processes_on_close() -> bool {
        let mut in_job = 0;
        if unsafe { IsProcessInJob(GetCurrentProcess(), std::ptr::null_mut(), &mut in_job) } == 0
            || in_job == 0
        {
            return false;
        }
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
        let ok = unsafe {
            QueryInformationJobObject(
                std::ptr::null_mut(),
                JobObjectExtendedLimitInformation,
                (&mut limits as *mut JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
                size,
                std::ptr::null_mut(),
            )
        };
        ok != 0 && limits.BasicLimitInformation.LimitFlags & JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE != 0
    }

    pub(super) fn launch_detached(command: &Command) -> std::io::Result<()> {
        #[allow(non_camel_case_types)]
        #[derive(serde::Deserialize)]
        struct Win32_Process;

        #[allow(non_camel_case_types)]
        #[derive(serde::Serialize)]
        struct Win32_ProcessStartup {
            #[serde(rename = "CreateFlags")]
            create_flags: u32,
            #[serde(rename = "EnvironmentVariables")]
            environment_variables: Vec<String>,
        }

        #[derive(serde::Serialize)]
        struct CreateInput {
            #[serde(rename = "CommandLine")]
            command_line: String,
            #[serde(rename = "CurrentDirectory")]
            current_directory: String,
            #[serde(rename = "ProcessStartupInformation")]
            process_startup_information: Win32_ProcessStartup,
        }

        #[derive(serde::Deserialize)]
        struct CreateOutput {
            #[serde(rename = "ProcessId")]
            process_id: Option<u32>,
            #[serde(rename = "ReturnValue")]
            return_value: u32,
        }

        let current_directory = command
            .get_current_dir()
            .map(PathBuf::from)
            .map(Ok)
            .unwrap_or_else(std::env::current_dir)?;
        let environment = std::env::vars_os()
            .map(|(key, value)| format!("{}={}", key.to_string_lossy(), value.to_string_lossy()))
            .collect::<Vec<_>>();
        let command_line = std::iter::once(command.get_program())
            .chain(command.get_args())
            .map(|value| quote_arg(&value.to_string_lossy()))
            .collect::<Vec<_>>()
            .join(" ");
        let input = CreateInput {
            command_line,
            current_directory: current_directory.to_string_lossy().to_string(),
            process_startup_information: Win32_ProcessStartup {
                create_flags: DETACHED_PROCESS,
                environment_variables: environment,
            },
        };
        let connection = wmi::WMIConnection::new()
            .map_err(|error| std::io::Error::other(format!("cannot connect to WMI: {error}")))?;
        let output: CreateOutput = connection
            .exec_class_method::<Win32_Process, _>("Create", &input)
            .map_err(|error| std::io::Error::other(format!("WMI create failed: {error}")))?;
        if output.return_value != 0 {
            return Err(std::io::Error::other(format!(
                "WMI create returned {}",
                output.return_value
            )));
        }
        output
            .process_id
            .map(|_| ())
            .ok_or_else(|| std::io::Error::other("WMI create returned no process id"))
    }

    fn quote_arg(value: &str) -> String {
        if !value.is_empty()
            && !value
                .chars()
                .any(|ch| matches!(ch, ' ' | '\t' | '\n' | '\x0b' | '"'))
        {
            return value.to_string();
        }
        let mut quoted = String::from("\"");
        let mut backslashes = 0;
        for ch in value.chars() {
            if ch == '\\' {
                backslashes += 1;
                continue;
            }
            if ch == '"' {
                quoted.push_str(&"\\".repeat(backslashes * 2 + 1));
            } else {
                quoted.push_str(&"\\".repeat(backslashes));
            }
            backslashes = 0;
            quoted.push(ch);
        }
        quoted.push_str(&"\\".repeat(backslashes * 2));
        quoted.push('"');
        quoted
    }
}
