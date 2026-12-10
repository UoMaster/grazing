mod common;
use common::*;
use serde_json::Value;
use std::fs;

#[test]
fn first_command_initializes_the_registry() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert!(!fixture.home.join(".grazing/workspace.json").exists());

    let output = grazing(&fixture.home)
        .args(["doctor", "--dir"])
        .arg(&fixture.parent)
        .output()
        .unwrap();
    assert_success(&output);
    let registry = read_registry(&fixture);
    assert_eq!(registry["version"], 1);
    assert_eq!(registry["workspaces"].as_array().unwrap().len(), 0);

    fs::remove_file(fixture.home.join(".grazing/workspace.json")).unwrap();
    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(fixture.home.join(".grazing/workspace.json").is_file());
}

#[test]
fn registry_rebuilds_from_existing_workspaces() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("C");
    assert_success(&run_create(
        &fixture,
        "rebuild",
        &["--project", "A", "--project", "C", "--base", "main"],
    ));
    let before = read_registry(&fixture);
    let id = registry_record(&before, "rebuild")["id"]
        .as_str()
        .unwrap()
        .to_string();
    fs::remove_file(fixture.home.join(".grazing/workspace.json")).unwrap();

    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let registry = read_registry(&fixture);
    let record = registry_record(&registry, "rebuild");
    assert_eq!(record["id"], id);
    assert_eq!(record["branch"], "rebuild");
    assert_eq!(record["projects"].as_array().unwrap().len(), 2);
    assert!(record["projects"][0]["base"].is_null());

    let output = grazing(&fixture.home)
        .args(["ws", "show", "rebuild", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["id"], id);
    assert!(json["projects"][0]["base"].is_null());
}

#[test]
fn registry_recovers_from_a_corrupt_file() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "corrupt", &["--project", "A"]));
    let before = read_registry(&fixture);
    let id = registry_record(&before, "corrupt")["id"]
        .as_str()
        .unwrap()
        .to_string();

    fs::write(fixture.home.join(".grazing/workspace.json"), "not json").unwrap();
    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("rebuilt"), "{stderr}");

    let registry = read_registry(&fixture);
    let record = registry_record(&registry, "corrupt");
    assert_eq!(record["id"], id);
    assert_eq!(record["branch"], "corrupt");
    assert!(record["projects"][0]["base"].is_null());

    let backups = fs::read_dir(fixture.home.join(".grazing"))
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("workspace.corrupt-")
        })
        .count();
    assert_eq!(backups, 1);
}

#[test]
fn registry_imports_legacy_workspace_metadata() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    fixture.branch(&a, "dev", "dev.txt");
    assert_success(&run_create(
        &fixture,
        "legacy-meta",
        &["--project", "A", "--base", "dev"],
    ));

    let workspace = fixture.home.join(".grazing/workspace/parent/legacy-meta");
    fs::write(
        workspace.join(".grazing.json"),
        r#"{"id":"aaaaaaaaaaaa","projects":[{"name":"A","base":"dev"}]}"#,
    )
    .unwrap();
    fs::remove_file(fixture.home.join(".grazing/workspace.json")).unwrap();

    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let registry = read_registry(&fixture);
    let record = registry_record(&registry, "legacy-meta");
    assert_eq!(record["id"], "aaaaaaaaaaaa");
    assert_eq!(record["projects"][0]["base"], "dev");
    assert!(!workspace.join(".grazing.json").exists());
}
