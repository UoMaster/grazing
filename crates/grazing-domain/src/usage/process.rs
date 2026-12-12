use super::{MemoryUsage, ProcessUsage, RuntimeUsage};
use std::path::Path;

pub fn runtime() -> RuntimeUsage {
    let mut processes = scan();
    processes.sort_by(|left, right| {
        right
            .rss
            .cmp(&left.rss)
            .then_with(|| left.pid.cmp(&right.pid))
    });
    RuntimeUsage {
        rss: processes.iter().map(|process| process.rss).sum(),
        virtual_size: processes.iter().map(|process| process.virtual_size).sum(),
        cpu_ms: processes.iter().map(|process| process.cpu_ms).sum(),
        processes,
    }
}

pub fn memory() -> MemoryUsage {
    platform_memory()
}

fn is_grazing(command: &str) -> bool {
    let Some(name) = Path::new(command)
        .file_name()
        .and_then(|name| name.to_str())
    else {
        return false;
    };
    name == "grazing" || (cfg!(windows) && name.eq_ignore_ascii_case("grazing.exe"))
}

#[cfg(target_os = "macos")]
const PROC_ALL_PIDS: u32 = 1;

#[cfg(target_os = "macos")]
fn scan() -> Vec<ProcessUsage> {
    use std::mem::size_of;

    let mut output = Vec::new();
    for pid in pids() {
        let mut buffer = vec![0u8; 4096];
        let length = unsafe {
            libc::proc_pidpath(
                pid,
                buffer.as_mut_ptr().cast(),
                buffer.len().try_into().unwrap_or(u32::MAX),
            )
        };
        if length <= 0 {
            continue;
        }
        buffer.truncate(length as usize);
        let Ok(command) = String::from_utf8(buffer) else {
            continue;
        };
        if !is_grazing(&command) {
            continue;
        }
        let mut info: libc::proc_taskinfo = unsafe { std::mem::zeroed() };
        let size = size_of::<libc::proc_taskinfo>() as i32;
        let result = unsafe {
            libc::proc_pidinfo(
                pid,
                libc::PROC_PIDTASKINFO,
                0,
                (&mut info as *mut libc::proc_taskinfo).cast(),
                size,
            )
        };
        if result != size {
            continue;
        }
        output.push(ProcessUsage {
            pid: pid as u32,
            rss: info.pti_resident_size,
            virtual_size: info.pti_virtual_size,
            cpu_ms: info.pti_total_user.saturating_add(info.pti_total_system) / 1_000_000,
            command,
        });
    }
    output
}

#[cfg(target_os = "macos")]
fn pids() -> Vec<libc::pid_t> {
    use std::mem::size_of;

    let bytes = unsafe { libc::proc_listpids(PROC_ALL_PIDS, 0, std::ptr::null_mut(), 0) };
    if bytes <= 0 {
        return Vec::new();
    }
    let capacity = bytes as usize / size_of::<libc::pid_t>() + 32;
    let mut pids = vec![0 as libc::pid_t; capacity];
    let size = (pids.len() * size_of::<libc::pid_t>()) as i32;
    let bytes = unsafe { libc::proc_listpids(PROC_ALL_PIDS, 0, pids.as_mut_ptr().cast(), size) };
    if bytes <= 0 {
        return Vec::new();
    }
    pids.truncate((bytes as usize / size_of::<libc::pid_t>()).min(pids.len()));
    pids.retain(|pid| *pid > 0);
    pids
}

#[cfg(target_os = "linux")]
fn scan() -> Vec<ProcessUsage> {
    let page_size = page_size();
    let ticks = clock_ticks();
    let entries = match std::fs::read_dir("/proc") {
        Ok(entries) => entries,
        Err(_) => return Vec::new(),
    };
    let mut output = Vec::new();
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse().ok())
        else {
            continue;
        };
        let command = match std::fs::read_link(entry.path().join("exe")) {
            Ok(path) => path.to_string_lossy().to_string(),
            Err(_) => continue,
        };
        if !is_grazing(&command) {
            continue;
        }
        let stat = match std::fs::read_to_string(entry.path().join("stat")) {
            Ok(stat) => stat,
            Err(_) => continue,
        };
        let Some((_, rest)) = stat.rsplit_once(')') else {
            continue;
        };
        let fields = rest.split_whitespace().collect::<Vec<_>>();
        if fields.len() < 22 {
            continue;
        }
        let utime = fields[11].parse::<u64>().unwrap_or(0);
        let stime = fields[12].parse::<u64>().unwrap_or(0);
        let virtual_size = fields[20].parse::<u64>().unwrap_or(0);
        let rss = fields[21]
            .parse::<u64>()
            .unwrap_or(0)
            .saturating_mul(page_size);
        let cpu_ms = utime
            .saturating_add(stime)
            .saturating_mul(1000)
            .checked_div(ticks)
            .unwrap_or(0);
        output.push(ProcessUsage {
            pid,
            rss,
            virtual_size,
            cpu_ms,
            command,
        });
    }
    output
}

#[cfg(target_os = "linux")]
fn page_size() -> u64 {
    let value = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    if value <= 0 { 4096 } else { value as u64 }
}

