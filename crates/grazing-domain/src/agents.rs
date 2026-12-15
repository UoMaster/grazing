use anyhow::{Context, Result, anyhow, bail};
use grazing_schema::{AgentActivation, AgentAttachment, AgentTool};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

struct Provider {
    id: &'static str,
    name: &'static str,
    description: &'static str,
}

const PROVIDERS: [Provider; 1] = [Provider {
    id: "orca",
    name: "Orca",
    description: "create an Orca project for this workspace",
}];

pub fn tools() -> Vec<AgentTool> {
    PROVIDERS
        .iter()
        .map(|provider| {
            let binary = binary(provider.id);
            let found = which(&binary);
            let reason = found
                .is_none()
                .then(|| format!("{binary} was not found in PATH"));
            AgentTool {
                id: provider.id.to_string(),
                name: provider.name.to_string(),
                description: provider.description.to_string(),
                available: reason.is_none(),
                reason,
            }
        })
        .collect()
}

pub fn attach(tool: &str, path: &Path, name: &str) -> Result<AgentAttachment> {
    let path = crate::util::ensure_absolute_dir(path)?;
    let name = name.trim();
    let name = if name.is_empty() {
        folder_name(&path)?
    } else {
        name.to_string()
    };
    match tool {
        "orca" => attach_orca(&binary("orca"), &path, &name),
        other => bail!("unknown agent tool {other}"),
    }
}

pub fn open(tool: &str, path: &Path) -> Result<AgentActivation> {
    let path = crate::util::ensure_absolute_dir(path)?;
    match tool {
        "orca" => open_orca(&binary("orca"), &path),
        other => bail!("unknown agent tool {other}"),
    }
}

fn open_orca(binary: &str, path: &Path) -> Result<AgentActivation> {
    let selector = format!("path:{}", path.display());
    let activate = vec![
        "worktree".to_string(),
        "activate".to_string(),
        "--worktree".to_string(),
        selector.clone(),
        "--json".to_string(),
    ];
    let method = match json(binary, &activate) {
        Ok(value) if activated(&value) => "activate",
        Ok(_) | Err(_) => {
            let open = vec![
                "open".to_string(),
                "--new-window".to_string(),
                "--worktree".to_string(),
                selector,
                "--json".to_string(),
            ];
            json(binary, &open)?;
            "window"
        }
    };
    Ok(AgentActivation {
        tool: "orca".to_string(),
        path: path.display().to_string(),
        method: method.to_string(),
    })
}

fn activated(value: &Value) -> bool {
    value
        .pointer("/result/activated")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn folder_name(path: &Path) -> Result<String> {
    path.file_name()
        .map(|name| name.to_string_lossy().trim().to_string())
        .filter(|name| !name.is_empty())
        .with_context(|| format!("cannot determine the name of {}", path.display()))
}

fn binary(id: &str) -> String {
    let key = format!("GRAZING_{}", id.to_uppercase());
    std::env::var(&key)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| id.to_string())
}

