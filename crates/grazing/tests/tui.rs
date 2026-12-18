mod common;

#[test]
fn bare_invocation_without_terminal_prints_help() {
    let fixture = common::Fixture::new();
    let output = common::grazing(&fixture.home).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Usage: grazing"), "{stderr}");
    assert!(stderr.contains("interactive dashboard"), "{stderr}");
}

#[test]
fn help_still_lists_commands() {
    let fixture = common::Fixture::new();
    let output = common::grazing(&fixture.home)
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("create"));
    assert!(stdout.contains("status"));
    assert!(stdout.contains("diff"));
    assert!(stdout.contains("exec"));
    for removed in ["sync", "commit", "push", "pr", "checks", "land", "ship"] {
        assert!(
            !stdout
                .lines()
                .any(|line| line.trim_start().starts_with(&format!("{removed} "))),
            "{stdout}"
        );
    }
}
