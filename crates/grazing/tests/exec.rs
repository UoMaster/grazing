#![cfg(unix)]

mod common;

use common::*;
use serde_json::Value;
use std::collections::HashSet;
use std::fs;

#[test]
fn exec_runs_in_every_project_and_captures_json() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "run",
        &["--project", "A", "--project", "B"],
    ));

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/run",
            "--json",
            "--",
            "sh",
            "-c",
            "echo $GRAZING_PROJECT",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspace"], "parent/run");
    assert_eq!(json["branch"], "run");
    assert_eq!(json["command"][0], "sh");
    assert_eq!(json["shell"], false);
    assert_eq!(json["summary"]["projects"], 2);
    assert_eq!(json["summary"]["ok"], 2);
    assert_eq!(json["summary"]["failed"], 0);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects[0]["project"], "A");
    assert_eq!(projects[0]["exit_code"], 0);
    assert_eq!(projects[0]["timed_out"], false);
    assert_eq!(projects[0]["stdout"], "A\n");
    assert_eq!(projects[0]["stderr"], "");
    assert_eq!(projects[1]["project"], "B");
    assert_eq!(projects[1]["stdout"], "B\n");
}

#[test]
fn exec_reports_failures_without_the_error_panel() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "fail",
        &["--project", "A", "--project", "B"],
    ));

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/fail",
            "--json",
            "--",
            "sh",
            "-c",
            "exit 7",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["failed"], 2);
    assert_eq!(json["summary"]["ok"], 0);
    assert_eq!(json["projects"][0]["exit_code"], 7);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("Something went wrong"), "{stderr}");
}

#[test]
fn exec_filters_projects_and_changed_worktrees() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "filter",
        &["--project", "A", "--project", "B"],
    ));
    let workspace = fixture.home.join(".grazing/workspace/parent/filter");
    fs::write(workspace.join("A/dirty.txt"), "dirty\n").unwrap();

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/filter",
            "--changed",
            "--json",
            "--",
            "sh",
            "-c",
            "echo $GRAZING_PROJECT",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0]["project"], "A");

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/filter",
            "-p",
            "B",
            "--json",
            "--",
            "sh",
            "-c",
            "echo $GRAZING_PROJECT",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0]["project"], "B");
}

#[test]
fn exec_reports_no_changes() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "clean", &["--project", "A"]));

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/clean",
            "--changed",
            "--json",
            "--",
            "sh",
            "-c",
            "echo unexpected",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"].as_array().unwrap().len(), 0);
    assert_eq!(json["summary"]["projects"], 0);
}

#[test]
fn exec_prefixes_parallel_output_and_passes_single_output_through() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "out",
        &["--project", "A", "--project", "B"],
    ));

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/out",
            "--jobs",
            "2",
            "--",
            "sh",
            "-c",
            "echo hello",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("[A] hello"), "{stdout}");
    assert!(stdout.contains("[B] hello"), "{stdout}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("2 projects"), "{stderr}");

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/out",
            "-p",
            "A",
            "--",
            "printf",
            "hello",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "hello");
}

#[test]
fn exec_streams_jsonl() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "jsonl",
        &["--project", "A", "--project", "B"],
    ));

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/jsonl",
            "--jsonl",
            "--",
            "sh",
            "-c",
            "echo $GRAZING_PROJECT",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines = stdout.lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 2);
    let mut names = HashSet::new();
    for line in lines {
        let json: Value = serde_json::from_str(line).unwrap();
        assert_eq!(json["workspace"], "parent/jsonl");
        names.insert(json["project"].as_str().unwrap().to_string());
    }
    assert_eq!(names, HashSet::from(["A".to_string(), "B".to_string()]));
}

#[test]
fn exec_supports_shell_and_timeout() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(&fixture, "shell", &["--project", "A"]));

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/shell",
            "-p",
            "A",
            "--shell",
            "--",
            "echo one && echo two",
        ])
        .output()
        .unwrap();
    assert_success(&output);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "one\ntwo\n");

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/shell",
            "-p",
            "A",
            "--timeout",
            "1",
            "--json",
            "--",
            "sh",
            "-c",
            "sleep 5",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["timed_out"], 1);
    assert_eq!(json["projects"][0]["timed_out"], true);
}

#[test]
fn exec_fail_fast_skips_remaining_projects() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    assert_success(&run_create(
        &fixture,
        "fast",
        &["--project", "A", "--project", "B"],
    ));

    let output = grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/fast",
            "--jobs",
            "1",
            "--fail-fast",
            "--json",
            "--",
            "sh",
            "-c",
            "test \"$GRAZING_PROJECT\" = B",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"].as_array().unwrap().len(), 1);
    assert_eq!(json["projects"][0]["project"], "A");
    assert_eq!(json["summary"]["failed"], 1);
    assert_eq!(json["summary"]["skipped"], 1);
}
