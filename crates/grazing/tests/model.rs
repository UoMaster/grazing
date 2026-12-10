mod common;

use common::*;
use serde_json::Value;
use std::fs;

#[test]
fn model_login_stores_a_private_config_and_status_masks_the_key() {
    let fixture = Fixture::new();
    let mut server = MockServer::start(
        r#"{"object":"list","data":[{"id":"deepseek-flash"},{"id":"deepseek-v4-pro"}]}"#,
    );
    let output = grazing(&fixture.home)
        .args([
            "model",
            "login",
            "--base-url",
            server.url(),
            "--api-key",
            "sk-test-1234567890",
            "--json",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let requests = server.requests();
    server.finish();
    assert!(
        requests[0]
            .to_lowercase()
            .contains("authorization: bearer sk-test-1234567890"),
        "{}",
        requests[0]
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("sk-test-1234567890"));
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["provider"], "deepseek");
    assert_eq!(json["model"], "deepseek-flash");

    let path = fixture.home.join(".grazing/model.config.json");
    assert!(path.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    let config: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(config["active"], "deepseek");
    assert_eq!(config["providers"][0]["api_key"], "sk-test-1234567890");
    assert_eq!(config["providers"][0]["model"], "deepseek-flash");
    assert!(!fixture.home.join(".grazing/workspace.json").exists());

    let status = grazing(&fixture.home)
        .args(["model", "status"])
        .output()
        .unwrap();
    assert_success(&status);
    let status_stdout = String::from_utf8_lossy(&status.stdout);
    assert!(status_stdout.contains("sk-t...7890"), "{status_stdout}");
    assert!(!status_stdout.contains("sk-test-1234567890"));
    assert!(!fixture.home.join(".grazing/workspace.json").exists());

    let status = grazing(&fixture.home)
        .args(["model", "status", "--json"])
        .output()
        .unwrap();
    assert_success(&status);
    let status: Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status["configured"], true);
    assert_eq!(status["api_key"], "sk-t...7890");
}

#[test]
fn model_logout_removes_credentials() {
    let fixture = Fixture::new();
    write_model_config(&fixture.home, "https://api.deepseek.com", "deepseek-flash");
    let path = fixture.home.join(".grazing/model.config.json");
    assert!(path.is_file());

    let output = grazing(&fixture.home)
        .args(["model", "logout", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["removed"], true);
    assert_eq!(json["provider"], "deepseek");
    assert!(!path.exists());

    let status = grazing(&fixture.home)
        .args(["model", "status", "--json"])
        .output()
        .unwrap();
    assert_success(&status);
    let status: Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status["configured"], false);
}

#[test]
fn model_status_reports_no_config() {
    let fixture = Fixture::new();
    let output = grazing(&fixture.home)
        .args(["model", "status", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["configured"], false);
    assert!(!fixture.home.join(".grazing/workspace.json").exists());
}

#[test]
fn model_login_accepts_an_explicit_model() {
    let fixture = Fixture::new();
    let mut server = MockServer::start(
        r#"{"object":"list","data":[{"id":"deepseek-flash"},{"id":"deepseek-v4-pro"}]}"#,
    );
    let output = grazing(&fixture.home)
        .args([
            "model",
            "login",
            "--base-url",
            server.url(),
            "--api-key",
            "sk-test-1234567890",
            "--model",
            "deepseek-v4-pro",
            "--json",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    server.finish();
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["model"], "deepseek-v4-pro");
    let config: Value = serde_json::from_str(
        &fs::read_to_string(fixture.home.join(".grazing/model.config.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(config["providers"][0]["model"], "deepseek-v4-pro");
}

#[test]
fn model_login_rejects_an_unknown_model() {
    let fixture = Fixture::new();
    let mut server = MockServer::start(
        r#"{"object":"list","data":[{"id":"deepseek-flash"},{"id":"deepseek-v4-pro"}]}"#,
    );
    let output = grazing(&fixture.home)
        .args([
            "model",
            "login",
            "--base-url",
            server.url(),
            "--api-key",
            "sk-test-1234567890",
            "--model",
            "not-a-model",
        ])
        .output()
        .unwrap();
    server.finish();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("not available"), "{stderr}");
    assert!(!fixture.home.join(".grazing/model.config.json").exists());
}

#[test]
fn model_login_requires_a_key_without_a_terminal() {
    let fixture = Fixture::new();
    let output = grazing(&fixture.home)
        .args([
            "model",
            "login",
            "--base-url",
            "http://127.0.0.1:1",
            "--model",
            "deepseek-flash",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("missing DeepSeek API key"), "{stderr}");
    assert!(!fixture.home.join(".grazing/model.config.json").exists());
}

#[test]
fn model_login_reports_a_rejected_key() {
    let fixture = Fixture::new();
    let mut server = MockServer::start_status(401, r#"{"error":{"message":"invalid key"}}"#);
    let output = grazing(&fixture.home)
        .args([
            "model",
            "login",
            "--base-url",
            server.url(),
            "--api-key",
            "sk-test-1234567890",
        ])
        .output()
        .unwrap();
    server.finish();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("rejected the API key"), "{stderr}");
    assert!(!fixture.home.join(".grazing/model.config.json").exists());
}
