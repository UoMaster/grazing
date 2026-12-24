mod common;
use common::*;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn backup_path(fixture: &Fixture) -> PathBuf {
    fixture.registry().with_file_name("workspace.json.bak")
}

fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn add_origin(fixture: &Fixture, repo: &Path) {
    let remote = fixture.temp().join("origin.git");
    let output = Command::new("git")
        .args(["init", "--bare", "-q"])
        .arg(&remote)
        .output()
        .unwrap();
    assert!(output.status.success());
    let url = remote.to_string_lossy().to_string();
    git(repo, &["remote", "add", "origin", &url]);
    git(repo, &["push", "-q", "-u", "origin", "main"]);
    let output = Command::new("git")
        .args(["--git-dir"])
        .arg(&remote)
        .args(["symbolic-ref", "HEAD", "refs/heads/main"])
        .output()
        .unwrap();
    assert!(output.status.success());
}

#[test]
fn first_command_initializes_the_registry() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert!(!fixture.registry().exists());

    let output = grazing(&fixture.home)
        .args(["doctor", "--dir"])
        .arg(&fixture.parent)
        .output()
        .unwrap();
    assert_success(&output);
    let registry = read_registry(&fixture);
    assert_eq!(registry["version"], 1);
    assert_eq!(registry["workspaces"].as_array().unwrap().len(), 0);
    assert!(backup_path(&fixture).is_file());

    fs::remove_file(fixture.registry()).unwrap();
    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(fixture.registry().is_file());
    assert!(backup_path(&fixture).is_file());
}

#[test]
fn registry_rebuilds_from_existing_workspaces_without_recovery_data() {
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
    fs::remove_file(fixture.registry()).unwrap();
    fs::remove_file(backup_path(&fixture)).unwrap();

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
    assert_success(&run_create(
        &fixture,
        "corrupt",
        &[
            "--project",
            "A",
            "--base",
            "main",
            "--intent",
            "keep intent",
        ],
    ));
    let before = read_registry(&fixture);
    let id = registry_record(&before, "corrupt")["id"]
        .as_str()
        .unwrap()
        .to_string();
    let base_oid = registry_record(&before, "corrupt")["projects"][0]["base_oid"]
        .as_str()
        .unwrap()
        .to_string();

    fs::write(fixture.registry(), "not json").unwrap();
    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let stderr = flat(&String::from_utf8_lossy(&output.stderr));
    assert!(
        stderr.contains("restored workspace registry from backup"),
        "{stderr}"
    );

    let registry = read_registry(&fixture);
    let record = registry_record(&registry, "corrupt");
    assert_eq!(record["id"], id);
    assert_eq!(record["branch"], "corrupt");
    assert_eq!(record["intent"], "keep intent");
    assert_eq!(record["projects"][0]["base"], "main");
    assert_eq!(record["projects"][0]["base_oid"], base_oid);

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
fn registry_recovers_invalid_truncated_empty_and_missing_primary() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    add_origin(&fixture, &repo);
    assert_success(&run_create(
        &fixture,
        "recovered",
        &[
            "--project",
            "A",
            "--base",
            "main",
            "--intent",
            "keep intent",
        ],
    ));
    let before = read_registry(&fixture);
    let id = registry_record(&before, "recovered")["id"]
        .as_str()
        .unwrap()
        .to_string();
    let project = &registry_record(&before, "recovered")["projects"][0];
    let base_oid = project["base_oid"].as_str().unwrap().to_string();
    assert_eq!(project["base_upstream"], "origin/main");
    let worktree = fixture.workspace("parent/recovered").join("A");
    commit_file(&worktree, "feature.txt", "feature\n", "feature");
    fs::write(worktree.join("new.txt"), "new\n").unwrap();

    let valid = fs::read_to_string(fixture.registry()).unwrap();
    for corrupted in [
        Some("not json".to_string()),
        Some(valid[..valid.len() / 2].to_string()),
        Some(String::new()),
        None,
    ] {
        match corrupted {
            Some(text) => fs::write(fixture.registry(), text).unwrap(),
            None => fs::remove_file(fixture.registry()).unwrap(),
        }
        let output = grazing(&fixture.home)
            .args(["diff", "parent/recovered", "--base", "--json"])
            .output()
            .unwrap();
        assert_success(&output);
        let stderr = flat(&String::from_utf8_lossy(&output.stderr));
        assert!(
            stderr.contains("restored workspace registry from backup"),
            "{stderr}"
        );
        let json: Value = serde_json::from_slice(&output.stdout).unwrap();
        let project = &json["projects"][0];
        assert!(project["error"].is_null(), "{}", project["error"]);
        assert_eq!(project["resolved_base"]["recorded"], "main");
        let paths = project["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| file["path"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(paths, vec!["feature.txt", "new.txt"]);

        let output = grazing(&fixture.home)
            .args(["status", "parent/recovered", "--json"])
            .output()
            .unwrap();
        assert_success(&output);
        let status: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(status["projects"][0]["base"], "main");
        assert_eq!(status["projects"][0]["resolved_base"]["recorded"], "main");

        let output = grazing(&fixture.home)
            .args(["api", "diff", "parent/recovered", "--mode", "base"])
            .output()
            .unwrap();
        assert_success(&output);
        let api: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(api["bases"][0]["resolved"]["recorded"], "main");
        assert_eq!(api["bases"][0]["resolved"]["ref_name"], "origin/main");

        let registry = read_registry(&fixture);
        let record = registry_record(&registry, "recovered");
        assert_eq!(record["id"], id);
        assert_eq!(record["intent"], "keep intent");
        assert_eq!(record["projects"][0]["base_oid"], base_oid);
        assert_eq!(record["projects"][0]["base_upstream"], "origin/main");
        let backup: Value =
            serde_json::from_str(&fs::read_to_string(backup_path(&fixture)).unwrap()).unwrap();
        assert_eq!(registry_record(&backup, "recovered")["id"], id);
    }
}

#[test]
fn registry_rebuilds_when_primary_and_backup_are_unusable() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "broken", &["--project", "A"]));
    fs::write(fixture.registry(), "not json").unwrap();
    fs::write(backup_path(&fixture), "also not json").unwrap();
    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unusable"), "{stderr}");
    assert!(stderr.contains("rebuilt"), "{stderr}");
    assert!(read_registry(&fixture)["workspaces"].is_array());
    let backup: Value =
        serde_json::from_str(&fs::read_to_string(backup_path(&fixture)).unwrap()).unwrap();
    assert!(backup["workspaces"].is_array());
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

    let workspace = fixture.workspace("parent/legacy-meta");
    fs::write(
        workspace.join(".grazing.json"),
        r#"{"id":"aaaaaaaaaaaa","projects":[{"name":"A","base":"dev"}]}"#,
    )
    .unwrap();
    fs::remove_file(fixture.registry()).unwrap();
    fs::remove_file(backup_path(&fixture)).unwrap();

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

#[test]
fn registry_recovery_warning_reaches_api_snapshot() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "snapshot",
        &["--project", "A", "--base", "main"],
    ));
    fs::write(fixture.registry(), "{").unwrap();
    let output = grazing(&fixture.home)
        .args(["api", "snapshot"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let warnings = flat(
        &json["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item.as_str().unwrap())
            .collect::<Vec<_>>()
            .join(" "),
    );
    assert!(
        warnings.contains("restored workspace registry from backup"),
        "{warnings}"
    );
    let registry = read_registry(&fixture);
    assert_eq!(
        registry_record(&registry, "snapshot")["projects"][0]["base"],
        "main"
    );
}