fn which(binary: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(binary);
        if executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

#[cfg(unix)]
fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn executable(path: &Path) -> bool {
    path.is_file()
}

fn attach_orca(binary: &str, path: &Path, name: &str) -> Result<AgentAttachment> {
    let path_text = path.display().to_string();
    let add = vec![
        "repo".to_string(),
        "add".to_string(),
        "--path".to_string(),
        path_text.clone(),
        "--kind".to_string(),
        "folder".to_string(),
        "--json".to_string(),
    ];
    let repo = match json(binary, &add) {
        Ok(value) => value.pointer("/result/repo").cloned(),
        Err(error) => match find_repo(binary, &path_text) {
            Ok(Some(repo)) => Some(repo),
            _ => return Err(error),
        },
    };
    let repo =
        repo.with_context(|| format!("{binary} did not return the project for {path_text}"))?;
    let id = repo
        .get("id")
        .and_then(Value::as_str)
        .with_context(|| format!("{binary} did not return the project id for {path_text}"))?
        .to_string();
    let current = repo
        .get("displayName")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if current != name {
        let args = vec![
            "project".to_string(),
            "setup-update".to_string(),
            "--setup".to_string(),
            id.clone(),
            "--display-name".to_string(),
            name.to_string(),
            "--json".to_string(),
        ];
        json(binary, &args)?;
    }
    Ok(AgentAttachment {
        tool: "orca".to_string(),
        path: path_text,
        name: name.to_string(),
        id: Some(id),
        detail: None,
    })
}

fn find_repo(binary: &str, path: &str) -> Result<Option<Value>> {
    let args = vec!["repo".to_string(), "list".to_string(), "--json".to_string()];
    let value = json(binary, &args)?;
    let repos = value
        .pointer("/result/repos")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(repos
        .into_iter()
        .find(|repo| repo.get("path").and_then(Value::as_str) == Some(path)))
}

fn json(binary: &str, args: &[String]) -> Result<Value> {
    let output = run(binary, args)?;
    let parsed = serde_json::from_slice::<Value>(&output.stdout).ok();
    if !output.status.success() {
        return Err(failure(binary, args, &output, parsed.as_ref()));
    }
    let value =
        parsed.with_context(|| format!("{binary} {} did not return JSON", args.join(" ")))?;
    if value.get("ok") == Some(&Value::Bool(false)) {
        bail!("{binary} {} failed: {}", args.join(" "), message(&value));
    }
    Ok(value)
}

fn run(binary: &str, args: &[String]) -> Result<Output> {
    match Command::new(binary)
        .args(args)
        .stdin(Stdio::null())
        .env("NO_COLOR", "1")
        .output()
    {
        Ok(output) => Ok(output),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Err(anyhow!(
            "{binary} was not found; install it or set GRAZING_ORCA"
        )),
        Err(error) => Err(error).with_context(|| format!("cannot run {binary}")),
    }
}

fn failure(
    binary: &str,
    args: &[String],
    output: &Output,
    parsed: Option<&Value>,
) -> anyhow::Error {
    if let Some(value) = parsed
        && value.get("ok") == Some(&Value::Bool(false))
    {
        return anyhow!("{binary} {} failed: {}", args.join(" "), message(value));
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let detail = if stderr.trim().is_empty() {
        stdout.trim()
    } else {
        stderr.trim()
    };
    if detail.is_empty() {
        anyhow!("{binary} {} failed", args.join(" "))
    } else {
        anyhow!("{binary} {} failed: {detail}", args.join(" "))
    }
}

fn message(value: &Value) -> String {
    value
        .pointer("/error/message")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| "unknown error".to_string())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use tempfile::TempDir;

    fn script(dir: &TempDir, body: &str) -> PathBuf {
        let path = dir.path().join("orca");
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&path, permissions).unwrap();
        path
    }

    #[test]
    fn renames_a_fresh_project() {
        let dir = TempDir::new().unwrap();
        let log = dir.path().join("calls.log");
        let binary = script(
            &dir,
            &format!(
                "echo \"$@\" >> {log}\n\
                 case \"$1 $2\" in\n\
                 'repo add') echo '{{\"ok\":true,\"result\":{{\"repo\":{{\"id\":\"r1\",\"displayName\":\"feat-x\"}}}}}}' ;;\n\
                 'project setup-update') echo '{{\"ok\":true}}' ;;\n\
                 esac",
                log = log.display()
            ),
        );
        let workspace = dir.path().join("feat-x");
        fs::create_dir(&workspace).unwrap();
        let attachment = attach_orca(binary.to_str().unwrap(), &workspace, "测试技能").unwrap();
        assert_eq!(attachment.id.as_deref(), Some("r1"));
        assert_eq!(attachment.name, "测试技能");
        let calls = fs::read_to_string(&log).unwrap();
        assert!(calls.contains("project setup-update --setup r1 --display-name 测试技能"));
    }

    #[test]
    fn keeps_an_existing_name() {
        let dir = TempDir::new().unwrap();
        let log = dir.path().join("calls.log");
        let binary = script(
            &dir,
            &format!(
                "echo \"$@\" >> {log}\n\
                 echo '{{\"ok\":true,\"result\":{{\"repo\":{{\"id\":\"r1\",\"displayName\":\"same\"}}}}}}'",
                log = log.display()
            ),
        );
        let workspace = dir.path().join("same");
        fs::create_dir(&workspace).unwrap();
        attach_orca(binary.to_str().unwrap(), &workspace, "same").unwrap();
        let calls = fs::read_to_string(&log).unwrap();
        assert!(!calls.contains("setup-update"));
    }

    #[test]
    fn falls_back_to_the_existing_project() {
        let dir = TempDir::new().unwrap();
        let binary = script(
            &dir,
            "case \"$1 $2\" in\n\
             'repo add') echo '{\"ok\":false,\"error\":{\"message\":\"already added\"}}' ;;\n\
             'repo list') echo '{\"ok\":true,\"result\":{\"repos\":[{\"id\":\"r9\",\"path\":\"PLACEHOLDER\",\"displayName\":\"old\"}]}}' ;;\n\
             'project setup-update') echo '{\"ok\":true}' ;;\n\
             esac",
        );
        let workspace = dir.path().join("feat-y");
        fs::create_dir(&workspace).unwrap();
        let text = fs::read_to_string(&binary)
            .unwrap()
            .replace("PLACEHOLDER", workspace.to_str().unwrap());
        fs::write(&binary, text).unwrap();
        let attachment = attach_orca(binary.to_str().unwrap(), &workspace, "new").unwrap();
        assert_eq!(attachment.id.as_deref(), Some("r9"));
    }

    #[test]
    fn activates_a_registered_workspace() {
        let dir = TempDir::new().unwrap();
        let log = dir.path().join("calls.log");
        let binary = script(
            &dir,
            &format!(
                "echo \"$@\" >> {log}\n\
                 case \"$1 $2\" in\n\
                 'worktree activate') echo '{{\"ok\":true,\"result\":{{\"activated\":true}}}}' ;;\n\
                 esac",
                log = log.display()
            ),
        );
        let workspace = dir.path().join("feat-open");
        fs::create_dir(&workspace).unwrap();
        let activation = open_orca(binary.to_str().unwrap(), &workspace).unwrap();
        assert_eq!(activation.method, "activate");
        let calls = fs::read_to_string(&log).unwrap();
        assert!(!calls.contains("--new-window"));
    }

    #[test]
    fn opens_a_window_when_activation_fails() {
        let dir = TempDir::new().unwrap();
        let log = dir.path().join("calls.log");
        let binary = script(
            &dir,
            &format!(
                "echo \"$@\" >> {log}\n\
                 case \"$1 $2\" in\n\
                 'worktree activate') echo '{{\"ok\":true,\"result\":{{\"activated\":false}}}}' ;;\n\
                 'open --new-window') echo '{{\"ok\":true,\"result\":{{\"windowKey\":\"w1\"}}}}' ;;\n\
                 esac",
                log = log.display()
            ),
        );
        let workspace = dir.path().join("feat-open");
        fs::create_dir(&workspace).unwrap();
        let activation = open_orca(binary.to_str().unwrap(), &workspace).unwrap();
        assert_eq!(activation.method, "window");
        let calls = fs::read_to_string(&log).unwrap();
        assert!(calls.contains("open --new-window --worktree"));
    }

    #[test]
    fn reports_the_tool_error() {
        let dir = TempDir::new().unwrap();
        let binary = script(
            &dir,
            "echo '{\"ok\":false,\"error\":{\"message\":\"Orca is not running\"}}'",
        );
        let workspace = dir.path().join("feat-z");
        fs::create_dir(&workspace).unwrap();
        let error = attach_orca(binary.to_str().unwrap(), &workspace, "name").unwrap_err();
        assert!(error.to_string().contains("Orca is not running"));
    }
}
