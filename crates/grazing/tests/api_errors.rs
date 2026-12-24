mod common;

use common::*;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

struct Core(std::process::Child);

impl Drop for Core {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start_core(fixture: &Fixture) -> (String, String, Core) {
    let core = Core(
        grazing(&fixture.home)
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
    let value: Value = serde_json::from_str(&fs::read_to_string(&registration).unwrap()).unwrap();
    let url = value["url"].as_str().unwrap().to_string();
    let token = value["token"].as_str().unwrap().to_string();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(5)))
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
    (url, token, core)
}

fn get_json(url: &str, token: &str, path: &str) -> (u16, Value) {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .get(format!("{url}{path}"))
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .unwrap();
    let status = response.status().as_u16();
    let body = response.body_mut().read_to_string().unwrap();
    let value: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    (status, value)
}

fn clear_base_fields(path: &Path) {
    let mut registry: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    for workspace in registry["workspaces"].as_array_mut().unwrap() {
        for project in workspace["projects"].as_array_mut().unwrap() {
            project["base_oid"] = Value::Null;
            project["base_upstream"] = Value::Null;
        }
    }
    fs::write(path, serde_json::to_string_pretty(&registry).unwrap()).unwrap();
}

#[test]
fn api_returns_stable_4xx_codes_for_user_errors() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "api-errors",
        &["--project", "A", "--base", "main"],
    ));
    let snapshot = read_registry(&fixture);
    let id = snapshot["workspaces"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let (url, token, _core) = start_core(&fixture);

    let (status, body) = get_json(&url, &token, "/api/workspaces/missing/diff");
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["error"]["code"], "workspace_not_found");

    let (status, body) = get_json(
        &url,
        &token,
        &format!("/api/workspaces/{id}/diff?mode=bogus"),
    );
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["error"]["code"], "invalid_mode");

    let (status, body) = get_json(
        &url,
        &token,
        &format!("/api/workspaces/{id}/diff/patch?mode=bogus&project=A&path=base.txt"),
    );
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["error"]["code"], "invalid_mode");

    let (status, body) = get_json(
        &url,
        &token,
        &format!("/api/workspaces/{id}/diff/patch?mode=working&project=Missing&path=base.txt"),
    );
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["error"]["code"], "project_not_found");

    let (status, body) = get_json(&url, &token, &format!("/api/workspaces/{id}/diff"));
    assert_eq!(status, 200, "{body}");
    assert!(body["files"].is_array());
    assert!(body["errors"].is_array());
    assert!(body["bases"].is_array());

    clear_base_fields(&fixture.registry());
    git(&repo, &["checkout", "-q", "--detach"]);
    git(&repo, &["branch", "-D", "main"]);
    let (status, body) = get_json(
        &url,
        &token,
        &format!("/api/workspaces/{id}/diff/patch?mode=base&project=A&path=base.txt"),
    );
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["error"]["code"], "base_unavailable");
}
