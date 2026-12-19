use std::io::Write;

pub const SKILL: &str = include_str!("../../../skills/grazing/SKILL.md");

pub fn print() {
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(SKILL.as_bytes());
    let _ = stdout.flush();
}
