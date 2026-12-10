mod common;

use common::*;

#[test]
fn cli_errors_use_the_styled_panel() {
    let fixture = Fixture::new();
    let output = grazing(&fixture.home).arg("nope").output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Unknown command"), "{stderr}");
    assert!(!stderr.contains("error:"), "{stderr}");
}

#[test]
fn missing_workspaces_use_the_styled_panel() {
    let fixture = Fixture::new();
    let output = grazing(&fixture.home)
        .args(["ws", "show"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Workspace required"), "{stderr}");
    assert!(!stderr.contains("error:"), "{stderr}");
}
