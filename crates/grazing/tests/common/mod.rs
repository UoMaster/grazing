#![allow(dead_code)]

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

pub struct Fixture {
    _temp: TempDir,
    pub parent: PathBuf,
    pub home: PathBuf,
}

impl Fixture {
    pub fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let parent = temp.path().join("parent");
        let home = temp.path().join("home");
        fs::create_dir_all(&parent).unwrap();
        fs::create_dir_all(&home).unwrap();
        Fixture {
            _temp: temp,
            parent,
            home,
        }
    }

    pub fn repo(&self, name: &str) -> PathBuf {
        make_repo(&self.parent, name)
    }

    pub fn temp(&self) -> &Path {
        self._temp.path()
    }

    pub fn branch(&self, repo: &Path, name: &str, file: &str) {
        git(repo, &["checkout", "-q", "-b", name]);
        commit_file(repo, file, &format!("{name}\n"), name);
        git(repo, &["checkout", "-q", "main"]);
    }
}

pub fn make_repo(parent: &Path, name: &str) -> PathBuf {
    let path = parent.join(name);
    fs::create_dir_all(&path).unwrap();
    let output = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(&path)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    commit_file(
        &path,
        "base.txt",
        &format!("{name} base\n"),
        &format!("base {name}"),
    );
    path
}

pub fn git(path: &Path, args: &[&str]) -> Output {
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Test Author")
        .env("GIT_AUTHOR_EMAIL", "author@example.com")
        .env("GIT_COMMITTER_NAME", "Test Author")
        .env("GIT_COMMITTER_EMAIL", "author@example.com")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

pub fn git_text(path: &Path, args: &[&str]) -> String {
    String::from_utf8_lossy(&git(path, args).stdout)
        .trim()
        .to_string()
}

pub fn commit_file(repo: &Path, file: &str, contents: &str, message: &str) {
    fs::write(repo.join(file), contents).unwrap();
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "-m", message]);
}

pub fn grazing(home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_grazing"));
    command
        .env("HOME", home)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_AUTHOR_NAME", "Test Author")
        .env("GIT_AUTHOR_EMAIL", "author@example.com")
        .env("GIT_COMMITTER_NAME", "Test Author")
        .env("GIT_COMMITTER_EMAIL", "author@example.com");
    command
}

pub fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "status {:?}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

pub fn run_create(fixture: &Fixture, name: &str, extra: &[&str]) -> Output {
    run_create_in(fixture, &fixture.parent, name, extra)
}

pub fn run_create_in(fixture: &Fixture, parent: &Path, name: &str, extra: &[&str]) -> Output {
    let mut command = grazing(&fixture.home);
    command
        .arg("create")
        .arg(name)
        .arg("--dir")
        .arg(parent)
        .args(extra);
    command.output().unwrap()
}

pub fn run_add(
    fixture: &Fixture,
    workspace: Option<&str>,
    extra: &[&str],
    cwd: Option<&Path>,
) -> Output {
    let mut command = grazing(&fixture.home);
    command.arg("add");
    if let Some(workspace) = workspace {
        command.args(["--workspace", workspace]);
    }
    command.args(extra);
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    command.output().unwrap()
}

pub fn read_registry(fixture: &Fixture) -> Value {
    serde_json::from_str(&fs::read_to_string(fixture.home.join(".grazing/workspace.json")).unwrap())
        .unwrap()
}

pub fn registry_record<'a>(registry: &'a Value, name: &str) -> &'a Value {
    registry["workspaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["name"] == name)
        .unwrap()
}
