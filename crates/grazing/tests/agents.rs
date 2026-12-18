mod common;

use serde_json::Value;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[test]
fn agent_tools_use_the_configured_binary() {
    let fixture = common::Fixture::new();
    let binary = fixture.home.join("fake-orca");
    fs::write(&binary, "#!/bin/sh\n").unwrap();
    #[cfg(unix)]
    {
        let mut permissions = fs::metadata(&binary).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&binary, permissions).unwrap();
    }
    let output = common::grazing(&fixture.home)
        .args(["api", "agent-tools"])
        .env("GRAZING_ORCA", &binary)
        .output()
        .unwrap();
    common::assert_success(&output);
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["tools"][0]["available"], true);
    assert!(value["tools"][0]["reason"].is_null());

    let missing = fixture.home.join("missing-orca");
    let output = common::grazing(&fixture.home)
        .args(["api", "agent-tools"])
        .env("GRAZING_ORCA", &missing)
        .output()
        .unwrap();
    common::assert_success(&output);
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["tools"][0]["available"], false);
    assert!(
        value["tools"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("GRAZING_ORCA is not executable")
    );
}

#[cfg(unix)]
#[test]
fn agent_preview_reports_create_or_reuse() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = common::Fixture::new();
    let workspace = fixture.workspace("parent/demo");
    fs::create_dir_all(&workspace).unwrap();
    let workspace = common::canonical(&workspace);
    let binary = fixture.home.join("fake-orca");
    fs::write(
        &binary,
        "#!/bin/sh\ncase \"$1 $2\" in\n'repo list') echo '{\"ok\":true,\"result\":{\"repos\":[]}}' ;;\nesac\n",
    )
    .unwrap();
    let mut permissions = fs::metadata(&binary).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&binary, permissions).unwrap();
    let output = common::grazing(&fixture.home)
        .args([
            "api",
            "agent-preview",
            "--tool",
            "orca",
            "--path",
            workspace.to_str().unwrap(),
            "--name",
            "demo",
        ])
        .env("GRAZING_ORCA", &binary)
        .output()
        .unwrap();
    common::assert_success(&output);
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["action"], "create");
    assert!(value["existing_id"].is_null());

    let script = format!(
        "#!/bin/sh\ncase \"$1 $2\" in\n'repo list') echo '{{\"ok\":true,\"result\":{{\"repos\":[{{\"id\":\"r1\",\"path\":\"{}\",\"displayName\":\"old\"}}]}}}}' ;;\nesac\n",
        workspace.display()
    );
    fs::write(&binary, script).unwrap();
    let output = common::grazing(&fixture.home)
        .args([
            "api",
            "agent-preview",
            "--tool",
            "orca",
            "--path",
            workspace.to_str().unwrap(),
            "--name",
            "new",
        ])
        .env("GRAZING_ORCA", &binary)
        .output()
        .unwrap();
    common::assert_success(&output);
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["action"], "reuse");
    assert_eq!(value["existing_id"], "r1");
    assert_eq!(value["existing_name"], "old");
}
