use anyhow::{Context, Result, bail};
use grazing_protocol::{
    BranchesPayload, ChecksPayload, DiffPayload, PatchPayload, ScanPayload, SnapshotPayload,
    SuggestPayload,
};
use grazing_schema::{DiffMode, JobRequest, JobSnapshot, Registration, StatusOutput, Usage};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

mod events;

pub use events::spawn_events;

#[derive(Clone, Debug)]
pub enum Event {
    Connected,
    Disconnected(String),
    JobQueued(JobSnapshot),
    JobStarted(JobSnapshot),
    JobOutput {
        job: String,
        client_id: u64,
        stream: String,
        line: String,
    },
    JobFinished(JobSnapshot),
    WorkspaceUpdated(String),
}

#[derive(Clone)]
pub struct Client {
    base: String,
    token: String,
    api: ureq::Agent,
    sse: ureq::Agent,
}

pub fn ensure() -> Result<Client> {
    let path = registration_path()?;
    if let Ok(Some(registration)) = read_registration(&path) {
        let healthy = probe(&registration.url).ok().flatten().is_some();
        if registration.version == env!("CARGO_PKG_VERSION") && healthy {
            return Ok(Client::new(registration));
        }
        if healthy
            && registration.version != env!("CARGO_PKG_VERSION")
            && has_active_jobs(&registration).unwrap_or(false)
        {
            bail!(
                "core {} has active jobs; finish or cancel them before upgrading to {}",
                registration.version,
                env!("CARGO_PKG_VERSION")
            );
        }
        stop(&registration);
    }
    let mut child = spawn_core()?;
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Ok(Some(registration)) = read_registration(&path)
            && registration.version == env!("CARGO_PKG_VERSION")
            && probe(&registration.url).ok().flatten().is_some()
        {
            return Ok(Client::new(registration));
        }
        if let Ok(Some(status)) = child.try_wait() {
            bail!("grazing core exited with {status}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    bail!("timed out waiting for the grazing core")
}

impl Client {
    pub fn new(registration: Registration) -> Self {
        let api = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .http_status_as_error(false)
            .build()
            .into();
        let sse = ureq::Agent::config_builder()
            .timeout_global(None)
            .timeout_per_read(Some(Duration::from_secs(45)))
            .http_status_as_error(false)
            .build()
            .into();
        Self {
            base: registration.url,
            token: registration.token,
            api,
            sse,
        }
    }

    pub fn snapshot(&self) -> Result<SnapshotPayload> {
        self.get_json(grazing_protocol::SNAPSHOT, &[])
    }

    pub fn status(&self, workspace: &str, fetch: bool) -> Result<StatusOutput> {
        let fetch = if fetch { "true" } else { "false" };
        self.get_json(
            &grazing_protocol::workspace_status(workspace),
            &[("fetch", fetch)],
        )
    }

    pub fn checks(&self, workspace: &str) -> Result<ChecksPayload> {
        self.get_json(&grazing_protocol::workspace_checks(workspace), &[])
    }

    pub fn diff(&self, workspace: &str, mode: DiffMode) -> Result<DiffPayload> {
        self.get_json(
            &grazing_protocol::workspace_diff(workspace),
            &[("mode", mode.label())],
        )
    }

    pub fn patch(
        &self,
        workspace: &str,
        mode: DiffMode,
        project: &str,
        path: &str,
    ) -> Result<String> {
        let payload: PatchPayload = self.get_json(
            &grazing_protocol::workspace_patch(workspace),
            &[("mode", mode.label()), ("project", project), ("path", path)],
        )?;
        Ok(payload.text)
    }

    pub fn usage(&self, disk: bool) -> Result<Usage> {
        let disk = if disk { "true" } else { "false" };
        self.get_json(grazing_protocol::USAGE, &[("disk", disk)])
    }

    pub fn scan(&self, directory: &std::path::Path) -> Result<ScanPayload> {
        self.post_json(
            grazing_protocol::SCAN,
            &serde_json::json!({ "directory": directory }),
        )
    }

    pub fn branches(
        &self,
        directory: &std::path::Path,
        projects: &[String],
    ) -> Result<HashMap<String, Vec<String>>> {
        let payload: BranchesPayload = self.post_json(
            grazing_protocol::BRANCHES,
            &serde_json::json!({ "directory": directory, "projects": projects }),
        )?;
        Ok(payload.branches)
    }

    pub fn suggest(
        &self,
        description: &str,
        projects: &[String],
        avoid: &[String],
    ) -> Result<Vec<String>> {
        let payload: SuggestPayload = self.post_json(
            grazing_protocol::SUGGEST,
            &serde_json::json!({
                "description": description,
                "projects": projects,
                "avoid": avoid
            }),
        )?;
        Ok(payload.names)
    }

    pub fn start_job(&self, request: JobRequest) -> Result<JobSnapshot> {
        self.post_json(grazing_protocol::JOBS, &request)
    }

    pub fn cancel_job(&self, id: &str) -> Result<()> {
        let _: JobSnapshot =
            self.post_json(&grazing_protocol::job_cancel(id), &serde_json::json!({}))?;
        Ok(())
    }

    fn get_json<T>(&self, path: &str, query: &[(&str, &str)]) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let mut request = self
            .api
            .get(format!("{}{path}", self.base))
            .header("Authorization", &self.auth());
        for (key, value) in query {
            request = request.query(*key, *value);
        }
        decode(request.call()?)
    }

    fn post_json<T, B>(&self, path: &str, body: &B) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let response = self
            .api
            .post(format!("{}{path}", self.base))
            .header("Authorization", &self.auth())
            .send_json(body)?;
        decode(response)
    }

    fn auth(&self) -> String {
        format!("Bearer {}", self.token)
    }

    pub(crate) fn events(&self) -> Result<ureq::BodyReader<'static>> {
        let mut response = self
            .sse
            .get(format!("{}{}", self.base, grazing_protocol::EVENTS))
            .header("Authorization", &self.auth())
            .call()?;
        let status = response.status();
        if !status.is_success() {
            let text = response.body_mut().read_to_string().unwrap_or_default();
            bail!("core event stream failed with {status}: {text}");
        }
        Ok(response.into_body().into_reader())
    }
}

