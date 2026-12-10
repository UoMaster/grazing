use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

struct Fixture {
    _temp: TempDir,
    parent: PathBuf,
    home: PathBuf,
}

impl Fixture {
    fn new() -> Self {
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

    fn repo(&self, name: &str) -> PathBuf {
        make_repo(&self.parent, name)
    }

    fn branch(&self, repo: &Path, name: &str, file: &str) {
        git(repo, &["checkout", "-q", "-b", name]);
        commit_file(repo, file, &format!("{name}\n"), name);
        git(repo, &["checkout", "-q", "main"]);
    }
}

fn make_repo(parent: &Path, name: &str) -> PathBuf {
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

fn git(path: &Path, args: &[&str]) -> Output {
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

fn git_text(path: &Path, args: &[&str]) -> String {
    String::from_utf8_lossy(&git(path, args).stdout)
        .trim()
        .to_string()
}

fn commit_file(repo: &Path, file: &str, contents: &str, message: &str) {
    fs::write(repo.join(file), contents).unwrap();
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "-m", message]);
}

fn grazing(home: &Path) -> Command {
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

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "status {:?}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn run_create(fixture: &Fixture, name: &str, extra: &[&str]) -> Output {
    run_create_in(fixture, &fixture.parent, name, extra)
}

fn run_create_in(fixture: &Fixture, parent: &Path, name: &str, extra: &[&str]) -> Output {
    let mut command = grazing(&fixture.home);
    command
        .arg("create")
        .arg(name)
        .arg("--dir")
        .arg(parent)
        .args(extra);
    command.output().unwrap()
}

fn run_add(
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
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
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

#[test]
fn create_builds_workspace_with_per_project_bases() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let c = fixture.repo("C");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&c, "release", "release.txt");
    fs::write(fixture.parent.join("AGENTS.md"), "root instructions\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["create", "uo-work-tree", "--dir"])
        .arg(&fixture.parent)
        .args([
            "--project",
            "A",
            "--project",
            "C",
            "--base",
            "A=dev",
            "--base",
            "C=release",
            "--json",
        ])
        .output()
        .unwrap();
    assert_success(&output);

    let workspace = fixture.home.join(".grazing/workspace/parent/uo-work-tree");
    assert!(workspace.is_dir());
    assert_eq!(
        fs::read_to_string(workspace.join("AGENTS.md")).unwrap(),
        "root instructions\n"
    );
    assert!(workspace.join("A/base.txt").is_file());
    assert!(workspace.join("A/dev.txt").is_file());
    assert!(workspace.join("C/base.txt").is_file());
    assert!(workspace.join("C/release.txt").is_file());
    assert!(!a.join("dev.txt").exists());
    assert!(!c.join("release.txt").exists());

    let worktree_a = workspace.join("A");
    let worktree_c = workspace.join("C");
    assert_eq!(
        git_text(&worktree_a, &["symbolic-ref", "--short", "HEAD"]),
        "uo-work-tree"
    );
    assert_eq!(
        git_text(&worktree_c, &["symbolic-ref", "--short", "HEAD"]),
        "uo-work-tree"
    );
    assert!(git_text(&a, &["branch", "--list", "uo-work-tree"]).contains("uo-work-tree"));
    assert!(git_text(&c, &["branch", "--list", "uo-work-tree"]).contains("uo-work-tree"));

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        json["workspace"].as_str().unwrap(),
        workspace.to_string_lossy()
    );
    assert_eq!(json["projects"][0]["name"], "A");
    assert_eq!(json["projects"][0]["base"], "dev");
    assert_eq!(json["projects"][0]["branch"], "uo-work-tree");
    assert_eq!(json["projects"][1]["name"], "C");
    assert_eq!(json["projects"][1]["base"], "release");
}

