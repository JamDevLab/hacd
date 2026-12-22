//! Which cameras are streaming, reported live by the Media Foundation sensor activity monitor.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Mutex, Once};

use windows::Win32::Media::MediaFoundation::{
    IMFSensorActivitiesReport, IMFSensorActivitiesReportCallback,
    IMFSensorActivitiesReportCallback_Impl, IMFSensorActivityMonitor, IMFSensorActivityReport,
    MF_VERSION, MFSTARTUP_FULL,
};
use windows::Win32::System::Com::CoIncrementMTAUsage;
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::core::{Error, HRESULT, Interface, PCSTR, PCWSTR, Ref, Result, implement, s, w};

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

type MfStartup = unsafe extern "system" fn(u32, u32) -> HRESULT;
type CreateMonitor = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT;

/// Loaded at run time: Windows N editions and old Windows 10 builds lack these functions, and a
/// normal import would keep the app from starting there.
unsafe fn load(dll: PCWSTR, name: PCSTR) -> Result<unsafe extern "system" fn() -> isize> {
    unsafe {
        let dll = LoadLibraryExW(dll, None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        GetProcAddress(dll, name).ok_or_else(Error::from_thread)
    }
}

fn start() -> std::result::Result<(), String> {
    let step = |name: &'static str| move |e: Error| format!("{name}: {e}");
    unsafe {
        // The monitor must outlive the worker thread that happens to start it.
        CoIncrementMTAUsage().map_err(step("COM"))?;
        let startup = load(w!("mfplat.dll"), s!("MFStartup")).map_err(step("load MFStartup"))?;
        let startup: MfStartup = std::mem::transmute(startup);
        // Without it the monitor fails with MF_E_SHUTDOWN.
        startup(MF_VERSION, MFSTARTUP_FULL)
            .ok()
            .map_err(step("MFStartup"))?;
        let create = load(w!("mfsensorgroup.dll"), s!("MFCreateSensorActivityMonitor"))
            .map_err(step("load monitor"))?;
        let create: CreateMonitor = std::mem::transmute(create);
        let callback: IMFSensorActivitiesReportCallback = Callback.into();
        let mut raw = std::ptr::null_mut();
        create(callback.as_raw(), &mut raw)
            .ok()
            .map_err(step("create monitor"))?;
        let monitor = IMFSensorActivityMonitor::from_raw(raw);
        monitor.Start().map_err(step("start monitor"))?;
        // Runs until the app exits.
        std::mem::forget(monitor);
        std::mem::forget(callback);
    }
    log::info!("camera activity monitor started");
    Ok(())
}

#[implement(IMFSensorActivitiesReportCallback)]
struct Callback;

impl IMFSensorActivitiesReportCallback_Impl for Callback_Impl {
    fn OnActivitiesReport(&self, report: Ref<IMFSensorActivitiesReport>) -> Result<()> {
        store(report.ok()?).inspect_err(|e| log::warn!("camera activity report not readable: {e}"))
    }
}

fn store(report: &IMFSensorActivitiesReport) -> Result<()> {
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
