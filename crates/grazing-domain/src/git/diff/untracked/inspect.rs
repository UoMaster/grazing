use super::UntrackedEntry;
use anyhow::{Context, Result};
use std::fs;
use std::io::{BufReader, Read};
use std::path::Path;

use crate::git::diff::{BINARY_PROBE, MAX_UNTRACKED_BYTES};

#[cfg(test)]
thread_local! {
    static OPEN_EVENTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(crate) fn record_open() {
    #[cfg(test)]
    OPEN_EVENTS.with(|events| events.set(events.get() + 1));
}

#[cfg(test)]
pub(crate) fn reset_opens() {
    OPEN_EVENTS.with(|events| events.set(0));
}

#[cfg(test)]
pub(crate) fn open_count() -> usize {
    OPEN_EVENTS.with(|events| events.get())
}

pub(super) fn inspect_untracked(dir: &Path, path: &str) -> Result<Option<UntrackedEntry>> {
    let full = dir.join(path);
    let metadata =
        fs::symlink_metadata(&full).with_context(|| format!("cannot read {}", full.display()))?;
    let modified = metadata.modified().ok();
    let file_type = metadata.file_type();
    if file_type.is_symlink() {
        let target =
            fs::read_link(&full).with_context(|| format!("cannot read {}", full.display()))?;
        let len = target.to_string_lossy().len() as u64;
        return Ok(Some(UntrackedEntry {
            path: path.to_string(),
            additions: 1,
            deletions: 0,
            binary: false,
            too_large: false,
            bytes: len,
            mode: 0o120000,
            directory: false,
            modified,
        }));
    }
    if file_type.is_dir() {
        return Ok(Some(UntrackedEntry {
            path: path.to_string(),
            additions: 0,
            deletions: 0,
            binary: false,
            too_large: false,
            bytes: 0,
            mode: 0o040000,
            directory: true,
            modified,
        }));
    }
    if !file_type.is_file() {
        return Ok(None);
    }
    let bytes = metadata.len();
    let mode = file_mode(&metadata);
    if bytes > MAX_UNTRACKED_BYTES {
        let (binary, additions) = inspect_large(&full)?;
        return Ok(Some(UntrackedEntry {
            path: path.to_string(),
            additions,
            deletions: 0,
            binary,
            too_large: true,
            bytes,
            mode,
            directory: false,
            modified,
        }));
    }
    record_open();
    let content = fs::read(&full).with_context(|| format!("cannot read {}", full.display()))?;
    let binary = is_binary(&content);
    let additions = if binary { 0 } else { count_lines(&content) };
    Ok(Some(UntrackedEntry {
        path: path.to_string(),
        additions,
        deletions: 0,
        binary,
        too_large: false,
        bytes,
        mode,
        directory: false,
        modified,
    }))
}

fn inspect_large(full: &Path) -> Result<(bool, usize)> {
    record_open();
    let mut reader = BufReader::new(
        fs::File::open(full).with_context(|| format!("cannot read {}", full.display()))?,
    );
    let mut probe = vec![0u8; BINARY_PROBE];
    let mut filled = 0usize;
    while filled < probe.len() {
        let read = reader
            .read(&mut probe[filled..])
            .with_context(|| format!("cannot read {}", full.display()))?;
        if read == 0 {
            break;
        }
        filled += read;
    }
    if is_binary(&probe[..filled]) {
        return Ok((true, 0));
    }
    let mut newlines = probe[..filled]
        .iter()
        .filter(|byte| **byte == b'\n')
        .count();
    let mut last = if filled > 0 { probe[filled - 1] } else { 0 };
    let mut any = filled > 0;
    if filled < BINARY_PROBE {
        let additions = line_total(any, newlines, last);
        return Ok((false, additions));
    }
    let mut buffer = [0u8; 65_536];
    loop {
        let read = reader
            .read(&mut buffer)
            .with_context(|| format!("cannot read {}", full.display()))?;
        if read == 0 {
            break;
        }
        any = true;
        last = buffer[read - 1];
        newlines += buffer[..read].iter().filter(|byte| **byte == b'\n').count();
    }
    Ok((false, line_total(any, newlines, last)))
}

fn line_total(any: bool, newlines: usize, last: u8) -> usize {
    if !any {
        0
    } else if last == b'\n' {
        newlines
    } else {
        newlines + 1
    }
}

fn is_binary(content: &[u8]) -> bool {
    content.iter().take(BINARY_PROBE).any(|byte| *byte == 0)
}

fn count_lines(content: &[u8]) -> usize {
    if content.is_empty() {
        return 0;
    }
    let newlines = content.iter().filter(|byte| **byte == b'\n').count();
    if content.ends_with(b"\n") {
        newlines
    } else {
        newlines + 1
    }
}

#[cfg(unix)]
fn file_mode(metadata: &fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    if metadata.permissions().mode() & 0o111 != 0 {
        0o100755
    } else {
        0o100644
    }
}

#[cfg(not(unix))]
fn file_mode(_metadata: &fs::Metadata) -> u32 {
    0o100644
}
