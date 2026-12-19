mod common;

use common::*;
use std::fs;

const SKILL: &str = include_str!("../../../skills/grazing/SKILL.md");

#[test]
fn skill_prints_the_embedded_file_without_side_effects() {
    let fixture = Fixture::new();
    let cwd = fixture.temp().join("anywhere");
    fs::create_dir_all(&cwd).unwrap();
    let output = grazing(&fixture.home)
        .current_dir(&cwd)
        .arg("--skill")
        .output()
        .unwrap();
    assert_success(&output);
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, SKILL.as_bytes());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut lines = stdout.lines();
    assert_eq!(lines.next(), Some("---"));
    assert_eq!(lines.next(), Some("name: grazing"));
    assert!(lines.next().unwrap().starts_with("description: \""));
    assert!(!fixture.home.join(".grazing").exists());
}

#[test]
fn skill_works_without_home_or_git_repo() {
    let fixture = Fixture::new();
    let output = grazing(&fixture.home)
        .current_dir(fixture.temp())
        .env_remove("HOME")
        .env_remove("USERPROFILE")
        .env_remove("HOMEDRIVE")
        .env_remove("HOMEPATH")
        .arg("--skill")
        .output()
        .unwrap();
    assert_success(&output);
    assert_eq!(output.stdout, SKILL.as_bytes());
    assert!(output.stderr.is_empty());
}

#[test]
fn help_lists_the_skill_flag() {
    let fixture = Fixture::new();
    let output = grazing(&fixture.home).arg("--help").output().unwrap();
    assert_success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Options:"));
    assert!(
        stdout.lines().any(|line| {
            line.trim_start().starts_with("--skill")
                && line.contains("Print the agent skill file and exit")
        }),
        "{stdout}"
    );
}
