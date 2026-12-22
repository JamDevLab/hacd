//! Pending updates, required restart, print jobs and services. Windows only, asked directly from
//! the Windows APIs: starting a hidden PowerShell for this made Defender stop the app.

use super::OsError;
use std::time::{Duration, Instant};

pub trait Upkeep: Send {
    /// Whether this system can count updates at all; asking costs nothing.
    fn counts_updates(&self) -> bool;
    /// Newest count; `None` until the first search is done. Never blocks.
    fn pending_updates(&self) -> Option<u32>;
    fn restart_required(&self) -> Result<bool, OsError>;
    fn print_jobs(&self) -> Result<u32, OsError>;
    /// `None`: there is no service with that name.
    fn service_running(&self, name: &str) -> Option<bool>;
}

pub struct SystemUpkeep;

pub const HAS_SERVICES: bool = cfg!(windows);

/// A search takes many seconds, so it runs in the background and its result is kept for an hour.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
struct UpdateCount {
    value: Option<u32>,
    searching: bool,
    finished: Option<Instant>,
}

#[cfg_attr(not(any(windows, test)), allow(dead_code))]
impl UpdateCount {
    const KEEP: Duration = Duration::from_secs(3600);

    const fn new() -> Self {
        Self {
            value: None,
            searching: false,
            finished: None,
        }
    }

    /// True when the caller has to start a search now.
    fn claim(&mut self, now: Instant) -> bool {
        let old = self
            .finished
            .is_none_or(|at| now.duration_since(at) >= Self::KEEP);
        let start = old && !self.searching;
        self.searching |= start;
        start
    }

    /// A failed search keeps the previous count.
    fn finish(&mut self, found: Option<u32>, now: Instant) {
        self.value = found.or(self.value);
        self.searching = false;
        self.finished = Some(now);
    }
}

#[cfg(not(windows))]
impl Upkeep for SystemUpkeep {
    fn counts_updates(&self) -> bool {
        false
    }
    fn pending_updates(&self) -> Option<u32> {
        None
    }
    fn restart_required(&self) -> Result<bool, OsError> {
        Err(OsError::Unsupported("restart required"))
    }
    fn print_jobs(&self) -> Result<u32, OsError> {
        Err(OsError::Unsupported("print jobs"))
    }
    fn service_running(&self, _name: &str) -> Option<bool> {
        None
    }
}

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use std::sync::{Mutex, MutexGuard};
    use windows::Win32::Foundation::VARIANT_BOOL;
    use windows::Win32::Graphics::Printing::{EnumPrintersW, PRINTER_ENUM_LOCAL, PRINTER_INFO_2W};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize,
    };
    use windows::Win32::System::Services::{
        CloseServiceHandle, OpenSCManagerW, OpenServiceW, QueryServiceStatus, SC_HANDLE,
        SC_MANAGER_CONNECT, SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_STATUS,
    };
    use windows::Win32::System::UpdateAgent::{IUpdateSession, UpdateSession};
    use windows::core::{BSTR, HSTRING, PCWSTR, Result as WinResult};

    static UPDATES: Mutex<UpdateCount> = Mutex::new(UpdateCount::new());

    fn updates() -> MutexGuard<'static, UpdateCount> {
        UPDATES.lock().unwrap_or_else(|e| e.into_inner())
    }

    impl Upkeep for SystemUpkeep {
        fn counts_updates(&self) -> bool {
            true
        }

        fn pending_updates(&self) -> Option<u32> {
            let mut count = updates();
            if count.claim(Instant::now()) {
                std::thread::spawn(|| {
                    let found = search_updates()
                        .inspect_err(|e| log::warn!("Windows Update did not answer: {e}"))
                        .ok();
                    updates().finish(found, Instant::now());
                });
            }
            count.value
        }

        /// Windows Update creates this key when an installed update waits for a restart.
        fn restart_required(&self) -> Result<bool, OsError> {
            let key = r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired";
            match winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE).open_subkey(key) {
                Ok(_) => Ok(true),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
                Err(e) => Err(OsError::SystemInfo(e.to_string())),
            }
        }

        fn print_jobs(&self) -> Result<u32, OsError> {
            print_jobs().map_err(|e| OsError::SystemInfo(e.to_string()))
        }

        fn service_running(&self, name: &str) -> Option<bool> {
            service_running(name).ok()
        }
    }

    /// Windows Update Agent, only what the last Windows search found (`Online` off): no request
    /// to the update servers.
    fn search_updates() -> WinResult<u32> {
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
            let count = (|| {
                let session: IUpdateSession =
                    CoCreateInstance(&UpdateSession, None, CLSCTX_INPROC_SERVER)?;
                let searcher = session.CreateUpdateSearcher()?;
                searcher.SetOnline(VARIANT_BOOL(0))?;
                let found = searcher.Search(&BSTR::from("IsInstalled=0 and IsHidden=0"))?;
                found.Updates()?.Count()
            })();
            CoUninitialize();
            Ok(count?.max(0) as u32)
        }
    }

    /// Only printers set up on this PC: asking a print server could block the sensor round.
    fn print_jobs() -> WinResult<u32> {
        let (mut needed, mut count) = (0, 0);
        unsafe {
            // The first call only asks for the size; "buffer too small" is its normal answer.
            let sized = EnumPrintersW(
                PRINTER_ENUM_LOCAL,
                PCWSTR::null(),
                2,
                None,
                &mut needed,
                &mut count,
            );
            if needed == 0 {
                return sized.map(|()| 0);
            }
            // u64 keeps the buffer aligned for the structs that Windows writes into it.
            let mut buffer = vec![0u64; (needed as usize).div_ceil(8)];
            let bytes =
                std::slice::from_raw_parts_mut(buffer.as_mut_ptr().cast::<u8>(), needed as usize);
            EnumPrintersW(
                PRINTER_ENUM_LOCAL,
                PCWSTR::null(),
                2,
                Some(bytes),
                &mut needed,
                &mut count,
            )?;
            let printers = std::slice::from_raw_parts(
                buffer.as_ptr().cast::<PRINTER_INFO_2W>(),
                count as usize,
            );
            Ok(printers.iter().map(|p| p.cJobs).sum())
        }
    }

    struct Handle(SC_HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            let _ = unsafe { CloseServiceHandle(self.0) };
        }
    }

    fn service_running(name: &str) -> WinResult<bool> {
        let mut status = SERVICE_STATUS::default();
        unsafe {
            let manager = Handle(OpenSCManagerW(
                PCWSTR::null(),
                PCWSTR::null(),
                SC_MANAGER_CONNECT,
            )?);
            let service = Handle(OpenServiceW(
                manager.0,
                &HSTRING::from(name.trim()),
                SERVICE_QUERY_STATUS,
            )?);
            QueryServiceStatus(service.0, &mut status)?;
        }
        Ok(status.dwCurrentState == SERVICE_RUNNING)
    }
}

