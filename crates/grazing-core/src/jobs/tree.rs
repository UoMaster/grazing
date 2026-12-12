use tokio::process::Child;

pub struct TreeGuard {
    #[cfg(windows)]
    job: usize,
}

impl TreeGuard {
    pub fn new(child: &mut Child) -> std::io::Result<Self> {
        #[cfg(windows)]
        {
            windows::attach(child).map(|job| Self { job })
        }
        #[cfg(not(windows))]
        {
            let _ = child;
            Ok(Self {})
        }
    }
}

impl Drop for TreeGuard {
    fn drop(&mut self) {
        #[cfg(windows)]
        if self.job != 0 {
            unsafe {
                windows_sys::Win32::Foundation::CloseHandle(self.job as _);
            }
        }
    }
}

#[cfg(windows)]
pub fn configure(command: &mut tokio::process::Command) {
    windows::configure(command);
}

#[cfg(windows)]
mod windows {
    use std::ffi::c_void;
    use std::mem::size_of;
    use tokio::process::Child;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };
    use windows_sys::Win32::System::Threading::{
        CREATE_SUSPENDED, OpenThread, ResumeThread, THREAD_SUSPEND_RESUME, TerminateProcess,
    };

    pub fn configure(command: &mut tokio::process::Command) {
        command.creation_flags(CREATE_SUSPENDED);
    }

    pub fn attach(child: &mut Child) -> std::io::Result<usize> {
        let Some(process) = child.raw_handle() else {
            let _ = child.start_kill();
            return Err(std::io::Error::other("job has no process handle"));
        };
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if job.is_null() {
            let error = std::io::Error::last_os_error();
            release(process, child.id(), None, error)
        } else {
            attach_job(process, child.id(), job)
        }
    }

    fn attach_job(process: HANDLE, pid: Option<u32>, job: HANDLE) -> std::io::Result<usize> {
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let limits_size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
        let configured = unsafe {
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
                limits_size,
            )
        };
        if configured == 0 {
            return release(process, pid, Some(job), std::io::Error::last_os_error());
        }
        if unsafe { AssignProcessToJobObject(job, process) } == 0 {
            return release(process, pid, Some(job), std::io::Error::last_os_error());
        }
        if !resume(pid) {
            unsafe {
                CloseHandle(job);
                TerminateProcess(process, 1);
            }
            return Err(std::io::Error::other("cannot resume the job process"));
        }
        Ok(job as usize)
    }

    fn release(
        process: HANDLE,
        pid: Option<u32>,
        job: Option<HANDLE>,
        error: std::io::Error,
    ) -> Result<usize, std::io::Error> {
        if let Some(job) = job {
            unsafe { CloseHandle(job) };
        }
        if !resume(pid) {
            unsafe { TerminateProcess(process, 1) };
        }
        Err(error)
    }

    fn resume(pid: Option<u32>) -> bool {
        let Some(pid) = pid else {
            return false;
        };
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
        if snapshot == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..THREADENTRY32::default()
        };
        let mut found = false;
        let mut resumed = false;
        if unsafe { Thread32First(snapshot, &mut entry) } != 0 {
            loop {
                if entry.th32OwnerProcessID == pid {
                    found = true;
                    let thread =
                        unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID) };
                    if !thread.is_null() {
                        let result = unsafe { ResumeThread(thread) };
                        resumed = result != u32::MAX;
                        unsafe { CloseHandle(thread) };
                    }
                }
                if unsafe { Thread32Next(snapshot, &mut entry) } == 0 {
                    break;
                }
            }
        }
        unsafe { CloseHandle(snapshot) };
        found && resumed
    }
}
