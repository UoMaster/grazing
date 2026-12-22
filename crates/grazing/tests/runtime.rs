#![cfg(unix)]
mod common;

use common::*;
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

struct HealthServer {
    url: String,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl HealthServer {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let handle = std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        use std::io::{Read, Write};
                        let mut buffer = [0u8; 512];
                        let _ = stream.read(&mut buffer);
                        let _ = stream.write_all(
                            b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        );
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            url: format!("http://127.0.0.1:{port}/health"),
            stop,
            handle: Some(handle),
        }
    }
}

impl Drop for HealthServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

struct StopCore {
    home: PathBuf,
}

impl Drop for StopCore {
    fn drop(&mut self) {
        let _ = grazing(&self.home).args(["service", "stop"]).output();
    }
}

fn setup_workspace(fixture: &Fixture) {
    fixture.repo("api");
    assert_success(&run_create(fixture, "runtime", &["--project", "api"]));
}

fn write_script(parent: &Path, name: &str, body: &str) -> String {
    let dir = parent.join(".grazing").join("scripts");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path.to_string_lossy().to_string()
}

fn write_contract(parent: &Path, body: &str) {
    let dir = parent.join(".grazing");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("runtime.toml"), body).unwrap();
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(5)))
        .http_status_as_error(false)
        .build()
        .into()
}

fn start_core(fixture: &Fixture) -> (String, String) {
    let started = grazing(&fixture.home)
        .args(["service", "start", "--port", "0"])
        .output()
        .unwrap();
    assert_success(&started);
    let registration = fixture.home.join(".grazing/service.json");
    let value: Value = serde_json::from_str(&fs::read_to_string(&registration).unwrap()).unwrap();
    (
        value["url"].as_str().unwrap().to_string(),
        value["token"].as_str().unwrap().to_string(),
    )
}

fn get_json(agent: &ureq::Agent, url: &str, token: &str) -> (u16, Value) {
    let mut response = agent
        .get(url)
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .unwrap();
    let status = response.status().as_u16();
    let text = response.body_mut().read_to_string().unwrap();
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}

fn post_json(agent: &ureq::Agent, url: &str, token: &str, body: &Value) -> (u16, Value) {
    let mut response = agent
        .post(url)
        .header("Authorization", format!("Bearer {token}"))
        .send_json(body.clone())
        .unwrap();
    let status = response.status().as_u16();
    let text = response.body_mut().read_to_string().unwrap();
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}

fn wait_phase(agent: &ureq::Agent, base: &str, token: &str, workspace: &str, phase: &str) -> Value {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let (status, payload) = get_json(agent, &format!("{base}/api/runtime"), token);
        assert_eq!(status, 200);
        let runtime = payload["runtimes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|runtime| {
                runtime["workspace_ids"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|id| id == workspace)
            })
            .cloned()
            .unwrap();
        if runtime["phase"] == phase {
            return runtime;
        }
        if Instant::now() >= deadline {
            panic!("timed out waiting for {phase}: {runtime}");
        }
        std::thread::sleep(Duration::from_millis(80));
    }
}

