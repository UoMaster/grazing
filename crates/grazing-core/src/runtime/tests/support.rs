use crate::cli::Cli;
use crate::events::EventBus;
use crate::runtime::RuntimeManager;
use grazing_protocol::RuntimeActivateRequest;
use grazing_schema::{RuntimePhase, RuntimeProjectStatus};
use std::collections::BTreeMap;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub struct TestServer {
    pub url: String,
    healthy: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl TestServer {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let healthy = Arc::new(AtomicBool::new(true));
        let stop = Arc::new(AtomicBool::new(false));
        let healthy_flag = healthy.clone();
        let stop_flag = stop.clone();
        let handle = std::thread::spawn(move || {
            while !stop_flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        use std::io::{Read, Write};
                        let mut buffer = [0u8; 512];
                        let _ = stream.read(&mut buffer);
                        let response = if healthy_flag.load(Ordering::Relaxed) {
                            "HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        } else {
                            "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        };
                        let _ = stream.write_all(response.as_bytes());
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            url: format!("http://127.0.0.1:{port}/health"),
            healthy,
            stop,
            handle: Some(handle),
        }
    }

    pub fn set_healthy(&self, value: bool) {
        self.healthy.store(value, Ordering::Relaxed);
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

pub struct Fixture {
    _root: tempfile::TempDir,
    pub source: PathBuf,
    pub workspace_a: PathBuf,
    pub workspace_b: PathBuf,
    pub cli: Cli,
    pub store: PathBuf,
}

impl Fixture {
    pub fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("apps");
        let workspace_a = root.path().join("workspace-a");
        let workspace_b = root.path().join("workspace-b");
        std::fs::create_dir_all(source.join(".grazing")).unwrap();
        std::fs::create_dir_all(&workspace_a).unwrap();
        std::fs::create_dir_all(&workspace_b).unwrap();
        let snapshot = serde_json::json!({
            "workspaces": [
                {
                    "id": "ws-a",
                    "reference": "apps/alpha",
                    "name": "alpha",
                    "group": "apps",
                    "source": source,
                    "path": workspace_a,
                    "branch": "alpha",
                    "intent": null,
                    "agents": false,
                    "created_at": 0,
                    "updated_at": 0,
                    "projects": [
                        {
                            "name": "api",
                            "source": source.join("api"),
                            "worktree": workspace_a.join("api"),
                            "base": "main",
                            "branch": "alpha",
                            "changes": 0,
                            "present": true
                        }
                    ]
                },
                {
                    "id": "ws-b",
                    "reference": "apps/beta",
                    "name": "beta",
                    "group": "apps",
                    "source": source,
                    "path": workspace_b,
                    "branch": "beta",
                    "intent": null,
                    "agents": false,
                    "created_at": 0,
                    "updated_at": 0,
                    "projects": [
                        {
                            "name": "api",
                            "source": source.join("api"),
                            "worktree": workspace_b.join("api"),
                            "base": "main",
                            "branch": "beta",
                            "changes": 0,
                            "present": true
                        }
                    ]
                }
            ],
            "warnings": []
        });
        let cli = fake_cli(root.path(), &snapshot.to_string());
        let store = root.path().join("runtime.json");
        Self {
            _root: root,
            source,
            workspace_a,
            workspace_b,
            cli,
            store,
        }
    }

    pub fn write_contract(&self, text: &str) {
        std::fs::write(self.source.join(".grazing").join("runtime.toml"), text).unwrap();
    }

    pub fn script(&self, name: &str, body: &str) -> String {
        let path = self.source.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path.to_string_lossy().to_string()
    }

    pub fn manager(&self, events: EventBus) -> RuntimeManager {
        RuntimeManager::with_store(self.cli.clone(), events, self.store.clone())
    }

    pub fn manager_default(&self) -> RuntimeManager {
        self.manager(EventBus::new(256))
    }

    pub fn contract_with(&self, activate: &str, stop: &str, extra: &str, params: &str) -> String {
        format!(
            "[runtime]\nactivate = \"{activate}\"\nstop = \"{stop}\"\nhealth_timeout = 2\ncommand_timeout = 10\n{extra}\n{params}\n"
        )
    }

    pub fn activate_request(
        &self,
        workspace: &str,
        params: &[(&str, &str)],
    ) -> RuntimeActivateRequest {
        RuntimeActivateRequest {
            workspace: workspace.to_string(),
            params: params
                .iter()
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect::<BTreeMap<_, _>>(),
        }
    }
}

pub fn fake_cli(directory: &Path, snapshot: &str) -> Cli {
    let path = directory.join("fake-grazing");
    let script =
        format!("#!/bin/sh\ncat <<'GRAZING_SNAPSHOT_EOF'\n{snapshot}\nGRAZING_SNAPSHOT_EOF\n");
    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    Cli::new(path)
}

pub async fn find_status(manager: &RuntimeManager) -> RuntimeProjectStatus {
    let overview = manager.overview().await.unwrap();
    overview.runtimes.into_iter().next().unwrap()
}

pub async fn wait_for(
    manager: &RuntimeManager,
    ready: impl Fn(RuntimePhase) -> bool,
) -> RuntimeProjectStatus {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let status = find_status(manager).await;
        if ready(status.phase) {
            return status;
        }
        if Instant::now() >= deadline {
            panic!(
                "timed out waiting for runtime, last phase {:?}",
                status.phase
            );
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
}
