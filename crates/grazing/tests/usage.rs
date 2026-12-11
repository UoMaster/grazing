mod common;

use serde_json::Value;

#[test]
fn usage_reports_runtime_and_workspace_disk() {
    let fixture = common::Fixture::new();
    fixture.repo("api");
    fixture.repo("web");
    let created = common::run_create(
        &fixture,
        "usage-check",
        &["--project", "api", "--project", "web"],
    );
    common::assert_success(&created);

    let output = common::grazing(&fixture.home)
        .arg("usage")
        .arg("--json")
        .output()
        .unwrap();
    common::assert_success(&output);
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();

    let processes = value["runtime"]["processes"].as_array().unwrap();
    assert!(!processes.is_empty());
    assert!(value["runtime"]["rss"].as_u64().unwrap() > 0);
    assert!(value["memory"]["total"].as_u64().is_some());
    assert_eq!(value["workspaces"].as_u64(), Some(1));
    assert_eq!(value["projects"].as_u64(), Some(2));

    let workspaces = value["disk"]["workspaces"].as_array().unwrap();
    assert_eq!(workspaces.len(), 1);
    assert_eq!(workspaces[0]["reference"], "parent/usage-check");
    assert_eq!(workspaces[0]["present"], true);
    assert!(workspaces[0]["bytes"].as_u64().unwrap() > 0);
    assert!(value["disk"]["total"].as_u64().unwrap() > 0);
}

#[test]
fn usage_without_workspaces_still_prints_metrics() {
    let fixture = common::Fixture::new();
    let output = common::grazing(&fixture.home)
        .arg("usage")
        .output()
        .unwrap();
    common::assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("runtime"), "{stdout}");
    assert!(stdout.contains("disk"), "{stdout}");
    assert!(stdout.contains("no workspaces yet"), "{stdout}");
}
