//! Screen brightness. Windows: DDC/CI for external monitors (dxva2, must be on in the monitor's
//! own menu; the raw VCP code, as `GetMonitorBrightness` fails on monitors that do not list their
//! capabilities) and the display driver for a laptop panel. Linux: a laptop panel through logind,
//! which needs no root.
//!
//! shortcut: no external monitors on Linux (DDC/CI there needs `ddcutil` and access to i2c); add if requested.

use super::OsError;

/// `level` in percent on a scale from `min` to `max`.
fn scale(min: u32, max: u32, level: u8) -> u32 {
    let span = u64::from(max.saturating_sub(min));
    min + ((span * u64::from(level) + 50) / 100) as u32
}

/// Sets every screen that can be dimmed. `level` is 0-100 (already validated).
#[cfg(target_os = "linux")]
pub fn set(level: u8) -> Result<(), OsError> {
    use dbus::blocking::Connection;
    let failed = |e: dbus::Error| OsError::Command(format!("brightness: {e}"));
    let mut panels = std::fs::read_dir("/sys/class/backlight")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let max = std::fs::read_to_string(e.path().join("max_brightness")).ok()?;
            Some((e.file_name().into_string().ok()?, max.trim().parse().ok()?))
        })
        .peekable();
    if panels.peek().is_none() {
        return Err(OsError::Unsupported("brightness without a laptop screen"));
    }
    let conn = Connection::new_system().map_err(failed)?;
    let session = conn.with_proxy(
        "org.freedesktop.login1",
        "/org/freedesktop/login1/session/auto",
        std::time::Duration::from_secs(2),
    );
    for (name, max) in panels {
        // 0 turns some panels off completely.
        let raw = scale(1, max, level);
        let () = session
            .method_call(
                "org.freedesktop.login1.Session",
                "SetBrightness",
                ("backlight", name, raw),
            )
            .map_err(failed)?;
    }
    Ok(())
}

#[cfg(windows)]
pub use windows_impl::set;

#[cfg(windows)]
mod windows_impl {
    use super::{OsError, scale};
    use windows::Win32::Devices::Display::{
        DISPLAY_BRIGHTNESS, DestroyPhysicalMonitors, GetNumberOfPhysicalMonitorsFromHMONITOR,
        GetPhysicalMonitorsFromHMONITOR, GetVCPFeatureAndVCPFeatureReply,
        IOCTL_VIDEO_QUERY_SUPPORTED_BRIGHTNESS, IOCTL_VIDEO_SET_DISPLAY_BRIGHTNESS,
        PHYSICAL_MONITOR, SetVCPFeature,
    };
    use windows::Win32::Foundation::{
        CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, LPARAM, RECT,
    };
    use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::IO::DeviceIoControl;
    use windows::core::{BOOL, w};

    /// VCP code of the brightness (VESA MCCS).
    const BRIGHTNESS: u8 = 0x10;
    /// Monitors drop single DDC/CI messages.
    const TRIES: u32 = 4;
    const PAUSE: std::time::Duration = std::time::Duration::from_millis(60);

    pub fn set(level: u8) -> Result<(), OsError> {
        let results: Vec<_> = monitors()
            .into_iter()
            .flat_map(|m| set_external(m, level))
            .collect();
        if set_laptop(level) || results.iter().any(Result::is_ok) {
            return Ok(());
        }
        let why: Vec<String> = results.into_iter().filter_map(Result::err).collect();
        Err(OsError::Command(format!(
            "no screen accepts a brightness ({} external: {})",
            why.len(),
            why.join("; ")
        )))
    }

    unsafe extern "system" fn add(m: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        unsafe { &mut *(list.0 as *mut Vec<HMONITOR>) }.push(m);
        true.into()
    }

    fn monitors() -> Vec<HMONITOR> {
        let mut list: Vec<HMONITOR> = Vec::new();
        let target = LPARAM(&raw mut list as isize);
        let _ = unsafe { EnumDisplayMonitors(None, None, Some(add), target) };
        list
    }