#[test]
fn create_defaults_to_each_current_branch() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let c = fixture.repo("C");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&c, "release", "release.txt");

    let output = grazing(&fixture.home)
        .args(["create", "default-base", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A", "--project", "C"])
        .output()
        .unwrap();
    assert_success(&output);

    let workspace = fixture.home.join(".grazing/workspace/parent/default-base");
    assert_eq!(
        git_text(&workspace.join("A"), &["rev-parse", "HEAD"]),
        git_text(&a, &["rev-parse", "main"])
    );
    assert_eq!(
        git_text(&workspace.join("C"), &["rev-parse", "HEAD"]),
        git_text(&c, &["rev-parse", "main"])
    );
    assert!(!workspace.join("A/dev.txt").exists());
    assert!(!workspace.join("C/release.txt").exists());
}

#[test]
fn create_rejects_existing_branch_without_partial_changes() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let c = fixture.repo("C");
    git(&a, &["branch", "taken"]);

    let output = grazing(&fixture.home)
        .args(["create", "taken", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A", "--project", "C"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("branch taken already exists in A"),
        "{stderr}"
    );
    assert!(
        !fixture
            .home
            .join(".grazing/workspace/parent/taken")
            .exists()
    );
    assert!(!git_text(&c, &["branch", "--list", "taken"]).contains("taken"));
}

#[cfg(unix)]
#[test]
fn create_rolls_back_when_a_worktree_fails() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let c = fixture.repo("C");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&c, "release", "release.txt");
    let hook = c.join(".git/hooks/post-checkout");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();

    let output = grazing(&fixture.home)
        .args(["create", "rolled-back", "--dir"])
        .arg(&fixture.parent)
        .args([
            "--project",
            "A",
            "--project",
            "C",
            "--base",
            "A=dev",
            "--base",
            "C=release",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cannot create worktree"), "{stderr}");
    assert!(
        !fixture
            .home
            .join(".grazing/workspace/parent/rolled-back")
            .exists()
    );
    assert!(!git_text(&a, &["branch", "--list", "rolled-back"]).contains("rolled-back"));
    assert!(!git_text(&c, &["branch", "--list", "rolled-back"]).contains("rolled-back"));
    assert!(!git_text(&a, &["worktree", "list"]).contains("rolled-back"));
}

#[test]
fn create_requires_name_and_projects_without_a_terminal() {
    let fixture = Fixture::new();
    fixture.repo("A");

    let output = grazing(&fixture.home)
        .args(["create", "--dir"])
        .arg(&fixture.parent)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no projects selected"));

    let output = grazing(&fixture.home)
        .args(["create", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing workspace name"));
    let registry = read_registry(&fixture);
    assert_eq!(registry["workspaces"].as_array().unwrap().len(), 0);
}

#[test]
fn create_finds_agents_file_case_insensitively() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fs::write(fixture.parent.join("agents.md"), "lowercase instructions\n").unwrap();

    let output = grazing(&fixture.home)
        .args(["create", "lower", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A", "--skip-agents"])
        .output()
        .unwrap();
    assert_success(&output);
    assert!(
        !fixture
            .home
            .join(".grazing/workspace/parent/lower/AGENTS.md")
            .exists()
    );

    let output = grazing(&fixture.home)
        .args(["create", "lower-copy", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A"])
        .output()
        .unwrap();
    assert_success(&output);
    assert_eq!(
        fs::read_to_string(
            fixture
                .home
                .join(".grazing/workspace/parent/lower-copy/AGENTS.md")
        )
        .unwrap(),
        "lowercase instructions\n"
    );
}

#[test]
fn create_rejects_empty_repositories_and_invalid_names() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let empty = fixture.parent.join("D");
    fs::create_dir_all(&empty).unwrap();
    let output = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(&empty)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(output.status.success());

    let output = grazing(&fixture.home)
        .args(["create", "empty-repo", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "D"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("has no commits"));

    let output = grazing(&fixture.home)
        .args(["create", "../escape", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("path separators"));
    assert!(
        !fixture
            .home
            .join(".grazing/workspace/parent/escape")
            .exists()
    );
}

#[test]
fn create_rejects_an_existing_workspace() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let workspace = fixture.home.join(".grazing/workspace/parent/twice");
    fs::create_dir_all(&workspace).unwrap();

    let output = grazing(&fixture.home)
        .args(["create", "twice", "--dir"])
        .arg(&fixture.parent)
        .args(["--project", "A"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("already exists"), "{stderr}");
    assert!(!git_text(&fixture.parent.join("A"), &["branch", "--list", "twice"]).contains("twice"));
}

#[test]
fn add_creates_a_worktree_in_an_existing_workspace() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");
    let c = fixture.repo("C");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&b, "feature", "feature.txt");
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
        ],
    );
    assert_success(&output);

    let output = run_add(
        &fixture,
        Some("parent/uo-work-tree"),
        &["--project", "B", "--base", "feature", "--json"],
        None,
    );
    assert_success(&output);

    let workspace = fixture.home.join(".grazing/workspace/parent/uo-work-tree");
    assert!(workspace.join("A/dev.txt").is_file());
    assert!(workspace.join("C/release.txt").is_file());
    assert!(workspace.join("B/base.txt").is_file());
    assert!(workspace.join("B/feature.txt").is_file());
    assert!(!b.join("feature.txt").exists());
    assert_eq!(
        git_text(&workspace.join("B"), &["symbolic-ref", "--short", "HEAD"]),
        "uo-work-tree"
    );
    assert!(git_text(&b, &["branch", "--list", "uo-work-tree"]).contains("uo-work-tree"));

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        json["workspace"].as_str().unwrap(),
        workspace.to_string_lossy()
    );
    assert_eq!(json["branch"], "uo-work-tree");
    assert_eq!(json["projects"][0]["name"], "B");
    assert_eq!(json["projects"][0]["base"], "feature");
    assert_eq!(json["projects"][0]["branch"], "uo-work-tree");
}

#[test]
fn add_supports_several_projects_and_per_project_bases() {
    let fixture = Fixture::new();
    fixture.repo("A");
    let b = fixture.repo("B");
    let c = fixture.repo("C");
    fixture.branch(&b, "feature/b", "feature-b.txt");
    fixture.branch(&c, "feature/c", "feature-c.txt");

    let output = run_create(&fixture, "multi", &["--project", "A", "--base", "main"]);
    assert_success(&output);

    let output = run_add(
        &fixture,
        Some("multi"),
        &[
            "--project",
            "B",
            "--project",
            "C",
            "--base",
            "B=feature/b",
            "--base",
            "C=feature/c",
        ],
        None,
    );
    assert_success(&output);

    let workspace = fixture.home.join(".grazing/workspace/parent/multi");
    assert!(workspace.join("A/base.txt").is_file());
    assert!(workspace.join("B/feature-b.txt").is_file());
    assert!(workspace.join("C/feature-c.txt").is_file());
    assert_eq!(
        git_text(&workspace.join("B"), &["symbolic-ref", "--short", "HEAD"]),
        "multi"
    );
    assert_eq!(
        git_text(&workspace.join("C"), &["symbolic-ref", "--short", "HEAD"]),
        "multi"
    );
    assert!(!b.join("feature-b.txt").exists());
    assert!(!c.join("feature-c.txt").exists());
}

#[test]
fn add_rejects_existing_unknown_and_empty_projects() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    let empty = fixture.parent.join("D");
    fs::create_dir_all(&empty).unwrap();
    let output = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(&empty)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(output.status.success());

    let output = run_create(&fixture, "existing", &["--project", "A"]);
    assert_success(&output);

    let output = run_add(&fixture, Some("existing"), &["--project", "A"], None);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("already in the workspace"));

    let output = run_add(&fixture, Some("existing"), &["--project", "Z"], None);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("not a Git project"));

    let output = run_add(&fixture, Some("existing"), &["--project", "D"], None);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("has no commits"));

    let output = run_add(&fixture, None, &["--project", "B"], None);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing --workspace"));
}

