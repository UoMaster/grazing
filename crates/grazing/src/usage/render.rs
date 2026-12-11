use super::{DiskUsage, Usage, format_bytes, format_duration};
use crate::util;
use std::path::Path;

pub fn print_human(usage: &Usage) {
    print_runtime(usage);
    print_memory(usage);
    print_disk(usage);
    print_processes(usage);
    print_workspaces(&usage.disk);
}

fn print_runtime(usage: &Usage) {
    let runtime = &usage.runtime;
    let count = runtime.processes.len();
    let processes = format!("{count} process{}", if count == 1 { "" } else { "es" });
    println!(
        "runtime    {processes}  ·  {} rss  ·  {} cpu",
        format_bytes(runtime.rss),
        format_duration(runtime.cpu_ms)
    );
}

fn print_memory(usage: &Usage) {
    let memory = &usage.memory;
    if memory.total == 0 {
        println!("memory     unavailable");
        return;
    }
    println!(
        "memory     {} available of {}",
        format_bytes(memory.available),
        format_bytes(memory.total)
    );
}

fn print_disk(usage: &Usage) {
    let disk = &usage.disk;
    let count = disk.workspaces.len();
    let missing = disk
        .workspaces
        .iter()
        .filter(|entry| !entry.present)
        .count();
    let mut line = format!(
        "disk       {} in {count} workspace{}  ·  {} registry",
        format_bytes(disk.total),
        if count == 1 { "" } else { "s" },
        format_bytes(disk.registry)
    );
    if disk.volume_total > 0 {
        line.push_str(&format!(
            "  ·  {} free of {}",
            format_bytes(disk.volume_available),
            format_bytes(disk.volume_total)
        ));
    }
    if missing > 0 {
        line.push_str(&format!("  ·  {missing} missing"));
    }
    println!("{line}");
}

fn print_processes(usage: &Usage) {
    let processes = &usage.runtime.processes;
    if processes.is_empty() {
        println!();
        println!("no grazing processes found");
        return;
    }
    println!();
    println!(
        "{:<8}  {:>9}  {:>9}  {:>7}  COMMAND",
        "PROCESS", "RSS", "CPU", "PID"
    );
    for process in processes {
        println!(
            "{:<8}  {:>9}  {:>9}  {:>7}  {}",
            "grazing",
            format_bytes(process.rss),
            format_duration(process.cpu_ms),
            process.pid,
            util::display_path(Path::new(&process.command))
        );
    }
}

fn print_workspaces(disk: &DiskUsage) {
    if disk.workspaces.is_empty() {
        println!();
        println!("no workspaces yet");
        return;
    }
    println!();
    let reference_width = disk
        .workspaces
        .iter()
        .map(|workspace| workspace.reference.chars().count())
        .chain(std::iter::once("WORKSPACE".len()))
        .max()
        .unwrap_or(0);
    println!(
        "{:<reference_width$}  {:>9}  {:>8}  PATH",
        "WORKSPACE", "SIZE", "PROJECTS"
    );
    for workspace in &disk.workspaces {
        let size = if workspace.present {
            format_bytes(workspace.bytes)
        } else {
            "missing".to_string()
        };
        println!(
            "{:<reference_width$}  {:>9}  {:>8}  {}",
            workspace.reference,
            size,
            workspace.projects,
            util::display_path(&workspace.path)
        );
    }
    println!();
    println!(
        "{} workspace{}  ·  {} project{}",
        disk.workspaces.len(),
        if disk.workspaces.len() == 1 { "" } else { "s" },
        disk.workspaces
            .iter()
            .map(|workspace| workspace.projects)
            .sum::<usize>(),
        if disk
            .workspaces
            .iter()
            .map(|workspace| workspace.projects)
            .sum::<usize>()
            == 1
        {
            ""
        } else {
            "s"
        }
    );
}
