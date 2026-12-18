mod common;

use serde_json::{Value, json};
#[cfg(unix)]
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

struct Server {
    url: String,
    address: SocketAddr,
    routes: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Server {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let routes: Arc<Mutex<HashMap<String, Vec<u8>>>> = Arc::new(Mutex::new(HashMap::new()));
        let stored = routes.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let handle = std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = serve(&mut stream, &stored);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            url: format!("http://{address}"),
            address,
            routes,
            stop,
            handle: Some(handle),
        }
    }

    fn set(&self, path: &str, body: impl Into<Vec<u8>>) {
        self.routes
            .lock()
            .unwrap()
            .insert(path.to_string(), body.into());
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect(self.address);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn serve(
    stream: &mut TcpStream,
    routes: &Arc<Mutex<HashMap<String, Vec<u8>>>>,
) -> std::io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut data = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        let count = stream.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        data.extend_from_slice(&buffer[..count]);
        if data.windows(4).any(|window| window == b"\r\n\r\n") {
            break;
        }
    }
    let head = String::from_utf8_lossy(&data);
    let path = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/")
        .split('?')
        .next()
        .unwrap_or("/")
        .to_string();
    let body = routes.lock().unwrap().get(&path).cloned();
    let (status, body) = match body {
        Some(body) => ("200 OK", body),
        None => ("404 Not Found", b"not found".to_vec()),
    };
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(&body)?;
    stream.flush()
}

fn release_json(url: &str, tag: &str, archive: &str) -> String {
    json!({
        "tag_name": tag,
        "html_url": format!("{url}/release/{tag}"),
        "assets": [
            { "name": archive, "browser_download_url": format!("{url}/archive") },
            { "name": "SHA256SUMS", "browser_download_url": format!("{url}/SHA256SUMS") }
        ]
    })
    .to_string()
}

#[cfg(unix)]
fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(unix)]
#[test]
fn upgrade_downloads_and_replaces_the_running_binary() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = common::Fixture::new();
    let server = Server::start();
    let target = grazing_domain::update::target().unwrap();
    let archive = format!("grazing-{target}.tar.gz");
    let source = fixture.temp().join("payload");
    std::fs::create_dir_all(&source).unwrap();
    let replacement = b"#!/bin/sh\necho upgraded\n";
    std::fs::write(source.join("grazing"), replacement).unwrap();
    let archive_path = fixture.temp().join(&archive);
    let packed = Command::new("tar")
        .arg("-czf")
        .arg(&archive_path)
        .arg("-C")
        .arg(&source)
        .arg("grazing")
        .output()
        .unwrap();
    assert!(packed.status.success());
    let archive_bytes = std::fs::read(&archive_path).unwrap();
    let sums = format!("{}  {archive}\n", sha256_hex(&archive_bytes));
    server.set(
        "/release.json",
        release_json(&server.url, "v99.0.0", &archive),
    );
    server.set("/SHA256SUMS", sums);
    server.set("/archive", archive_bytes);

    let bin_dir = fixture.temp().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();
    let bin = bin_dir.join("grazing");
    std::fs::copy(env!("CARGO_BIN_EXE_grazing"), &bin).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();

    let output = Command::new(&bin)
        .args(["upgrade", "--json"])
        .env("HOME", &fixture.home)
        .env("USERPROFILE", &fixture.home)
        .env("GRAZING_UPDATE_API", format!("{}/release.json", server.url))
        .env_remove("GRAZING_DISABLE_UPDATE_CHECK")
        .output()
        .unwrap();
    common::assert_success(&output);
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["updated"], true);
    assert_eq!(value["latest"], "99.0.0");
    assert_eq!(std::fs::read(&bin).unwrap(), replacement);
}

#[test]
fn upgrade_reports_when_already_up_to_date() {
    let fixture = common::Fixture::new();
    let server = Server::start();
    let target = grazing_domain::update::target().unwrap();
    let archive = format!("grazing-{target}.tar.gz");
    let current = env!("CARGO_PKG_VERSION");
    server.set(
        "/release.json",
        release_json(&server.url, &format!("v{current}"), &archive),
    );
    let bin_dir = fixture.temp().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();
    let bin = bin_dir.join("grazing");
    std::fs::copy(env!("CARGO_BIN_EXE_grazing"), &bin).unwrap();
    let output = Command::new(&bin)
        .args(["upgrade", "--json"])
        .env("HOME", &fixture.home)
        .env("USERPROFILE", &fixture.home)
        .env("GRAZING_UPDATE_API", format!("{}/release.json", server.url))
        .env_remove("GRAZING_DISABLE_UPDATE_CHECK")
        .output()
        .unwrap();
    common::assert_success(&output);
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["updated"], false);
    assert_eq!(value["latest"], current);
}

