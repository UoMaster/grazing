mod common;

use common::*;
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::Stdio;
use std::time::{Duration, Instant};

#[test]
fn settings_cli_reads_and_writes_global_config() {
    let fixture = Fixture::new();
    let output = grazing(&fixture.home)
        .args(["settings", "--json"])
        .env("LANG", "zh_CN.UTF-8")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANGUAGE")
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["settings"]["language"], Value::Null);
    assert_eq!(json["effective_language"], "zh-CN");
    assert!(json["warnings"].as_array().unwrap().is_empty());
    let config = fixture.home.join(".grazing").join("settings.json");
    assert_eq!(json["config"].as_str().unwrap(), config.to_string_lossy());

    let output = grazing(&fixture.home)
        .args(["settings", "--language", "en", "--json"])
        .env("LANG", "zh_CN.UTF-8")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANGUAGE")
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["settings"]["language"], "en");
    assert_eq!(json["effective_language"], "en");
    let saved: Value = serde_json::from_str(&fs::read_to_string(&config).unwrap()).unwrap();
    assert_eq!(saved["version"], 1);
    assert_eq!(saved["language"], "en");

    let output = grazing(&fixture.home)
        .args(["settings", "--json"])
        .env("LANG", "zh_CN.UTF-8")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANGUAGE")
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["effective_language"], "en");

    let output = grazing(&fixture.home)
        .args(["settings", "--language", "system", "--json"])
        .env("LANG", "zh_CN.UTF-8")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANGUAGE")
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["settings"]["language"], Value::Null);
    assert_eq!(json["effective_language"], "zh-CN");

    fs::write(&config, "{broken").unwrap();
    let output = grazing(&fixture.home)
        .args(["settings", "--json"])
        .env("LANG", "en_US.UTF-8")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANGUAGE")
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["effective_language"], "en");
    assert!(!json["warnings"].as_array().unwrap().is_empty());

    let output = grazing(&fixture.home)
        .args(["settings", "--language", "fr"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown language"));
}

fn request(url: &str, token: &str, method: &str, path: &str, body: Option<&Value>) -> (u16, Value) {
    let body = body.map(|value| value.to_string()).unwrap_or_default();
    let mut stream = TcpStream::connect(url.trim_start_matches("http://")).unwrap();
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    let (head, payload) = response.split_once("\r\n\r\n").unwrap_or((&response, ""));
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    let value = serde_json::from_str(payload).unwrap_or(Value::Null);
    (status, value)
}

struct Core(std::process::Child);

impl Drop for Core {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn core_api_serves_settings_previews_and_removal_plans() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fs::write(fixture.parent.join("AGENTS.md"), "root instructions\n").unwrap();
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
    assert!(registration.is_file(), "core did not register");
    let value: Value = serde_json::from_str(&fs::read_to_string(&registration).unwrap()).unwrap();
    let url = value["url"].as_str().unwrap().to_string();
    let token = value["token"].as_str().unwrap().to_string();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if TcpStream::connect(url.trim_start_matches("http://")).is_ok() {
            break;
        }
        assert!(Instant::now() < deadline, "core did not listen");
        std::thread::sleep(Duration::from_millis(50));
    }

    let (status, settings) = request(&url, &token, "GET", "/api/settings", None);
    assert_eq!(status, 200, "{settings}");
    assert_eq!(settings["settings"]["language"], Value::Null);
    let (status, updated) = request(
        &url,
        &token,
        "PUT",
        "/api/settings",
        Some(&serde_json::json!({ "language": "zh-CN" })),
    );
    assert_eq!(status, 200, "{updated}");
    assert_eq!(updated["settings"]["language"], "zh-CN");
    assert_eq!(updated["effective_language"], "zh-CN");
    let saved = fixture.home.join(".grazing/settings.json");
    assert!(fs::read_to_string(&saved).unwrap().contains("\"zh-CN\""));

    let (status, preview) = request(
        &url,
        &token,
        "POST",
        "/api/build/preview",
        Some(&serde_json::json!({
            "mode": "create",
            "directory": fixture.parent.display().to_string(),
            "name": "preview",
            "intent": "demo intent",
            "projects": [{ "name": "A", "base": "main" }]
        })),
    );
    assert_eq!(status, 200, "{preview}");
    assert_eq!(preview["workspace"], "parent/preview");
    assert_eq!(preview["branch"], "preview");
    assert_eq!(preview["intent"], "demo intent");
    assert!(preview["agents"].as_str().unwrap().ends_with("AGENTS.md"));
    assert_eq!(preview["projects"][0]["base"], "main");
    assert!(
        preview["projects"][0]["worktree"]
            .as_str()
            .unwrap()
            .replace('\\', "/")
            .ends_with("parent/preview/A")
    );
    assert!(preview["conflicts"].as_array().unwrap().is_empty());

    assert_success(&run_create(
        &fixture,
        "preview",
        &["--project", "A", "--base", "main"],
    ));
    let snapshot = grazing(&fixture.home)
        .args(["api", "snapshot"])
        .output()
        .unwrap();
    assert_success(&snapshot);
    let snapshot: Value = serde_json::from_slice(&snapshot.stdout).unwrap();
    let workspace = snapshot["workspaces"][0]["id"].as_str().unwrap();
    let (status, plan) = request(
        &url,
        &token,
        "GET",
        &format!("/api/workspaces/{workspace}/removal-plan"),
        None,
    );
    assert_eq!(status, 200, "{plan}");
    assert_eq!(plan["workspace"], "parent/preview");
    assert_eq!(plan["projects"][0]["name"], "A");
    assert_eq!(plan["projects"][0]["changes"], 0);
    assert_eq!(plan["projects"][0]["unpushed"], 0);
    assert_eq!(plan["projects"][0]["unmerged"], 0);
    drop(core);
}
