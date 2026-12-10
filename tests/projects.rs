mod common;

use common::*;
use serde_json::Value;
use std::fs;

#[test]
fn projects_lists_all_worktrees_and_filters_by_name() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "first",
        &["--project", "A", "--project", "B"],
    ));
    assert_success(&run_create(
        &fixture,
        "second",
        &["--project", "A", "--project", "B"],
    ));

    let output = grazing(&fixture.home)
        .args(["projects", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 4);
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[0]["workspace"], "parent/first");
    assert_eq!(projects[0]["branch"], "first");
    assert_eq!(projects[0]["status"], "clean");
    assert_eq!(projects[1]["name"], "A");
    assert_eq!(projects[1]["workspace"], "parent/second");
    assert_eq!(projects[2]["name"], "B");
    assert_eq!(projects[3]["name"], "B");

    let output = grazing(&fixture.home)
        .args(["projects", "a", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 2);
    assert!(projects.iter().all(|project| project["name"] == "A"));

    let output = grazing(&fixture.home)
        .args(["projects", "--workspace", "parent/second", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 2);
    assert!(
        projects
            .iter()
            .all(|project| project["workspace"] == "parent/second")
    );

    let output = grazing(&fixture.home)
        .args(["projects", "--workspace", "parent/second"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("WORKSPACE"), "{stdout}");
    assert!(stdout.contains("2 projects across 1 workspace"), "{stdout}");
}

#[test]
fn projects_reports_dirty_and_missing_status() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "status",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.home.join(".grazing/workspace/parent/status");
    fs::write(workspace.join("A/dirty.txt"), "x").unwrap();
    fs::remove_dir_all(workspace.join("B")).unwrap();

    let output = grazing(&fixture.home)
        .args(["projects", "--dirty", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[0]["status"], "1 change");
    assert_eq!(projects[0]["changes"], 1);

    let output = grazing(&fixture.home)
        .args(["projects", "--missing", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0]["name"], "B");
    assert_eq!(projects[0]["present"], false);
    assert_eq!(projects[0]["status"], "missing");
}

#[test]
fn projects_reports_an_empty_registry() {
    let fixture = Fixture::new();
    fixture.repo("A");

    let output = grazing(&fixture.home)
        .args(["projects", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"].as_array().unwrap().len(), 0);

    let output = grazing(&fixture.home).arg("projects").output().unwrap();
    assert_success(&output);
    assert!(String::from_utf8_lossy(&output.stdout).contains("No projects in any workspace yet."));
}
