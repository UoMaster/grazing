mod common;
use common::*;
use serde_json::Value;
use std::fs;

#[test]
fn ws_lists_workspaces_with_stable_ids() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    fixture.repo("C");
    assert_success(&run_create(&fixture, "alpha", &["--project", "A"]));
    assert_success(&run_create(
        &fixture,
        "beta",
        &["--project", "B", "--project", "C"],
    ));
    fs::create_dir_all(
        fixture
            .home
            .join(".grazing/workspace/parent/not-a-workspace"),
    )
    .unwrap();

    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let workspaces = json["workspaces"].as_array().unwrap();
    assert_eq!(workspaces.len(), 2);
    assert_eq!(workspaces[0]["name"], "alpha");
    assert_eq!(workspaces[0]["parent"], "parent");
    assert_eq!(
        workspaces[0]["path"].as_str().unwrap(),
        fixture
            .home
            .join(".grazing/workspace/parent/alpha")
            .to_string_lossy()
            .as_ref()
    );
    assert_eq!(workspaces[0]["branches"][0], "alpha");
    assert_eq!(workspaces[0]["projects"][0], "A");
    assert_eq!(workspaces[1]["name"], "beta");
    assert_eq!(workspaces[1]["parent"], "parent");
    assert_eq!(workspaces[1]["branches"][0], "beta");
    assert_eq!(workspaces[1]["projects"][0], "B");
    assert_eq!(workspaces[1]["projects"][1], "C");
    let alpha_id = workspaces[0]["id"].as_str().unwrap();
    let beta_id = workspaces[1]["id"].as_str().unwrap();
    assert_eq!(alpha_id.len(), 12);
    assert_eq!(beta_id.len(), 12);
    assert_ne!(alpha_id, beta_id);
    assert!(
        workspaces
            .iter()
            .all(|workspace| workspace["name"] != "not-a-workspace")
    );

    let output = grazing(&fixture.home)
        .args(["ws", "ls", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspaces"][0]["id"], alpha_id);
    assert_eq!(json["workspaces"][1]["id"], beta_id);

    let output = grazing(&fixture.home)
        .args(["workspace", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspaces"].as_array().unwrap().len(), 2);

    let output = grazing(&fixture.home).arg("ws").output().unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("PARENT"));
    assert!(stdout.contains("WORKSPACE"));
    assert!(stdout.contains("alpha"));
    assert!(stdout.contains(alpha_id));
    assert!(stdout.contains("beta"));
    assert!(!stdout.contains("not-a-workspace"));
}

#[test]
fn ws_reports_an_empty_workspace_root() {
    let fixture = Fixture::new();

    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspaces"].as_array().unwrap().len(), 0);

    let output = grazing(&fixture.home).arg("ws").output().unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("No workspaces yet"));
    assert!(stdout.contains("grazing create uo-work-tree"));
    assert!(stdout.contains("~/.grazing/workspace"));
    assert!(!stdout.contains('\u{1b}'));
}

#[test]
fn ws_reports_mixed_branches() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "mixed",
        &["--project", "A", "--project", "B"],
    ));

    let worktree = fixture.home.join(".grazing/workspace/parent/mixed/B");
    git(&worktree, &["checkout", "-q", "-b", "other"]);

    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let workspace = &json["workspaces"][0];
    assert_eq!(workspace["parent"], "parent");
    let branches = workspace["branches"].as_array().unwrap();
    assert_eq!(branches.len(), 2);
    assert_eq!(branches[0], "mixed");
    assert_eq!(branches[1], "other");
    assert_eq!(workspace["projects"][0], "A");
    assert_eq!(workspace["projects"][1], "B");
}

