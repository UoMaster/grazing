mod common;

use common::*;
use serde_json::Value;
use std::fs;

#[test]
fn diff_reports_working_tree_changes() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "changes",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.home.join(".grazing/workspace/parent/changes");
    fs::write(workspace.join("A/base.txt"), "A changed\n").unwrap();
    fs::write(workspace.join("B/base.txt"), "B changed\n").unwrap();

    let output = grazing(&fixture.home)
        .current_dir(&workspace)
        .args(["diff", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspace"], "parent/changes");
    assert_eq!(json["mode"], "working");
    assert_eq!(json["totals"]["projects"], 2);
    assert_eq!(json["totals"]["files"], 2);
    assert_eq!(json["totals"]["additions"], 2);
    assert_eq!(json["totals"]["deletions"], 2);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[0]["files"][0]["path"], "base.txt");
    assert_eq!(projects[0]["files"][0]["additions"], 1);
    assert_eq!(projects[0]["files"][0]["deletions"], 1);
    assert!(
        projects[0]["patch"]
            .as_str()
            .unwrap()
            .contains("+A changed")
    );
    assert_eq!(projects[1]["name"], "B");
    assert_eq!(projects[1]["files"][0]["path"], "base.txt");
}

#[test]
fn diff_supports_staged_base_and_name_only() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "modes",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.home.join(".grazing/workspace/parent/modes");
    fs::write(workspace.join("A/base.txt"), "staged\n").unwrap();
    git(&workspace.join("A"), &["add", "base.txt"]);
    fs::write(workspace.join("B/base.txt"), "unstaged\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/modes", "--staged", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["mode"], "staged");
    assert_eq!(json["totals"]["projects"], 1);
    assert_eq!(json["projects"][0]["name"], "A");
    assert_eq!(json["projects"][1]["files"].as_array().unwrap().len(), 0);

    commit_file(
        &workspace.join("A"),
        "feature.txt",
        "feature\n",
        "add feature",
    );
    fs::write(workspace.join("A/base.txt"), "base changed\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/modes", "--base", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["mode"], "base");
    let files = json["projects"][0]["files"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    assert!(files.iter().any(|file| file["path"] == "feature.txt"));

    let output = grazing(&fixture.home)
        .args(["diff", "parent/modes", "--base", "--name-only"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("== A"), "{stdout}");
    assert!(stdout.contains("base.txt"), "{stdout}");
    assert!(stdout.contains("feature.txt"), "{stdout}");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/modes", "--stat"])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("file changed"), "{stdout}");
}

#[test]
fn diff_filters_and_reports_unknown_projects() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "filter",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.home.join(".grazing/workspace/parent/filter");
    fs::write(workspace.join("A/base.txt"), "changed\n").unwrap();
    fs::write(workspace.join("B/other.txt"), "changed\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["diff", "parent/filter", "-p", "A", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"].as_array().unwrap().len(), 1);
    assert_eq!(json["projects"][0]["name"], "A");

    let output = grazing(&fixture.home)
        .args(["diff", "parent/filter", "-p", "missing"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("is not in workspace"), "{stderr}");
}
