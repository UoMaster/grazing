#![cfg(windows)]

mod common;

use serde_json::Value;

#[test]
fn exec_runs_in_every_project_and_captures_json() {
    let fixture = common::Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    common::assert_success(&common::run_create(
        &fixture,
        "run",
        &["--project", "A", "--project", "B"],
    ));

    let output = common::grazing(&fixture.home)
        .args([
            "exec",
            "-w",
            "parent/run",
            "--json",
            "--",
            "cmd",
            "/C",
            "echo %GRAZING_PROJECT%",
        ])
        .output()
        .unwrap();
    common::assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["workspace"], "parent/run");
    assert_eq!(json["command"][0], "cmd");
    assert_eq!(json["summary"]["ok"], 2);
    let projects = json["projects"].as_array().unwrap();
    assert_eq!(projects[0]["stdout"].as_str().unwrap().trim(), "A");
    assert_eq!(projects[1]["stdout"].as_str().unwrap().trim(), "B");
}

#[test]
fn exec_supports_shell_and_timeout() {
    let fixture = common::Fixture::new();
    fixture.repo("A");
    common::assert_success(&common::run_create(&fixture, "shell", &["--project", "A"]));

    let output = common::grazing(&fixture.home)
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
    common::assert_success(&output);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::trim)
            .collect::<Vec<_>>(),
        vec!["one", "two"]
    );

    let output = common::grazing(&fixture.home)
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
            "cmd",
            "/C",
            "ping -n 6 127.0.0.1 > nul",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["summary"]["timed_out"], 1);
    assert_eq!(json["projects"][0]["timed_out"], true);
}
