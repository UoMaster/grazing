mod common;

use common::*;
use serde_json::Value;
use std::fs;

#[test]
fn path_prints_workspace_and_project_paths() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "paths",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.home.join(".grazing/workspace/parent/paths");

    let output = grazing(&fixture.home)
        .args(["path", "parent/paths"])
        .output()
        .unwrap();
    assert_success(&output);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        workspace.display().to_string()
    );

    let output = grazing(&fixture.home)
        .args(["path", "parent/paths", "-p", "A"])
        .output()
        .unwrap();
    assert_success(&output);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        workspace.join("A").display().to_string()
    );

    let output = grazing(&fixture.home)
        .current_dir(workspace.join("A"))
        .args(["path", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspace"], "parent/paths");
    assert_eq!(json["path"], workspace.display().to_string());
    assert_eq!(json["project"], Value::Null);
    assert_eq!(json["present"], true);

    let output = grazing(&fixture.home)
        .args(["path", "parent/paths", "-p", "missing"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("is not in workspace"), "{stderr}");
}

#[test]
fn path_reports_a_missing_workspace() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "gone", &["--project", "A"]));
    let workspace = fixture.home.join(".grazing/workspace/parent/gone");
    fs::remove_dir_all(&workspace).unwrap();

    let output = grazing(&fixture.home)
        .args(["path", "parent/gone", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["present"], false);

    let output = grazing(&fixture.home)
        .args(["path", "parent/gone"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("missing from disk"), "{stderr}");
}
