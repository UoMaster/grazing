use super::{DiskUsage, WorkspaceUsage};
use crate::registry::WorkspaceRecord;
use crate::util;
use std::collections::HashSet;
use std::path::Path;

pub fn scan(workspaces: &[WorkspaceRecord]) -> DiskUsage {
    let entries = if workspaces.len() <= 1 {
        workspaces.iter().map(workspace_usage).collect::<Vec<_>>()
    } else {
        let workers = std::thread::available_parallelism()
            .map(|value| value.get())
            .unwrap_or(4)
            .min(8)
            .min(workspaces.len());
        let chunk_size = workspaces.len().div_ceil(workers);
        std::thread::scope(|scope| {
            let handles = workspaces
                .chunks(chunk_size)
                .map(|chunk| {
                    scope.spawn(move || chunk.iter().map(workspace_usage).collect::<Vec<_>>())
                })
                .collect::<Vec<_>>();
            let mut output = Vec::with_capacity(workspaces.len());
            for handle in handles {
                if let Ok(chunk) = handle.join() {
                    output.extend(chunk);
                }
            }
            output
        })
    };
    let mut entries = entries;
    entries.sort_by(|left, right| {
        right.bytes.cmp(&left.bytes).then_with(|| {
            left.reference
                .to_lowercase()
                .cmp(&right.reference.to_lowercase())
        })
    });
    let total = entries.iter().map(|workspace| workspace.bytes).sum();
    let registry = util::registry_path()
        .ok()
        .and_then(|path| std::fs::metadata(path).ok())
        .map(|metadata| metadata.len())
        .unwrap_or(0);
    let (volume_total, volume_available) = util::workspace_root()
        .ok()
        .map(|root| volume(&root))
        .unwrap_or((0, 0));
    DiskUsage {
        total,
        registry,
        volume_total,
        volume_available,
        workspaces: entries,
    }
}

fn workspace_usage(record: &WorkspaceRecord) -> WorkspaceUsage {
    let present = record.path.is_dir();
    WorkspaceUsage {
        id: record.id.clone(),
        reference: record.reference(),
        path: record.path.clone(),
        projects: record.projects.len(),
        present,
        bytes: if present { dir_size(&record.path) } else { 0 },
    }
}

fn dir_size(root: &Path) -> u64 {
    let mut seen = HashSet::new();
    let mut total = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let metadata = match entry.metadata() {
                Ok(metadata) => metadata,
                Err(_) => continue,
            };
            let file_type = metadata.file_type();
            if file_type.is_dir() {
                stack.push(entry.path());
            } else if file_type.is_file() {
                total = total.saturating_add(file_size(&metadata, &mut seen));
            }
        }
    }
    total
}

#[cfg(unix)]
fn file_size(metadata: &std::fs::Metadata, seen: &mut HashSet<(u64, u64)>) -> u64 {
    use std::os::unix::fs::MetadataExt;

    if !seen.insert((metadata.dev(), metadata.ino())) {
        return 0;
    }
    metadata.blocks().saturating_mul(512)
}

#[cfg(not(unix))]
fn file_size(metadata: &std::fs::Metadata, _seen: &mut HashSet<(u64, u64)>) -> u64 {
    metadata.len()
}

#[cfg(unix)]
fn volume(root: &Path) -> (u64, u64) {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let path = match CString::new(root.as_os_str().as_bytes()) {
        Ok(path) => path,
        Err(_) => return (0, 0),
    };
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(path.as_ptr(), &mut stats) } != 0 {
        return (0, 0);
    }
    let block = if stats.f_frsize > 0 {
        stats.f_frsize
    } else {
        stats.f_bsize
    } as u64;
    (
        (stats.f_blocks as u64).saturating_mul(block),
        (stats.f_bavail as u64).saturating_mul(block),
    )
}

#[cfg(windows)]
fn volume(root: &Path) -> (u64, u64) {
    use std::os::windows::ffi::OsStrExt;

    let path = root
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let mut available = 0u64;
    let mut total = 0u64;
    let ok = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            path.as_ptr(),
            &mut available,
            &mut total,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 { (0, 0) } else { (total, available) }
}

#[cfg(not(any(unix, windows)))]
fn volume(_root: &Path) -> (u64, u64) {
    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::dir_size;

    #[test]
    fn sums_nested_files() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path().join("nested")).unwrap();
        std::fs::write(temp.path().join("top.txt"), vec![0u8; 2048]).unwrap();
        std::fs::write(temp.path().join("nested/file.txt"), vec![0u8; 4096]).unwrap();
        assert!(dir_size(temp.path()) > 0);
    }
}
