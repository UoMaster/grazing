mod common;

use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

struct Core(std::process::Child);

impl Drop for Core {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn core_serves_authenticated_state_and_jobs() {
    let fixture = common::Fixture::new();
    fixture.repo("A");
    common::assert_success(&common::run_create(&fixture, "core", &["--project", "A"]));
    common::commit_file(
        &fixture.workspace("parent/core").join("A"),
        "a.txt",
        "a\n",
        "add a",
    );
    let core = Core(
        common::grazing(&fixture.home)
            .args(["serve", "--service", "--port", "0"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let registration = fixture.home.join(".grazing/service.json");
    let deadline = Instant::now() + Duration::from_secs(15);
    while !registration.is_file() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    if !registration.is_file() {
        panic!("core did not register");
    }
    let value: Value =
        serde_json::from_str(&std::fs::read_to_string(&registration).unwrap()).unwrap();
    let url = value["url"].as_str().unwrap().to_string();
    let token = value["token"].as_str().unwrap().to_string();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(2)))
        .http_status_as_error(false)
        .build()
        .into();
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if agent
            .get(format!("{url}/api/health"))
            .call()
            .is_ok_and(|response| response.status().is_success())
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }

    let snapshot = agent.get(format!("{url}/api/snapshot")).call().unwrap();
    assert_eq!(snapshot.status(), 401);
    let mut snapshot = agent
        .get(format!("{url}/api/snapshot"))
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .unwrap();
    assert!(snapshot.status().is_success());
    let body: Value = serde_json::from_str(&snapshot.body_mut().read_to_string().unwrap()).unwrap();
    assert!(body["workspaces"].is_array());
    let workspace = body["workspaces"][0]["id"].as_str().unwrap().to_string();
    let checks_agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut checks = checks_agent
        .get(format!("{url}/api/workspaces/{workspace}/checks"))
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .unwrap();
    assert_eq!(checks.status(), 200);
    let checks: Value = serde_json::from_str(&checks.body_mut().read_to_string().unwrap()).unwrap();
    assert_eq!(checks["summary"]["errors"], 1);
    assert!(
        checks["projects"][0]["error"]
            .as_str()
            .unwrap()
            .contains("no pull request")
    );

    let mut job = agent
        .post(format!("{url}/api/jobs"))
        .header("Authorization", format!("Bearer {token}"))
        .send_json(serde_json::json!({
            "client_id": 7,
            "title": "usage",
            "args": ["usage", "--json", "--no-disk"]
        }))
        .unwrap();
    assert_eq!(job.status(), 202);
    let job: Value = serde_json::from_str(&job.body_mut().read_to_string().unwrap()).unwrap();
    let id = job["id"].as_str().unwrap().to_string();
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut finished = false;
    while Instant::now() < deadline {
        let mut response = agent
            .get(format!("{url}/api/jobs/{id}"))
            .header("Authorization", format!("Bearer {token}"))
            .call()
            .unwrap();
        let job: Value =
            serde_json::from_str(&response.body_mut().read_to_string().unwrap()).unwrap();
        assert_eq!(job["client_id"], 7);
        match job["status"].as_str() {
            Some("succeeded") => {
                finished = true;
                break;
            }
            Some("failed") | Some("cancelled") => panic!("job did not succeed: {job}"),
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    assert!(finished, "job did not finish");

    let sse: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(None)
        .timeout_per_read(Some(Duration::from_secs(5)))
        .http_status_as_error(false)
        .build()
        .into();
    let response = sse
        .get(format!("{url}/api/events"))
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .unwrap();
    assert_eq!(response.status(), 200);
    let mut lines = BufReader::new(response.into_body().into_reader()).lines();
    let mut connected = false;
    for _ in 0..4 {
        let Some(Ok(line)) = lines.next() else {
            break;
        };
        if line == "event: server.connected" {
            connected = true;
        }
        if connected && line.starts_with("data:") {
            break;
        }
    }
    assert!(connected, "SSE did not send server.connected");

    drop(core);
}

#[test]
fn core_service_starts_and_stops_on_demand() {
    let fixture = common::Fixture::new();
    let started = common::grazing(&fixture.home)
        .args(["service", "start", "--port", "0"])
        .output()
        .unwrap();
    assert!(
        started.status.success(),
        "{}",
        String::from_utf8_lossy(&started.stderr)
    );
    let registration = fixture.home.join(".grazing/service.json");
    assert!(registration.is_file());
    let value: Value =
        serde_json::from_str(&std::fs::read_to_string(&registration).unwrap()).unwrap();
    let url = value["url"].as_str().unwrap().to_string();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(2)))
        .http_status_as_error(false)
        .build()
        .into();
    let health = agent.get(format!("{url}/api/health")).call().unwrap();
    assert_eq!(health.status(), 200);
    let status = common::grazing(&fixture.home)
        .args(["service", "status", "--json"])
        .output()
        .unwrap();
    let status: Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status["running"], true);
    let stopped = common::grazing(&fixture.home)
        .args(["service", "stop"])
        .output()
        .unwrap();
    assert!(stopped.status.success());
    let status = common::grazing(&fixture.home)
        .args(["service", "status", "--json"])
        .output()
        .unwrap();
    let status: Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status["running"], false);
}

struct StopOnDrop {
    home: PathBuf,
}

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        let _ = common::grazing(&self.home)
            .args(["service", "stop"])
            .output();
    }
}

fn registration(home: &Path) -> Value {
    let path = home.join(".grazing/service.json");
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn core_service_restarts_when_the_binary_changes() {
    let fixture = common::Fixture::new();
    let started = common::grazing(&fixture.home)
        .args(["service", "start", "--port", "0"])
        .output()
        .unwrap();
    assert!(started.status.success());
    let _guard = StopOnDrop {
        home: fixture.home.clone(),
    };
    let expected = fs::canonicalize(env!("CARGO_BIN_EXE_grazing")).unwrap();
    let expected = expected.to_string_lossy().to_string();
    let first = registration(&fixture.home);
    assert_eq!(first["executable"].as_str(), Some(expected.as_str()));
    let first_pid = first["pid"].as_u64().unwrap();

    let path = fixture.home.join(".grazing/service.json");
    let mut stale = first.clone();
    stale["executable"] = Value::String("/nonexistent/grazing".to_string());
    fs::write(&path, serde_json::to_string_pretty(&stale).unwrap()).unwrap();
    let restarted = common::grazing(&fixture.home)
        .args(["service", "start", "--port", "0"])
        .output()
        .unwrap();
    assert!(
        restarted.status.success(),
        "{}",
        String::from_utf8_lossy(&restarted.stderr)
    );
    let second = registration(&fixture.home);
    assert_ne!(second["pid"].as_u64().unwrap(), first_pid);
    assert_eq!(second["executable"].as_str(), Some(expected.as_str()));
}