#[cfg(test)]
pub struct MockUpkeep {
    pub updates: Option<u32>,
    pub restart: Option<bool>,
    pub jobs: Option<u32>,
    pub running_service: &'static str,
}

#[cfg(test)]
impl Upkeep for MockUpkeep {
    fn counts_updates(&self) -> bool {
        self.updates.is_some()
    }
    fn pending_updates(&self) -> Option<u32> {
        self.updates
    }
    fn restart_required(&self) -> Result<bool, OsError> {
        self.restart.ok_or(OsError::Unsupported("mock"))
    }
    fn print_jobs(&self) -> Result<u32, OsError> {
        self.jobs.ok_or(OsError::Unsupported("mock"))
    }
    fn service_running(&self, name: &str) -> Option<bool> {
        (name == self.running_service).then_some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_search_per_hour_and_failures_keep_the_count() {
        let start = Instant::now();
        let mut c = UpdateCount::new();
        assert!(c.claim(start));
        assert!(!c.claim(start + UpdateCount::KEEP * 2), "still searching");
        c.finish(Some(3), start);
        assert!(!c.claim(start + Duration::from_secs(60)));
        assert!(c.claim(start + UpdateCount::KEEP));
        c.finish(None, start + UpdateCount::KEEP);
        assert_eq!(c.value, Some(3));
        assert!(!c.claim(start + UpdateCount::KEEP), "no retry in a loop");
    }

    /// Runs in the Windows CI against the real APIs.
    #[test]
    #[cfg(windows)]
    fn windows_answers() {
        assert!(SystemUpkeep.restart_required().is_ok());
        assert_eq!(SystemUpkeep.service_running("RpcSs"), Some(true));
        assert_eq!(SystemUpkeep.service_running("hacd-no-such-service"), None);
        // The print spooler may be off on a server; it must only not crash.
        let _ = SystemUpkeep.print_jobs();
    }
}
