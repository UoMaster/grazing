mod common;

use common::*;
use serde_json::{Value, json};

fn suggestion_response(names: &[&str]) -> String {
    let content = json!({ "names": names }).to_string();
    json!({
        "id": "chat",
        "object": "chat.completion",
        "choices": [
            {
                "index": 0,
                "message": { "role": "assistant", "content": content },
                "finish_reason": "stop"
            }
        ]
    })
    .to_string()
}

fn request_body(request: &str) -> Value {
    let body = request.split("\r\n\r\n").nth(1).unwrap();
    serde_json::from_str(body).unwrap()
}

#[test]
fn create_describe_picks_a_suggested_branch() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("C");
    let mut server = MockServer::start(&suggestion_response(&[
        "feat-passkey-login",
        "add-passkey-auth",
        "passkey-login-flow",
    ]));
    write_model_config(&fixture.home, server.url(), "deepseek-flash");

    let output = grazing(&fixture.home)
        .args([
            "create",
            "--describe",
            "add passkey login",
            "--pick",
            "2",
            "--dir",
        ])
        .arg(&fixture.parent)
        .args(["--project", "A", "--project", "C", "--yes", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let requests = server.requests();
    server.finish();

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["branch"], "add-passkey-auth");
    assert_eq!(json["projects"][1]["branch"], "add-passkey-auth");
    let workspace = fixture
        .home
        .join(".grazing/workspace/parent/add-passkey-auth");
    assert!(workspace.join("A/base.txt").is_file());
    assert!(workspace.join("C/base.txt").is_file());

    let body = request_body(&requests[0]);
    assert_eq!(body["model"], "deepseek-flash");
    assert_eq!(body["thinking"]["type"], "disabled");
    assert_eq!(body["response_format"]["type"], "json_object");
    assert_eq!(body["stream"], false);
    let user = body["messages"][1]["content"].as_str().unwrap();
    assert!(user.contains("add passkey login"), "{user}");
    assert!(user.contains("Projects: A, C"), "{user}");
    assert!(user.contains("main"), "{user}");
}

#[test]
fn create_describe_uses_the_first_suggestion_by_default() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let mut server = MockServer::start(&suggestion_response(&[
        "add-search",
        "search-index",
        "feat-search",
    ]));
    write_model_config(&fixture.home, server.url(), "deepseek-v4-pro");

    let output = grazing(&fixture.home)
        .args(["create", "--describe", "add full text search", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A", "--yes", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    server.finish();
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["branch"], "add-search");
}

#[test]
fn create_describe_rejects_an_out_of_range_pick() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let mut server = MockServer::start(&suggestion_response(&["add-search", "search-index"]));
    write_model_config(&fixture.home, server.url(), "deepseek-flash");

    let output = grazing(&fixture.home)
        .args([
            "create",
            "--describe",
            "add full text search",
            "--pick",
            "3",
            "--dir",
        ])
        .arg(&fixture.parent)
        .args(["--project", "A", "--yes"])
        .output()
        .unwrap();
    server.finish();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("suggestion 3 is not available"), "{stderr}");
    assert!(
        !fixture
            .home
            .join(".grazing/workspace/parent/add-search")
            .exists()
    );
}

#[test]
fn create_pick_requires_describe() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let output = grazing(&fixture.home)
        .args(["create", "manual-name", "--pick", "2", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--pick can only be used with --describe"),
        "{stderr}"
    );

    let output = grazing(&fixture.home)
        .args(["create", "--pick", "2", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--pick can only be used with --describe"),
        "{stderr}"
    );
}

#[test]
fn create_describe_requires_a_configured_model() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let output = grazing(&fixture.home)
        .args(["create", "--describe", "add full text search", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A", "--yes"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("no model configured"), "{stderr}");
}

#[test]
fn create_describe_reports_a_rejected_key() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let mut server = MockServer::start_status(401, r#"{"error":{"message":"invalid key"}}"#);
    write_model_config(&fixture.home, server.url(), "deepseek-flash");
    let output = grazing(&fixture.home)
        .args(["create", "--describe", "add full text search", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A", "--yes"])
        .output()
        .unwrap();
    server.finish();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("rejected the API key"), "{stderr}");
}

#[test]
fn create_describe_records_the_intent_and_ws_shows_it() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let mut server = MockServer::start(&suggestion_response(&[
        "add-passkey-auth",
        "add-login",
        "passkey-login-flow",
    ]));
    write_model_config(&fixture.home, server.url(), "deepseek-flash");

    let output = grazing(&fixture.home)
        .args([
            "create",
            "--describe",
            "  add\n passkey   login  ",
            "--pick",
            "1",
            "--dir",
        ])
        .arg(&fixture.parent)
        .args(["--project", "A", "--yes", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    server.finish();

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["intent"], "add passkey login");
    assert_eq!(json["projects"][0]["branch"], "add-passkey-auth");

    let registry = read_registry(&fixture);
    let record = registry_record(&registry, "add-passkey-auth");
    assert_eq!(record["intent"], "add passkey login");

    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspaces"][0]["intent"], "add passkey login");

    let output = grazing(&fixture.home)
        .args(["ws", "show", "add-passkey-auth", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["intent"], "add passkey login");

    let output = grazing(&fixture.home)
        .args(["ws", "show", "add-passkey-auth"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("intent     add passkey login"), "{stdout}");

    let output = grazing(&fixture.home).arg("ws").output().unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("↳ add passkey login"), "{stdout}");
}

#[test]
fn add_preserves_the_workspace_intent() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    let mut server = MockServer::start(&suggestion_response(&["add-passkey-auth"]));
    write_model_config(&fixture.home, server.url(), "deepseek-flash");

    let output = grazing(&fixture.home)
        .args([
            "create",
            "--describe",
            "add passkey login",
            "--pick",
            "1",
            "--dir",
        ])
        .arg(&fixture.parent)
        .args(["--project", "A", "--base", "main", "--yes", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    server.finish();

    let output = run_add(
        &fixture,
        Some("add-passkey-auth"),
        &["--project", "B", "--base", "main", "--yes", "--json"],
        None,
    );
    assert_success(&output);

    let output = grazing(&fixture.home)
        .args(["ws", "show", "add-passkey-auth", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["intent"], "add passkey login");
}

#[test]
fn create_with_a_positional_name_has_no_intent() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let output = run_create(&fixture, "manual", &["--project", "A", "--json"]);
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(json["intent"].is_null());

    let registry = read_registry(&fixture);
    let record = registry_record(&registry, "manual");
    assert!(record["intent"].is_null());

    let output = grazing(&fixture.home)
        .args(["ws", "show", "manual"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("intent"), "{stdout}");
}

#[test]
fn create_describe_filters_invalid_and_existing_names() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let mut server = MockServer::start(&suggestion_response(&[
        "main",
        "新增支付回调",
        "feat/payment retry",
        "fix-payment-retry",
    ]));
    write_model_config(&fixture.home, server.url(), "deepseek-flash");
    let output = grazing(&fixture.home)
        .args(["create", "--describe", "fix payment retry", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A", "--yes", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    server.finish();
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["branch"], "feat-payment-retry");
}