#[cfg(target_os = "linux")]
fn clock_ticks() -> u64 {
    let value = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if value <= 0 { 100 } else { value as u64 }
}

#[cfg(windows)]
fn scan() -> Vec<ProcessUsage> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };

    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return Vec::new();
    }
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..PROCESSENTRY32W::default()
    };
    let mut output = Vec::new();
    if unsafe { Process32FirstW(snapshot, &mut entry) } != 0 {
        loop {
            let name = wide_string(&entry.szExeFile);
            if is_grazing(&name)
                && let Some(usage) = windows_process_usage(entry.th32ProcessID, &name)
            {
                output.push(usage);
            }
            if unsafe { Process32NextW(snapshot, &mut entry) } == 0 {
                break;
            }
        }
    }
    unsafe { CloseHandle(snapshot) };
    output
}

#[cfg(windows)]
fn windows_process_usage(pid: u32, fallback: &str) -> Option<ProcessUsage> {
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME};
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows_sys::Win32::System::Threading::{
        GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
        QueryFullProcessImageNameW,
    };

    let process =
        unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid) };
    if process.is_null() {
        return None;
    }
    let mut counter = PROCESS_MEMORY_COUNTERS_EX {
        cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        ..PROCESS_MEMORY_COUNTERS_EX::default()
    };
    let memory_ok = unsafe {
        GetProcessMemoryInfo(
            process,
            (&mut counter as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(),
            counter.cb,
        )
    } != 0;
    let mut creation = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    let times_ok =
        unsafe { GetProcessTimes(process, &mut creation, &mut exit, &mut kernel, &mut user) } != 0;
    let mut buffer = [0u16; 32768];
    let mut length = buffer.len() as u32;
    let command =
        if unsafe { QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut length) } != 0
        {
            wide_string(&buffer[..length as usize])
        } else {
            fallback.to_string()
        };
    unsafe { CloseHandle(process) };
    let cpu_ms = if times_ok {
        filetime_ms(kernel).saturating_add(filetime_ms(user))
    } else {
        0
    };
    Some(ProcessUsage {
        pid,
        rss: if memory_ok {
            counter.WorkingSetSize as u64
        } else {
            0
        },
        virtual_size: if memory_ok {
            counter.PrivateUsage as u64
        } else {
            0
        },
        cpu_ms,
        command,
    })
}

#[cfg(windows)]
fn filetime_ms(time: windows_sys::Win32::Foundation::FILETIME) -> u64 {
    let ticks = (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    ticks / 10_000
}

#[cfg(windows)]
fn wide_string(value: &[u16]) -> String {
    let length = value
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(value.len());
    String::from_utf16_lossy(&value[..length])
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn scan() -> Vec<ProcessUsage> {
    let command = std::env::current_exe()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|_| "grazing".to_string());
    vec![ProcessUsage {
        pid: std::process::id(),
        command,
        ..ProcessUsage::default()
    }]
}

#[cfg(target_os = "macos")]
fn platform_memory() -> MemoryUsage {
    MemoryUsage {
        total: total_memory(),
        available: available_memory(),
    }
}

#[cfg(target_os = "macos")]
fn total_memory() -> u64 {
    let name = std::ffi::CString::new("hw.memsize").unwrap_or_default();
    let mut value = 0u64;
    let mut size = std::mem::size_of::<u64>();
    let result = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            (&mut value as *mut u64).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if result == 0 { value } else { 0 }
}

#[cfg(target_os = "macos")]
#[allow(deprecated)]
fn available_memory() -> u64 {
    let mut stats: libc::vm_statistics64 = unsafe { std::mem::zeroed() };
    let mut count = libc::HOST_VM_INFO64_COUNT;
    let result = unsafe {
        libc::host_statistics64(
            libc::mach_host_self(),
            libc::HOST_VM_INFO64,
            (&mut stats as *mut libc::vm_statistics64).cast(),
            &mut count,
        )
    };
    if result != libc::KERN_SUCCESS {
        return 0;
    }
    let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    let page_size = if page_size <= 0 {
        4096
    } else {
        page_size as u64
    };
    (stats.free_count as u64)
        .saturating_add(stats.inactive_count as u64)
        .saturating_add(stats.speculative_count as u64)
        .saturating_mul(page_size)
}

#[cfg(target_os = "linux")]
fn platform_memory() -> MemoryUsage {
    let text = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mut total = 0u64;
    let mut available = 0u64;
    let mut free = 0u64;
    let mut buffers = 0u64;
    let mut cached = 0u64;
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value
            .split_whitespace()
            .next()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(0)
            .saturating_mul(1024);
        match key {
            "MemTotal" => total = value,
            "MemAvailable" => available = value,
            "MemFree" => free = value,
            "Buffers" => buffers = value,
            "Cached" => cached = value,
            _ => {}
        }
    }
    if available == 0 {
        available = free.saturating_add(buffers).saturating_add(cached);
    }
    MemoryUsage { total, available }
}

#[cfg(windows)]
fn platform_memory() -> MemoryUsage {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..MEMORYSTATUSEX::default()
    };
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        return MemoryUsage::default();
    }
    MemoryUsage {
        total: status.ullTotalPhys,
        available: status.ullAvailPhys,
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn platform_memory() -> MemoryUsage {
    MemoryUsage::default()
}
