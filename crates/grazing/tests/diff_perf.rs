#![cfg(unix)]

mod common;

use common::*;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

struct GitProbe {
    path_env: String,
    log: PathBuf,
    marker: PathBuf,
}

fn real_git() -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .map(|dir| dir.join("git"))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| PathBuf::from("/usr/bin/git"))
}

fn install_git_probe(fixture: &Fixture) -> GitProbe {
    let dir = fixture.temp().join("git-probe");
    fs::create_dir_all(&dir).unwrap();
    let log = dir.join("calls.log");
    let marker = dir.join("diff-started");
    let script = dir.join("git");
    let real = real_git();
    let quote = |path: &Path| path.display().to_string().replace('\'', "'\\''");
    let body = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$GRAZING_GIT_LOG\"\ncase \" $* \" in\n  *\" diff \"*)\n    if [ -n \"$GRAZING_DIFF_MARKER\" ] && [ ! -f \"$GRAZING_DIFF_MARKER\" ]; then\n      : > \"$GRAZING_DIFF_MARKER\"\n      sleep \"${{GRAZING_DIFF_SLEEP:-0}}\"\n    fi\n    ;;\nesac\nexec '{}' \"$@\"\n",
        quote(&real)
    );
    fs::write(&script, body).unwrap();
    let mut permissions = fs::metadata(&script).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script, permissions).unwrap();
    let existing = std::env::var("PATH").unwrap_or_default();
    GitProbe {
        path_env: format!("{}:{existing}", dir.display()),
        log,
        marker,
    }
}

fn probe_command(fixture: &Fixture, probe: &GitProbe, args: &[&str]) -> Output {
    let output = grazing(&fixture.home)
        .env("PATH", &probe.path_env)
        .env("GRAZING_GIT_LOG", &probe.log)
        .env_remove("GRAZING_DIFF_MARKER")
        .args(args)
        .output()
        .unwrap();
    assert_success(&output);
    output
}

fn calls(fixture: &Fixture, probe: &GitProbe, args: &[&str]) -> Vec<String> {
    fs::write(&probe.log, "").unwrap();
    let output = probe_command(fixture, probe, args);
    let _ = output;
    fs::read_to_string(&probe.log)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

fn count(calls: &[String], needle: &str) -> usize {
    calls.iter().filter(|line| line.contains(needle)).count()
}

#[test]
fn git_calls_are_accounted_for_by_mode_and_patch() {
    let fixture = Fixture::new();
    let repo = fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "perf",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/perf").join("A");
    commit_file(&repo, "base.txt", "base\n", "base");
    fs::write(worktree.join("staged.txt"), "staged\n").unwrap();
    git(&worktree, &["add", "staged.txt"]);
    fs::write(worktree.join("base.txt"), "working\n").unwrap();
    fs::write(worktree.join("new.txt"), "untracked\n").unwrap();
    let probe = install_git_probe(&fixture);

    let log = calls(
        &fixture,
        &probe,
        &["api", "diff", "parent/perf", "--mode", "staged"],
    );
    assert_eq!(count(&log, "ls-files"), 0, "{log:?}");
    let log = calls(
        &fixture,
        &probe,
        &["diff", "parent/perf", "--staged", "--json"],
    );
    assert_eq!(count(&log, "ls-files"), 0, "{log:?}");
    let log = calls(
        &fixture,
        &probe,
        &[
            "api",
            "patch",
            "parent/perf",
            "--mode",
            "staged",
            "--project",
            "A",
            "--path",
            "staged.txt",
        ],
    );
    assert_eq!(count(&log, "ls-files"), 0, "{log:?}");

    let log = calls(
        &fixture,
        &probe,
        &[
            "api",
            "patch",
            "parent/perf",
            "--mode",
            "working",
            "--project",
            "A",
            "--path",
            "base.txt",
        ],
    );
    assert_eq!(count(&log, "ls-files"), 0, "{log:?}");

    let log = calls(&fixture, &probe, &["diff", "parent/perf", "--json"]);
    assert_eq!(count(&log, "ls-files --others"), 1, "{log:?}");
    let output = probe_command(&fixture, &probe, &["diff", "parent/perf", "--json"]);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["projects"][0]["untracked"], 1);

    let log = calls(
        &fixture,
        &probe,
        &["api", "diff", "parent/perf", "--mode", "base"],
    );
    assert_eq!(count(&log, "merge-base --all"), 1, "{log:?}");
    assert_eq!(count(&log, "ls-files --others"), 1, "{log:?}");

    let log = calls(
        &fixture,
        &probe,
        &[
            "api",
            "patch",
            "parent/perf",
            "--mode",
            "base",
            "--project",
            "A",
            "--path",
            "base.txt",
        ],
    );
    assert_eq!(count(&log, "merge-base --all"), 1, "{log:?}");
    assert_eq!(count(&log, "ls-files"), 0, "{log:?}");

    let log = calls(
        &fixture,
        &probe,
        &[
            "api",
            "patch",
            "parent/perf",
            "--mode",
            "working",
            "--project",
            "A",
            "--path",
            "new.txt",
        ],
    );
    assert_eq!(count(&log, "ls-files --others"), 1, "{log:?}");
    assert_eq!(count(&log, "new.txt"), 1, "{log:?}");
}

#[test]
fn diff_releases_the_registry_lock_before_running_git() {
    let fixture = Fixture::new();
    fixture.repo("A");
    assert_success(&run_create(
        &fixture,
        "lock",
        &["--project", "A", "--base", "main"],
    ));
    let worktree = fixture.workspace("parent/lock").join("A");
    fs::write(worktree.join("base.txt"), "changed\n").unwrap();
    let probe = install_git_probe(&fixture);
    fs::write(&probe.log, "").unwrap();
    let mut diff = grazing(&fixture.home)
        .env("PATH", &probe.path_env)
        .env("GRAZING_GIT_LOG", &probe.log)
        .env("GRAZING_DIFF_MARKER", &probe.marker)
        .env("GRAZING_DIFF_SLEEP", "2")
        .args(["diff", "parent/lock", "--json"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !probe.marker.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(probe.marker.exists(), "diff never reached git");
    let started = Instant::now();
    let output = Command::new(env!("CARGO_BIN_EXE_grazing"))
        .env("HOME", &fixture.home)
        .env("USERPROFILE", &fixture.home)
        .env("GIT_CONFIG_GLOBAL", git_config_path())
        .env("GIT_CONFIG_SYSTEM", git_config_path())
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GRAZING_DISABLE_UPDATE_CHECK", "1")
        .env("PATH", &probe.path_env)
        .env("GRAZING_GIT_LOG", &probe.log)
        .args(["ws", "ls", "--json"])
        .output()
        .unwrap();
    let elapsed = started.elapsed();
    assert_success(&output);
    assert!(
        elapsed < Duration::from_millis(1500),
        "registry lock held during git diff: {elapsed:?}"
    );
    let status = diff.wait().unwrap();
    assert!(status.success());
}