#[cfg(unix)]
#[test]
fn add_rolls_back_when_worktree_creation_fails() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");

    let output = run_create(&fixture, "rollback-add", &["--project", "A"]);
    assert_success(&output);

    let hook = b.join(".git/hooks/post-checkout");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();

    let output = run_add(
        &fixture,
        Some("rollback-add"),
        &["--project", "B", "--base", "main"],
        None,
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot create worktree"));

    let workspace = fixture.home.join(".grazing/workspace/parent/rollback-add");
    assert!(workspace.join("A/base.txt").is_file());
    assert!(!workspace.join("B").exists());
    assert!(!git_text(&b, &["branch", "--list", "rollback-add"]).contains("rollback-add"));
    assert!(!git_text(&b, &["worktree", "list"]).contains("rollback-add"));
    assert!(a.join("base.txt").is_file());
}

#[test]
fn add_infers_the_workspace_from_the_current_directory() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    fixture.repo("B");

    let output = run_create(&fixture, "inferred", &["--project", "A"]);
    assert_success(&output);

    let workspace = fixture.home.join(".grazing/workspace/parent/inferred");
    let output = run_add(
        &fixture,
        None,
        &["--project", "B", "--base", "main"],
        Some(&workspace.join("A")),
    );
    assert_success(&output);
    assert!(workspace.join("B/base.txt").is_file());
    assert_eq!(
        git_text(&workspace.join("B"), &["symbolic-ref", "--short", "HEAD"]),
        "inferred"
    );
    assert!(a.join("base.txt").is_file());
}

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
fn create_groups_workspaces_by_projects_directory() {
    let fixture = Fixture::new();
    fixture.repo("A");
    fixture.repo("B");
    let other = fixture._temp.path().join("other");
    make_repo(&other, "A");
    make_repo(&other, "B");

    assert_success(&run_create(&fixture, "alpha", &["--project", "A"]));
    assert_success(&run_create_in(
        &fixture,
        &other,
        "alpha",
        &["--project", "A"],
    ));

    assert!(
        fixture
            .home
            .join(".grazing/workspace/parent/alpha/A")
            .is_dir()
    );
    assert!(
        fixture
            .home
            .join(".grazing/workspace/other/alpha/A")
            .is_dir()
    );
    assert!(!fixture.home.join(".grazing/workspace/alpha").exists());

    let output = grazing(&fixture.home)
        .args(["ws", "--json"])
        .output()
        .unwrap();
    assert_success(&output);
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let workspaces = json["workspaces"].as_array().unwrap();
    assert_eq!(workspaces.len(), 2);
    assert_eq!(workspaces[0]["parent"], "other");
    assert_eq!(workspaces[0]["name"], "alpha");
    assert_eq!(workspaces[1]["parent"], "parent");
    assert_eq!(workspaces[1]["name"], "alpha");
    assert_ne!(workspaces[0]["id"], workspaces[1]["id"]);
    assert_eq!(workspaces[0]["projects"][0], "A");
    assert_eq!(workspaces[1]["projects"][0], "A");

    let output = run_add(&fixture, Some("alpha"), &["--project", "B"], None);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("ambiguous"));

    let output = run_add(&fixture, Some("other/alpha"), &["--project", "B"], None);
    assert_success(&output);
    assert!(
        fixture
            .home
            .join(".grazing/workspace/other/alpha/B")
            .is_dir()
    );
    assert!(
        !fixture
            .home
            .join(".grazing/workspace/parent/alpha/B")
            .exists()
    );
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

