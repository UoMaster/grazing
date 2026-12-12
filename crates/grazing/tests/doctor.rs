mod common;
use common::*;
use serde_json::Value;
use std::fs;
use std::process::Command;

#[test]
fn doctor_reports_only_git_projects() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("C");
    fs::create_dir_all(fixture.parent.join("B")).unwrap();
    let empty = fixture.parent.join("D");
    fs::create_dir_all(&empty).unwrap();
    let output = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(&empty)
        .env("GIT_CONFIG_GLOBAL", git_config_path())
        .env("GIT_CONFIG_SYSTEM", git_config_path())
        .output()
        .unwrap();
    assert!(output.status.success());

    let output = grazing(&fixture.home)
        .args(["doctor", "--json", "--dir"])
        .arg(&fixture.parent)
        .output()
        .unwrap();
    assert_success(&output);

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 3);
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[1]["name"], "C");
    assert_eq!(projects[2]["name"], "D");
    assert_eq!(projects[0]["branch"], "main");
    assert_eq!(projects[0]["changes"], 0);
    assert_eq!(projects[0]["has_commits"], true);
    assert_eq!(projects[2]["has_commits"], false);
    assert!(projects.iter().all(|project| project["name"] != "B"));
}