fn decode<T>(mut response: ureq::http::Response<ureq::Body>) -> Result<T>
where
    T: DeserializeOwned,
{
    let status = response.status();
    let text = response
        .body_mut()
        .read_to_string()
        .context("cannot read core response")?;
    if !status.is_success() {
        let message = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|value| {
                value
                    .pointer("/error/message")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .unwrap_or_else(|| text.trim().to_string());
        bail!("core returned {status}: {message}");
    }
    serde_json::from_str(&text).context("core returned invalid JSON")
}

fn home_dir() -> Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .filter(|path| !path.as_os_str().is_empty())
        })
        .context("cannot determine the home directory")
}

fn registration_path() -> Result<PathBuf> {
    Ok(home_dir()?.join(".grazing").join("service.json"))
}

fn read_registration(path: &std::path::Path) -> Result<Option<Registration>> {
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

fn spawn_core() -> Result<std::process::Child> {
    let exe = std::env::current_exe().context("cannot locate the grazing executable")?;
    let mut command = Command::new(exe);
    command
        .args(["serve", "--service"])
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
    command.spawn().context("cannot start the grazing core")
}

fn stop(registration: &Registration) {
    if probe(&registration.url).ok().flatten().is_none() {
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
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if probe(&registration.url).ok().flatten().is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_reports_core_errors() {
        let response = ureq::http::Response::builder()
            .status(401)
            .body(ureq::Body::builder().reader(std::io::Cursor::new(
                br#"{"error":{"code":"unauthorized","message":"missing token"}}"#.to_vec(),
            )))
            .unwrap();
        let error = decode::<Value>(response).unwrap_err();
        assert!(error.to_string().contains("missing token"));
    }
}
