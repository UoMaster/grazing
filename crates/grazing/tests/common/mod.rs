#![allow(dead_code)]

use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;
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

    pub fn workspace(&self, reference: &str) -> PathBuf {
        let mut path = self.home.join(".grazing").join("workspace");
        for component in reference
            .split('/')
            .filter(|component| !component.is_empty())
        {
            path.push(component);
        }
        path
    }

    pub fn registry(&self) -> PathBuf {
        self.home.join(".grazing").join("workspace.json")
    }

    pub fn branch(&self, repo: &Path, name: &str, file: &str) {
        git(repo, &["checkout", "-q", "-b", name]);
        commit_file(repo, file, &format!("{name}\n"), name);
        git(repo, &["checkout", "-q", "main"]);
    }
}

pub fn canonical(path: &Path) -> PathBuf {
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};

        let mut components = path.components();
        if let Some(Component::Prefix(prefix)) = components.next() {
            let mut standard = match prefix.kind() {
                Prefix::VerbatimDisk(drive) => PathBuf::from(format!("{}:", char::from(drive))),
                Prefix::VerbatimUNC(server, share) => {
                    let mut candidate = PathBuf::from(r"\\");
                    candidate.push(server);
                    candidate.push(share);
                    candidate
                }
                _ => return path,
            };
            standard.push(components.as_path());
            return standard;
        }
    }
    path
}

pub fn git_config_path() -> PathBuf {
    let path = std::env::temp_dir().join("grazing-test-empty-gitconfig");
    let _ = fs::OpenOptions::new().create(true).append(true).open(&path);
    path
}

pub fn make_repo(parent: &Path, name: &str) -> PathBuf {
    let path = parent.join(name);
    fs::create_dir_all(&path).unwrap();
    let output = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(&path)
        .env("GIT_CONFIG_GLOBAL", git_config_path())
        .env("GIT_CONFIG_SYSTEM", git_config_path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    git(&path, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    commit_file(
        &path,
        "base.txt",
        &format!("{name} base\n"),
        &format!("base {name}"),
    );
    git(&path, &["branch", "-M", "main"]);
    path
}

pub fn git(path: &Path, args: &[&str]) -> Output {
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", git_config_path())
        .env("GIT_CONFIG_SYSTEM", git_config_path())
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
        .env("USERPROFILE", home)
        .env("GIT_CONFIG_GLOBAL", git_config_path())
        .env("GIT_CONFIG_SYSTEM", git_config_path())
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_AUTHOR_NAME", "Test Author")
        .env("GIT_AUTHOR_EMAIL", "author@example.com")
        .env("GIT_COMMITTER_NAME", "Test Author")
        .env("GIT_COMMITTER_EMAIL", "author@example.com")
        .env_remove("DEEPSEEK_API_KEY")
        .env_remove("DEEPSEEK_BASE_URL")
        .env("GRAZING_DISABLE_UPDATE_CHECK", "1");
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
    serde_json::from_str(&fs::read_to_string(fixture.registry()).unwrap()).unwrap()
}

pub fn registry_record<'a>(registry: &'a Value, name: &str) -> &'a Value {
    registry["workspaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["name"] == name)
        .unwrap()
}

pub fn write_model_config(home: &Path, base_url: &str, model: &str) {
    let dir = home.join(".grazing");
    fs::create_dir_all(&dir).unwrap();
    let config = serde_json::json!({
        "version": 1,
        "active": "deepseek",
        "providers": [
            {
                "id": "deepseek",
                "api_key": "sk-test-1234567890",
                "model": model,
                "base_url": base_url
            }
        ]
    });
    fs::write(
        dir.join("model.config.json"),
        serde_json::to_string_pretty(&config).unwrap(),
    )
    .unwrap();
}

pub fn bare_remote(fixture: &Fixture, name: &str) -> PathBuf {
    let path = fixture.temp().join(format!("{name}.git"));
    fs::create_dir_all(&path).unwrap();
    git(&path, &["init", "--bare", "-q"]);
    git(&path, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    path
}

pub fn add_remote(repo: &Path, name: &str, remote: &Path) {
    let url = remote.to_string_lossy().to_string();
    git(repo, &["remote", "add", name, &url]);
}

pub struct FakeGh {
    script: PathBuf,
    log: PathBuf,
    counter: PathBuf,
    views: PathBuf,
}

impl FakeGh {
    pub fn new(fixture: &Fixture) -> Self {
        let dir = fixture.temp().join("fake-gh");
        let views = dir.join("views");
        fs::create_dir_all(&views).unwrap();
        let script = dir.join("gh");
        let log = dir.join("calls.log");
        let counter = dir.join("counter");
        fs::write(
            &script,
            r#"#!/bin/sh
echo "$PWD $*" >> "$GH_LOG"
case "$1 $2" in
  "--version ")
    echo "gh version 2.0.0"
    ;;
  "pr create")
    n=$(cat "$GH_COUNTER" 2>/dev/null || echo 0)
    n=$((n + 1))
    echo "$n" > "$GH_COUNTER"
    project=$(basename "$PWD")
    echo "https://github.com/acme/$project/pull/$n"
    ;;
  "pr edit")
    ;;
  "pr view")
    cat "$GH_VIEW_DIR/$3.json"
    ;;
  "pr merge")
    ;;
  *)
    echo "unexpected gh call: $*" >&2
    exit 2
    ;;
esac
"#,
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        }
        FakeGh {
            script,
            log,
            counter,
            views,
        }
    }

    pub fn configure(&self, command: &mut Command) {
        command
            .env("GRAZING_GH", &self.script)
            .env("GH_LOG", &self.log)
            .env("GH_COUNTER", &self.counter)
            .env("GH_VIEW_DIR", &self.views);
    }

    pub fn view(&self, number: u64, value: &serde_json::Value) {
        fs::write(
            self.views.join(format!("{number}.json")),
            serde_json::to_string(value).unwrap(),
        )
        .unwrap();
    }

    pub fn log(&self) -> String {
        fs::read_to_string(&self.log).unwrap_or_default()
    }
}

pub struct MockServer {
    url: String,
    requests: Arc<Mutex<Vec<String>>>,
    handle: Option<JoinHandle<()>>,
}

impl MockServer {
    pub fn start(body: &str) -> Self {
        Self::start_status(200, body)
    }

    pub fn start_status(status: u16, body: &str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stored = Arc::clone(&requests);
        let body = body.to_string();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_request(&mut stream);
            stored.lock().unwrap().push(request);
            let reason = if status == 200 { "OK" } else { "Error" };
            let response = format!(
                "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).unwrap();
        });
        MockServer {
            url: format!("http://127.0.0.1:{port}"),
            requests,
            handle: Some(handle),
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }

    pub fn finish(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.join().unwrap();
        }
    }
}

fn read_request(stream: &mut TcpStream) -> String {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut data = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        if request_complete(&data) {
            break;
        }
        let count = stream.read(&mut buf).unwrap();
        if count == 0 {
            break;
        }
        data.extend_from_slice(&buf[..count]);
    }
    String::from_utf8_lossy(&data).to_string()
}

fn request_complete(data: &[u8]) -> bool {
    let Some(index) = data.windows(4).position(|window| window == b"\r\n\r\n") else {
        return false;
    };
    let head = String::from_utf8_lossy(&data[..index]);
    let length = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            if name.eq_ignore_ascii_case("content-length") {
                value.trim().parse::<usize>().ok()
            } else {
                None
            }
        })
        .unwrap_or(0);
    data.len() >= index + 4 + length
}
