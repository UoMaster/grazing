mod common;

use common::*;
use serde_json::Value;
use std::fs;

fn preview(home: &std::path::Path, args: &[&str]) -> Value {
    let output = grazing(home)
        .args(["api", "build-preview"])
        .args(args)
        .output()
        .unwrap();
    assert_success(&output);
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn create_preview_reports_plan_and_conflicts() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    fixture.repo("B");
    fs::write(fixture.parent.join("AGENTS.md"), "root\n").unwrap();
    let directory = fixture.parent.display().to_string();

    let value = preview(
        &fixture.home,
        &[
            "--mode",
            "create",
            "--directory",
            &directory,
            "--name",
            "demo",
            "--intent",
            "try it",
            "--project",
            "A",
            "--base",
            "A=main",
            "--project",
            "B",
            "--base",
            "B=main",
        ],
    );
    assert_eq!(value["workspace"], "parent/demo");
    assert_eq!(value["branch"], "demo");
    assert_eq!(value["intent"], "try it");
    assert!(
        value["path"]
            .as_str()
            .unwrap()
            .replace('\\', "/")
            .ends_with("parent/demo")
    );
    assert!(value["agents"].as_str().unwrap().ends_with("AGENTS.md"));
    assert!(value["conflicts"].as_array().unwrap().is_empty());
    assert_eq!(value["projects"][0]["name"], "A");
    assert_eq!(value["projects"][0]["base"], "main");
    assert!(
        value["projects"][0]["worktree"]
            .as_str()
            .unwrap()
            .replace('\\', "/")
            .ends_with("demo/A")
    );

    git(&a, &["branch", "demo"]);
    let value = preview(
        &fixture.home,
        &[
            "--mode",
            "create",
            "--directory",
            &directory,
            "--name",
            "demo",
            "--project",
            "A",
            "--base",
            "A=missing",
        ],
    );
    let conflicts = value["conflicts"].as_array().unwrap();
    assert!(
        conflicts
            .iter()
            .any(|conflict| conflict["code"] == "branch_exists"
                && conflict["project"] == "A"
                && conflict["branch"] == "demo")
    );
    assert!(
        conflicts
            .iter()
            .any(|conflict| conflict["code"] == "base_missing"
                && conflict["project"] == "A"
                && conflict["branch"] == "missing")
    );

    fs::create_dir_all(fixture.workspace("parent/demo")).unwrap();
    let value = preview(
        &fixture.home,
        &[
            "--mode",
            "create",
            "--directory",
            &directory,
            "--name",
            "demo",
            "--project",
            "B",
            "--base",
            "B=main",
        ],
    );
    assert!(
        value["conflicts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|conflict| conflict["code"] == "workspace_exists")
    );
}

#[test]
fn add_preview_reports_workspace_path_and_conflicts() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");
    assert_success(&run_create(&fixture, "base-ws", &["--project", "A"]));
    let workspace = fixture.workspace("parent/base-ws");
    let directory = fixture.parent.display().to_string();

    let value = preview(
        &fixture.home,
        &[
            "--mode",
            "add",
            "--workspace",
            "parent/base-ws",
            "--directory",
            &directory,
            "--project",
            "B",
            "--base",
            "B=main",
        ],
    );
    assert_eq!(value["workspace"], "parent/base-ws");
    assert_eq!(value["branch"], "base-ws");
    assert_eq!(value["projects"][0]["name"], "B");
    assert_eq!(value["projects"][0]["base"], "main");
    assert!(
        value["projects"][0]["worktree"]
            .as_str()
            .unwrap()
            .replace('\\', "/")
            .ends_with("base-ws/B")
    );
    assert!(value["conflicts"].as_array().unwrap().is_empty());

    fs::create_dir_all(workspace.join("B")).unwrap();
    git(&b, &["branch", "base-ws"]);
    let value = preview(
        &fixture.home,
        &[
            "--mode",
            "add",
            "--workspace",
            "parent/base-ws",
            "--directory",
            &directory,
            "--project",
            "B",
            "--base",
            "B=main",
        ],
    );
    let conflicts = value["conflicts"].as_array().unwrap();
    assert!(
        conflicts
            .iter()
            .any(|conflict| conflict["code"] == "dest_exists")
    );
    assert!(
        conflicts
            .iter()
            .any(|conflict| conflict["code"] == "branch_exists")
    );

    let value = preview(
        &fixture.home,
        &[
            "--mode",
            "add",
            "--workspace",
            "parent/base-ws",
            "--directory",
            &directory,
            "--project",
            "A",
            "--base",
            "A=main",
        ],
    );
    assert!(
        value["conflicts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|conflict| conflict["code"] == "project_in_workspace")
    );
    let _ = a;
}