#[test]
fn ws_lists_legacy_workspaces() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(&fixture, "legacy", &["--project", "A"]));

    let grouped = fixture.home.join(".grazing/workspace/parent/legacy");
    let legacy = fixture.home.join(".grazing/workspace/legacy");
    fs::rename(&grouped, &legacy).unwrap();
    fs::remove_file(fixture.home.join(".grazing/workspace.json")).unwrap();

    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let workspaces = json["workspaces"].as_array().unwrap();
    assert_eq!(workspaces.len(), 1);
    assert_eq!(workspaces[0]["name"], "legacy");
    assert!(workspaces[0]["parent"].is_null());
    assert_eq!(workspaces[0]["projects"][0], "A");
    let id = workspaces[0]["id"].as_str().unwrap().to_string();

    let registry = read_registry(&fixture);
    let record = registry_record(&registry, "legacy");
    assert_eq!(record["id"], id);
    assert_eq!(record["branch"], "legacy");
    assert_eq!(record["projects"][0]["name"], "A");
    assert!(record["projects"][0]["base"].is_null());

    let output = run_add(&fixture, Some("legacy"), &["--project", "B"], None);
    assert_success(&output);
    assert!(legacy.join("B").is_dir());
    assert!(legacy.join("A").is_dir());

    let output = grazing(&fixture.home).arg("ws").output().unwrap();
    assert_success(&output);
    assert!(String::from_utf8_lossy(&output.stdout).contains("legacy"));
}

#[test]
fn ws_reconciles_unregistered_workspaces() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "orphan", &["--project", "A"]));

    let path = fixture.home.join(".grazing/workspace.json");
    let mut registry = read_registry(&fixture);
    registry["workspaces"] = Value::Array(Vec::new());
    fs::write(&path, serde_json::to_string_pretty(&registry).unwrap()).unwrap();

    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let workspaces = json["workspaces"].as_array().unwrap();
    assert_eq!(workspaces.len(), 1);
    assert_eq!(workspaces[0]["name"], "orphan");

    let registry = read_registry(&fixture);
    assert_eq!(registry["workspaces"].as_array().unwrap().len(), 1);
    assert_eq!(
        registry_record(&registry, "orphan")["projects"][0]["name"],
        "A"
    );
}

#[test]
fn ws_show_reports_workspace_details() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let c = fixture.repo("C");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&c, "release", "release.txt");

    let output = run_create(
        &fixture,
        "uo-work-tree",
        &[
            "--project",
            "A",
            "--project",
            "C",
            "--base",
            "A=dev",
            "--base",
            "C=release",
            "--json",
        ],
    );
    assert_success(&output);
    let create_json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let id = create_json["id"].as_str().unwrap().to_string();
    let workspace = fixture.home.join(".grazing/workspace/parent/uo-work-tree");
    fs::write(workspace.join("A/untracked.txt"), "x").unwrap();

    let output = grazing(&fixture.home)
        .args(["ws", "show", "parent/uo-work-tree", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["id"], id);
    assert_eq!(json["reference"], "parent/uo-work-tree");
    assert_eq!(json["branch"], "uo-work-tree");
    assert_eq!(
        json["source"].as_str().unwrap(),
        fs::canonicalize(&fixture.parent)
            .unwrap()
            .to_string_lossy()
            .as_ref()
    );
    assert_eq!(json["agents"], false);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 2);
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[0]["base"], "dev");
    assert_eq!(projects[0]["branch"], "uo-work-tree");
    assert_eq!(projects[0]["present"], true);
    assert_eq!(projects[0]["changes"], 1);
    assert_eq!(projects[1]["name"], "C");
    assert_eq!(projects[1]["base"], "release");
    assert_eq!(projects[1]["changes"], 0);

    let output = grazing(&fixture.home)
        .args(["ws", "show", &id])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("workspace  parent/uo-work-tree"));
    assert!(stdout.contains("dev"));
    assert!(stdout.contains("1 change"));
    assert!(stdout.contains("clean"));

    let output = grazing(&fixture.home)
        .args(["ws", "show", "uo-work-tree", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["id"], id);

    let output = grazing(&fixture.home)
        .args(["ws", "show", "--json"])
        .current_dir(workspace.join("A"))
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["id"], id);

    fs::remove_dir_all(workspace.join("C")).unwrap();
    let output = grazing(&fixture.home)
        .args(["ws", "show", "parent/uo-work-tree", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let missing = json["projects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|project| project["name"] == "C")
        .unwrap();
    assert_eq!(missing["present"], false);
    assert!(missing["branch"].is_null());
}
