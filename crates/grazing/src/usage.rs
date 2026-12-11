use crate::registry::{self, Registry};
use anyhow::Result;
use serde::Serialize;
use std::path::PathBuf;

mod disk;
mod process;
mod render;

pub use disk::scan as scan_disk;
pub use process::{memory, runtime};

#[derive(Clone, Debug, Default, Serialize)]
pub struct ProcessUsage {
    pub pid: u32,
    pub rss: u64,
    pub virtual_size: u64,
    pub cpu_ms: u64,
    pub command: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct RuntimeUsage {
    pub processes: Vec<ProcessUsage>,
    pub rss: u64,
    pub virtual_size: u64,
    pub cpu_ms: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct MemoryUsage {
    pub total: u64,
    pub available: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct WorkspaceUsage {
    pub id: String,
    pub reference: String,
    pub path: PathBuf,
    pub projects: usize,
    pub present: bool,
    pub bytes: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DiskUsage {
    pub total: u64,
    pub registry: u64,
    pub volume_total: u64,
    pub volume_available: u64,
    pub workspaces: Vec<WorkspaceUsage>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Usage {
    pub runtime: RuntimeUsage,
    pub memory: MemoryUsage,
    pub disk: DiskUsage,
    pub workspaces: usize,
    pub projects: usize,
}

#[derive(Debug, clap::Args)]
pub struct UsageArgs {
    #[arg(long, help = "Print the result as JSON")]
    pub json: bool,
}

pub fn run(args: UsageArgs, registry: &mut Registry) -> Result<()> {
    registry::reconcile(registry)?;
    let usage = collect(registry);
    if args.json {
        println!("{}", serde_json::to_string_pretty(&usage)?);
    } else {
        render::print_human(&usage);
    }
    Ok(())
}

pub fn collect(registry: &Registry) -> Usage {
    let (runtime, memory, disk) = std::thread::scope(|scope| {
        let handle = scope.spawn(|| disk::scan(&registry.workspaces));
        let runtime = process::runtime();
        let memory = process::memory();
        let disk = handle.join().unwrap_or_default();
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

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let fraction = if value < 10.0 {
        format!("{value:.2}")
    } else if value < 100.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.0}")
    };
    let fraction = if fraction.contains('.') {
        fraction
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    } else {
        fraction
    };
    format!("{fraction} {}", UNITS[unit])
}

pub fn format_duration(ms: u64) -> String {
    let seconds = ms / 1000;
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;
    if hours > 0 {
        format!("{hours}h {minutes}m")
    } else if minutes > 0 {
        format!("{minutes}m {seconds}s")
    } else {
        format!("{seconds}s")
    }
}

pub fn format_percent(value: f32) -> String {
    if value < 10.0 {
        format!("{value:.1}%")
    } else {
        format!("{value:.0}%")
    }
}

#[cfg(test)]
mod tests {
    use super::{format_bytes, format_duration};

    #[test]
    fn formats_bytes_with_binary_units() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1 KB");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(10 * 1024 * 1024), "10 MB");
        assert_eq!(format_bytes(100 * 1024 * 1024 * 1024), "100 GB");
        assert_eq!(format_bytes(410 * 1024 * 1024 * 1024), "410 GB");
        assert_eq!(format_bytes(3_800_000_000), "3.54 GB");
    }

    #[test]
    fn formats_cpu_time() {
        assert_eq!(format_duration(999), "0s");
        assert_eq!(format_duration(65_000), "1m 5s");
        assert_eq!(format_duration(3_725_000), "1h 2m");
    }
}
