use super::*;

pub fn run_job(tx: Sender<Msg>, spec: JobSpec) {
    std::thread::spawn(move || {
        let exe = match std::env::current_exe() {
            Ok(exe) => exe,
            Err(error) => {
                let _ = tx.send(Msg::JobDone {
                    id: spec.id,
                    ok: false,
                    code: None,
                    duration: Duration::ZERO,
                    select_ref: spec.select_ref,
                    error: Some(format!("cannot locate the grazing executable: {error}")),
                });
                return;
            }
        };
        let mut command = Command::new(exe);
        command
            .args(&spec.args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("GRAZING_TUI", "1")
            .env("GIT_TERMINAL_PROMPT", "0");
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        let started = Instant::now();
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                let _ = tx.send(Msg::JobDone {
                    id: spec.id,
                    ok: false,
                    code: None,
                    duration: started.elapsed(),
                    select_ref: spec.select_ref,
                    error: Some(format!("cannot start {}: {error}", spec.title)),
                });
                return;
            }
        };
        let _ = tx.send(Msg::JobStarted {
            id: spec.id,
            pid: child.id(),
        });
        let stdout = child.stdout.take().map(|stream| {
            let tx = tx.clone();
            let id = spec.id;
            std::thread::spawn(move || read_stream(stream, tx, id, LineLevel::Output))
        });
        let stderr = child.stderr.take().map(|stream| {
            let tx = tx.clone();
            let id = spec.id;
            std::thread::spawn(move || read_stream(stream, tx, id, LineLevel::Stderr))
        });
        let status = child.wait();
        if let Some(handle) = stdout {
            let _ = handle.join();
        }
        if let Some(handle) = stderr {
            let _ = handle.join();
        }
        let duration = started.elapsed();
        let message = match status {
            Ok(status) => Msg::JobDone {
                id: spec.id,
                ok: status.success(),
                code: status.code(),
                duration,
                select_ref: spec.select_ref,
                error: None,
            },
            Err(error) => Msg::JobDone {
                id: spec.id,
                ok: false,
                code: None,
                duration,
                select_ref: spec.select_ref,
                error: Some(format!("cannot wait for {}: {error}", spec.title)),
            },
        };
        let _ = tx.send(message);
    });
}

pub fn cancel(pid: u32) {
    #[cfg(unix)]
    unsafe {
        let group = -(pid as i32);
        if libc::kill(group, libc::SIGTERM) != 0 {
            let _ = libc::kill(pid as i32, libc::SIGTERM);
        }
    }
    #[cfg(not(unix))]
    let _ = pid;
}

pub fn open_path(path: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = Command::new("open");
        command.arg(path);
        command
    };
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", ""]).arg(path);
        command
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = {
        let mut command = Command::new("xdg-open");
        command.arg(path);
        command
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("cannot open {}", path.display()))?;
    Ok(())
}

fn read_stream(mut stream: impl Read, tx: Sender<Msg>, id: u64, level: LineLevel) {
    let mut reader = BufReader::new(&mut stream);
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        match reader.read_until(b'\n', &mut buffer) {
            Ok(0) => break,
            Ok(_) => {
                let text = String::from_utf8_lossy(&buffer);
                let text = sanitize(&text);
                if text.is_empty() {
                    continue;
                }
                if tx.send(Msg::JobLine { id, text, level }).is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

fn sanitize(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            match chars.next() {
                Some('[') => {
                    for next in chars.by_ref() {
                        if next.is_ascii_alphabetic() {
                            break;
                        }
                    }
                }
                Some(']') => {
                    for next in chars.by_ref() {
                        if next == '\u{7}' {
                            break;
                        }
                    }
                }
                Some(_) | None => {}
            }
            continue;
        }
        if ch == '\r' {
            if chars.peek() != Some(&'\n') {
                output.clear();
            }
            continue;
        }
        if ch == '\t' || !ch.is_control() {
            output.push(ch);
        }
    }
    output.trim_end().chars().take(4000).collect()
}

#[cfg(test)]
mod tests {
    use super::sanitize;

    #[test]
    fn strips_ansi_and_carriage_returns() {
        assert_eq!(sanitize("\u{1b}[32mok\u{1b}[0m\r\n"), "ok");
        assert_eq!(sanitize("progress 10%\rprogress 20%"), "progress 20%");
        assert_eq!(sanitize("a\tb"), "a\tb");
    }
}