#[test]
fn runtime_api_serves_status_activate_logs_stop_and_sse() {
    let fixture = Fixture::new();
    setup_workspace(&fixture);
    let server = HealthServer::start();
    let activate = write_script(
        &fixture.parent,
        "activate.sh",
        r#"printf 'activated %s %s\n' "$GRAZING_WORKSPACE_ID" "$GRAZING_PARAM_WEBID"
echo "activate done""#,
    );
    let stop = write_script(
        &fixture.parent,
        "stop.sh",
        r#"echo "stop $GRAZING_WORKSPACE_ID""#,
    );
    let contract = format!(
        "[runtime]\nactivate = \"{activate}\"\nstop = \"{stop}\"\nhealth_timeout = 3\n\n[[runtime.services]]\nname = \"health\"\nurl = \"{}\"\n\n[[runtime.params]]\nname = \"webid\"\nlabel = \"Web ID\"\ndefault = \"default\"\n",
        server.url
    );
    let _guard = StopCore {
        home: fixture.home.clone(),
    };
    let (base, token) = start_core(&fixture);
    let agent = agent();
    let workspace = {
        let registry = read_registry(&fixture);
        registry_record(&registry, "runtime")["id"]
            .as_str()
            .unwrap()
            .to_string()
    };

    let (unauthorized, error) = get_json(&agent, &format!("{base}/api/runtime"), "bad");
    assert_eq!(unauthorized, 401);
    assert_eq!(error["error"]["code"], "unauthorized");

    let (status, payload) = get_json(&agent, &format!("{base}/api/runtime"), &token);
    assert_eq!(status, 200);
    let runtime = &payload["runtimes"][0];
    assert_eq!(runtime["phase"], "unconfigured");
    assert_eq!(runtime["configured"], false);

    let (status, error) = post_json(
        &agent,
        &format!("{base}/api/runtime/activate"),
        &token,
        &json!({ "workspace": workspace, "params": {} }),
    );
    assert_eq!(status, 400);
    assert_eq!(error["error"]["code"], "runtime_not_configured");

    write_contract(&fixture.parent, &contract);
    let (status, payload) = post_json(
        &agent,
        &format!("{base}/api/runtime/activate"),
        &token,
        &json!({ "workspace": workspace, "params": { "webid": "web-7" } }),
    );
    assert_eq!(status, 202);
    assert_eq!(payload["phase"], "switching");

    let sse: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(None)
        .timeout_per_read(Some(Duration::from_secs(5)))
        .http_status_as_error(false)
        .build()
        .into();
    let response = sse
        .get(format!("{base}/api/events"))
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .unwrap();
    assert_eq!(response.status(), 200);
    let mut updated = false;
    let mut logged = false;
    let mut lines = BufReader::new(response.into_body().into_reader()).lines();
    while let Some(Ok(line)) = lines.next() {
        if line == "event: runtime.updated" {
            updated = true;
        }
        if line == "event: runtime.log" {
            logged = true;
        }
        if updated && logged {
            break;
        }
    }
    assert!(updated, "missing runtime.updated event");
    assert!(logged, "missing runtime.log event");

    let runtime = wait_phase(&agent, &base, &token, &workspace, "running");
    assert_eq!(runtime["active"]["workspace_id"], workspace);
    assert_eq!(runtime["active"]["params"]["webid"], "web-7");
    assert_eq!(runtime["services"][0]["healthy"], true);
    assert_eq!(runtime["workspaces"][0]["params"]["webid"], "web-7");

    let (status, logs) = get_json(
        &agent,
        &format!("{base}/api/runtime/logs?workspace={workspace}"),
        &token,
    );
    assert_eq!(status, 200);
    let lines = logs["lines"].as_array().unwrap();
    assert!(lines.iter().any(|line| line["text"] == "activate done"));
    assert!(
        lines
            .iter()
            .any(|line| line["text"].as_str().unwrap().contains("activated"))
    );

    let (status, stop_payload) = post_json(
        &agent,
        &format!("{base}/api/runtime/stop"),
        &token,
        &json!({ "workspace": workspace }),
    );
    assert_eq!(status, 202);
    assert_eq!(stop_payload["phase"], "stopping");
    let stopped = wait_phase(&agent, &base, &token, &workspace, "stopped");
    assert!(stopped["active"].is_null());
    let persisted: Value = serde_json::from_str(
        &fs::read_to_string(fixture.home.join(".grazing/runtime.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(persisted["version"], 1);
    assert!(persisted["projects"].is_object());
}

#[test]
fn cli_run_status_logs_stop_and_unconfigured_error() {
    let fixture = Fixture::new();
    setup_workspace(&fixture);
    let server = HealthServer::start();
    let activate = write_script(
        &fixture.parent,
        "activate.sh",
        r#"echo "cli activate $GRAZING_PARAM_WEBID""#,
    );
    let stop = write_script(&fixture.parent, "stop.sh", "echo \"cli stop\"");
    let contract = format!(
        "[runtime]\nactivate = \"{activate}\"\nstop = \"{stop}\"\nhealth_timeout = 3\n\n[[runtime.services]]\nname = \"health\"\nurl = \"{}\"\n\n[[runtime.params]]\nname = \"webid\"\ndefault = \"default\"\n",
        server.url
    );
    let _guard = StopCore {
        home: fixture.home.clone(),
    };
    start_core(&fixture);

    let output = grazing(&fixture.home)
        .args(["run", "parent/runtime", "--json"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("no runtime contract"), "{stderr}");

    write_contract(&fixture.parent, &contract);
    let output = grazing(&fixture.home)
        .args(["run", "parent/runtime", "--param", "webid=cli-9", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["phase"], "running");
    assert_eq!(status["active"]["params"]["webid"], "cli-9");
    assert_eq!(status["services"][0]["healthy"], true);

    let status_output = grazing(&fixture.home)
        .args(["run", "status", "--json"])
        .output()
        .unwrap();
    assert_success(&status_output);
    let overview: Value = serde_json::from_slice(&status_output.stdout).unwrap();
    assert_eq!(overview["runtimes"][0]["phase"], "running");

    let logs_output = grazing(&fixture.home)
        .args(["run", "logs", "parent/runtime", "--json"])
        .output()
        .unwrap();
    assert_success(&logs_output);
    let logs: Value = serde_json::from_slice(&logs_output.stdout).unwrap();
    assert!(
        logs["lines"]
            .as_array()
            .unwrap()
            .iter()
            .any(|line| line["text"] == "cli activate cli-9")
    );

    let stop_output = grazing(&fixture.home)
        .args(["run", "stop", "parent/runtime", "--json"])
        .output()
        .unwrap();
    assert_success(&stop_output);
    let stopped: Value = serde_json::from_slice(&stop_output.stdout).unwrap();
    assert_eq!(stopped["phase"], "stopped");
    assert!(stopped["active"].is_null());
}