fn read_registry(fixture: &Fixture) -> Value {
    serde_json::from_str(&fs::read_to_string(fixture.home.join(".grazing/workspace.json")).unwrap())
        .unwrap()
}

fn registry_record<'a>(registry: &'a Value, name: &str) -> &'a Value {
    registry["workspaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["name"] == name)
        .unwrap()
}

#[test]
fn create_writes_workspace_registry() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let c = fixture.repo("C");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&c, "release", "release.txt");

    let output = run_create(
        &fixture,
        "meta",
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

    let workspace = fixture.home.join(".grazing/workspace/parent/meta");
    assert!(!workspace.join(".grazing.json").exists());
    let registry = read_registry(&fixture);
    assert_eq!(registry["version"], 1);
    let record = registry_record(&registry, "meta");
    assert_eq!(record["name"], "meta");
    assert_eq!(record["group"], "parent");
    assert_eq!(record["branch"], "meta");
    assert_eq!(record["id"].as_str().unwrap().len(), 12);
    assert_eq!(
        record["source"].as_str().unwrap(),
        fs::canonicalize(&fixture.parent)
            .unwrap()
            .to_string_lossy()
            .as_ref()
    );
    assert_eq!(
        record["path"].as_str().unwrap(),
        workspace.to_string_lossy().as_ref()
    );

    let projects = record["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 2);
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[0]["base"], "dev");
    assert_eq!(
        projects[0]["path"].as_str().unwrap(),
        fs::canonicalize(&a).unwrap().to_string_lossy().as_ref()
    );
    assert_eq!(
        projects[0]["worktree"].as_str().unwrap(),
        workspace.join("A").to_string_lossy().as_ref()
    );
    assert_eq!(projects[1]["name"], "C");
    assert_eq!(projects[1]["base"], "release");

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["id"], record["id"]);
}

#[test]
fn add_updates_workspace_registry() {
    let fixture = Fixture::new();
    let a = fixture.repo("A");
    let b = fixture.repo("B");
    fixture.branch(&a, "dev", "dev.txt");
    fixture.branch(&b, "feature", "feature.txt");

    assert_success(&run_create(
        &fixture,
        "meta-add",
        &["--project", "A", "--base", "dev"],
    ));
    let before = read_registry(&fixture).clone();
    let before_record = registry_record(&before, "meta-add").clone();

    let output = run_add(
        &fixture,
        Some("meta-add"),
        &["--project", "B", "--base", "feature", "--json"],
        None,
    );
    assert_success(&output);

    let after = read_registry(&fixture);
    let record = registry_record(&after, "meta-add");
    assert_eq!(record["id"], before_record["id"]);
    let projects = record["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 2);
    assert_eq!(projects[0]["name"], "A");
    assert_eq!(projects[0]["base"], "dev");
    assert_eq!(projects[1]["name"], "B");
    assert_eq!(projects[1]["base"], "feature");

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["id"], record["id"]);
}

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
    assert!(String::from_utf8_lossy(&output.stderr).contains("rebuilt the workspace registry"));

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
