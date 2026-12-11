mod disk;
mod process;

pub use grazing_schema::{
    DiskUsage, MemoryUsage, ProcessUsage, RuntimeUsage, Usage, WorkspaceUsage,
};

use crate::registry::Registry;

pub fn collect_with_disk(registry: &Registry, scan_disk: bool) -> Usage {
    let (runtime, memory, disk) = std::thread::scope(|scope| {
        let handle = scan_disk.then(|| scope.spawn(|| disk::scan(&registry.workspaces)));
        let runtime = process::runtime();
        let memory = process::memory();
        let disk = handle
            .and_then(|handle| handle.join().ok())
            .unwrap_or_default();
        (runtime, memory, disk)
    });
    Usage {
        runtime,
        memory,
        disk,
        workspaces: registry.workspaces.len(),
        projects: registry
            .workspaces
            .iter()
            .map(|record| record.projects.len())
            .sum(),
    }
}