struct Core(std::process::Child);

impl Drop for Core {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn core_checks_updates_and_publishes_the_event() {
    let fixture = common::Fixture::new();
    let server = Server::start();
    let target = grazing_domain::update::target().unwrap();
    let archive = format!("grazing-{target}.tar.gz");
    let current = env!("CARGO_PKG_VERSION");
    server.set(
        "/release.json",
        release_json(&server.url, &format!("v{current}"), &archive),
    );
    let core = Core(
        common::grazing(&fixture.home)
            .args(["serve", "--service", "--port", "0"])
            .env("GRAZING_UPDATE_API", format!("{}/release.json", server.url))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let registration = fixture.home.join(".grazing/service.json");
    let deadline = Instant::now() + Duration::from_secs(15);
    while !registration.is_file() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(registration.is_file());
    let value: Value =
        serde_json::from_str(&std::fs::read_to_string(&registration).unwrap()).unwrap();
    let url = value["url"].as_str().unwrap().to_string();
    let token = value["token"].as_str().unwrap().to_string();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(5)))
        .http_status_as_error(false)
        .build()
        .into();
    let health = Instant::now() + Duration::from_secs(10);
    while Instant::now() < health {
        if agent
            .get(format!("{url}/api/health"))
            .call()
            .is_ok_and(|response| response.status().is_success())
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let auth = format!("Bearer {token}");
    let mut response = agent
        .get(format!("{url}/api/update"))
        .header("Authorization", &auth)
        .call()
        .unwrap();
    let status: Value =
        serde_json::from_str(&response.body_mut().read_to_string().unwrap()).unwrap();
    assert_eq!(status["latest"], Value::Null);
    assert_eq!(status["available"], false);

    let sse: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(None)
        .timeout_per_read(Some(Duration::from_secs(5)))
        .http_status_as_error(false)
        .build()
        .into();
    let response = sse
        .get(format!("{url}/api/events"))
        .header("Authorization", &auth)
        .call()
        .unwrap();
    assert_eq!(response.status(), 200);
    let mut lines = BufReader::new(response.into_body().into_reader()).lines();
    for _ in 0..4 {
        if let Some(Ok(line)) = lines.next()
            && line.starts_with("data:")
        {
            break;
        }
    }

    server.set(
        "/release.json",
        release_json(&server.url, "v99.0.0", &archive),
    );
    let mut response = agent
        .post(format!("{url}/api/update/check"))
        .header("Authorization", &auth)
        .send_json(json!({}))
        .unwrap();
    assert_eq!(response.status(), 200);
    let checked: Value =
        serde_json::from_str(&response.body_mut().read_to_string().unwrap()).unwrap();
    assert_eq!(checked["available"], true);
    assert_eq!(checked["latest"], "99.0.0");

    let mut event = String::new();
    let mut data = String::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        let Some(Ok(line)) = lines.next() else {
            break;
        };
        if let Some(value) = line.strip_prefix("event:") {
            event = value.trim().to_string();
        } else if let Some(value) = line.strip_prefix("data:") {
            data = value.trim().to_string();
        } else if line.is_empty() && !event.is_empty() {
            if event == "update.available" {
                break;
            }
            event.clear();
            data.clear();
        }
    }
    assert_eq!(event, "update.available");
    let payload: Value = serde_json::from_str(&data).unwrap();
    assert_eq!(payload["latest"], "99.0.0");
    assert_eq!(payload["available"], true);

    let mut response = agent
        .get(format!("{url}/api/update"))
        .header("Authorization", &auth)
        .call()
        .unwrap();
    let cached: Value =
        serde_json::from_str(&response.body_mut().read_to_string().unwrap()).unwrap();
    assert_eq!(cached["available"], true);
    assert_eq!(cached["latest"], "99.0.0");
    drop(core);
}