    /// One result per physical monitor behind this display.
    fn set_external(monitor: HMONITOR, level: u8) -> Vec<Result<(), String>> {
        let mut count = 0;
        if let Err(e) = unsafe { GetNumberOfPhysicalMonitorsFromHMONITOR(monitor, &mut count) } {
            return vec![Err(e.to_string())];
        }
        let mut list = vec![PHYSICAL_MONITOR::default(); count as usize];
        if list.is_empty() {
            return Vec::new();
        }
        if let Err(e) = unsafe { GetPhysicalMonitorsFromHMONITOR(monitor, &mut list) } {
            return vec![Err(e.to_string())];
        }
        let done = list
            .iter()
            .map(|m| set_vcp(m.hPhysicalMonitor, level))
            .collect();
        let _ = unsafe { DestroyPhysicalMonitors(&list) };
        done
    }

    fn set_vcp(monitor: HANDLE, level: u8) -> Result<(), String> {
        let (mut now, mut max) = (0, 0);
        let read = retry(|| unsafe {
            GetVCPFeatureAndVCPFeatureReply(monitor, BRIGHTNESS, None, &mut now, Some(&mut max))
        });
        // Some monitors take the value but never report it; nearly all use 0-100.
        let max = if read.is_ok() && max > 0 { max } else { 100 };
        let value = scale(0, max, level);
        retry(|| unsafe { SetVCPFeature(monitor, BRIGHTNESS, value) })
            .map_err(|e| format!("{e} (reading: {read:?})"))
    }

    fn retry(mut call: impl FnMut() -> i32) -> Result<(), String> {
        let mut error = String::new();
        for _ in 0..TRIES {
            if call() != 0 {
                return Ok(());
            }
            error = windows::core::Error::from_thread().to_string();
            std::thread::sleep(PAUSE);
        }
        Err(error)
    }

    /// `\\.\LCD` is the built-in panel; it takes only the levels it lists itself.
    fn set_laptop(level: u8) -> bool {
        let Ok(panel) = (unsafe {
            CreateFileW(
                w!(r"\\.\LCD"),
                (GENERIC_READ | GENERIC_WRITE).0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
        }) else {
            return false;
        };
        let ok = set_panel(panel, level);
        let _ = unsafe { CloseHandle(panel) };
        ok
    }

    fn set_panel(panel: HANDLE, level: u8) -> bool {
        let mut levels = [0u8; 256];
        let mut len = 0;
        let asked = unsafe {
            DeviceIoControl(
                panel,
                IOCTL_VIDEO_QUERY_SUPPORTED_BRIGHTNESS,
                None,
                0,
                Some(levels.as_mut_ptr().cast()),
                levels.len() as u32,
                Some(&mut len),
                None,
            )
        };
        let Some(nearest) = levels[..len as usize]
            .iter()
            .min_by_key(|l| l.abs_diff(level))
            .filter(|_| asked.is_ok())
        else {
            return false;
        };
        let wanted = DISPLAY_BRIGHTNESS {
            ucDisplayPolicy: 3, // DISPLAYPOLICY_BOTH: mains and battery
            ucACBrightness: *nearest,
            ucDCBrightness: *nearest,
        };
        unsafe {
            DeviceIoControl(
                panel,
                IOCTL_VIDEO_SET_DISPLAY_BRIGHTNESS,
                Some((&raw const wanted).cast()),
                size_of::<DISPLAY_BRIGHTNESS>() as u32,
                None,
                0,
                Some(&mut len),
                None,
            )
        }
        .is_ok()
    }
}

// shortcut: macOS not implemented, upgrade when macOS CI exists.
#[cfg(not(any(windows, target_os = "linux")))]
pub fn set(_: u8) -> Result<(), OsError> {
    Err(OsError::Unsupported("screen brightness"))
}

#[cfg(test)]
mod tests {
    use super::scale;

    #[test]
    fn percent_maps_onto_the_range_of_the_screen() {
        assert_eq!((scale(0, 100, 40), scale(1, 19200, 100)), (40, 19200));
        assert_eq!((scale(1, 15, 0), scale(20, 80, 50)), (1, 50));
        assert_eq!(scale(5, 5, 70), 5);
    }
}
