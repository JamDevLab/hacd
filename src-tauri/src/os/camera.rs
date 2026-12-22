//! Which cameras are streaming, reported live by the Media Foundation sensor activity monitor.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Mutex, Once};

use windows::Win32::Media::MediaFoundation::{
    IMFSensorActivitiesReport, IMFSensorActivitiesReportCallback,
    IMFSensorActivitiesReportCallback_Impl, IMFSensorActivityMonitor, IMFSensorActivityReport,
};
use windows::Win32::System::Com::CoIncrementMTAUsage;
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::core::{HRESULT, Interface, Ref, Result, implement, s, w};

/// Streaming or not per camera (symbolic link). Windows does not document whether a report covers
/// every camera, so each one keeps its last state.
static CAMERAS: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);

/// `None` until Windows has reported a camera, or when it has no activity monitor.
pub fn in_use() -> Option<bool> {
    static START: Once = Once::new();
    START.call_once(|| {
        if let Err(e) = start() {
            log::info!("camera activity monitor not available, using the registry: {e}");
        }
    });
    let cameras = CAMERAS.lock().unwrap_or_else(|e| e.into_inner());
    cameras.as_ref().map(|c| c.values().any(|on| *on))
}

type CreateMonitor = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT;

fn start() -> Result<()> {
    unsafe {
        // The monitor must outlive the worker thread that happens to start it.
        CoIncrementMTAUsage()?;
        // Loaded at run time: Windows N editions and old Windows 10 builds lack it, and a normal
        // import would keep the app from starting there.
        let dll = LoadLibraryExW(w!("mfsensorgroup.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let create = GetProcAddress(dll, s!("MFCreateSensorActivityMonitor"))
            .ok_or_else(windows::core::Error::from_thread)?;
        let create: CreateMonitor = std::mem::transmute(create);
        let callback: IMFSensorActivitiesReportCallback = Callback.into();
        let mut raw = std::ptr::null_mut();
        create(callback.as_raw(), &mut raw).ok()?;
        let monitor = IMFSensorActivityMonitor::from_raw(raw);
        monitor.Start()?;
        // Runs until the app exits.
        std::mem::forget(monitor);
        std::mem::forget(callback);
    }
    Ok(())
}

#[implement(IMFSensorActivitiesReportCallback)]
struct Callback;

impl IMFSensorActivitiesReportCallback_Impl for Callback_Impl {
    fn OnActivitiesReport(&self, report: Ref<IMFSensorActivitiesReport>) -> Result<()> {
        let report = report.ok()?;
        for i in 0..unsafe { report.GetCount()? } {
            let (camera, on) = read(&unsafe { report.GetActivityReport(i)? })?;
            CAMERAS
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get_or_insert_default()
                .insert(camera, on);
        }
        Ok(())
    }
}

fn read(report: &IMFSensorActivityReport) -> Result<(String, bool)> {
    unsafe {
        let mut link = [0u16; 1024];
        let mut len = 0;
        report.GetSymbolicLink(&mut link, &mut len)?;
        let end = link.iter().position(|c| *c == 0).unwrap_or(link.len());
        let mut on = false;
        for p in 0..report.GetProcessCount()? {
            on |= report.GetProcessActivity(p)?.GetStreamingState()?.as_bool();
        }
        Ok((String::from_utf16_lossy(&link[..end]), on))
    }
}
