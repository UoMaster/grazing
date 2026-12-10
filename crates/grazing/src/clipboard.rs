use std::io::Write;
use std::process::{Command, Stdio};

pub fn copy(text: &str) -> bool {
    copy_platform(text)
}

#[cfg(target_os = "macos")]
fn copy_platform(text: &str) -> bool {
    copy_with("pbcopy", &[], text)
}

#[cfg(target_os = "windows")]
fn copy_platform(text: &str) -> bool {
    copy_with("clip", &[], text)
}

#[cfg(target_os = "linux")]
fn copy_platform(text: &str) -> bool {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() && copy_with("wl-copy", &[], text) {
        return true;
    }
    if std::env::var_os("DISPLAY").is_some() {
        if copy_with("xclip", &["-selection", "clipboard"], text) {
            return true;
        }
        if copy_with("xsel", &["--clipboard", "--input"], text) {
            return true;
        }
    }
    false
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn copy_platform(_text: &str) -> bool {
    false
}

fn copy_with(program: &str, args: &[&str], text: &str) -> bool {
    let Ok(mut child) = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let Some(mut stdin) = child.stdin.take() else {
        let _ = child.wait();
        return false;
    };
    if stdin.write_all(text.as_bytes()).is_err() {
        let _ = child.wait();
        return false;
    }
    drop(stdin);
    child.wait().map(|status| status.success()).unwrap_or(false)
}

#[cfg(all(test, unix))]
mod tests {
    use super::copy_with;
    use std::fs;
    use std::io::Write;

    #[test]
    fn writes_the_text_to_the_clipboard_command() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        let command = format!("cat > {}", file.path().display());
        assert!(copy_with("sh", &["-c", &command], "workspace path"));
        file.flush().unwrap();
        assert_eq!(fs::read_to_string(file.path()).unwrap(), "workspace path");
    }

    #[test]
    fn reports_a_failed_clipboard_command() {
        assert!(!copy_with("sh", &["-c", "exit 1"], "workspace path"));
    }
}
