//! Monitor power: whether a screen is on, and (Windows) switching them off and on.

use super::OsError;

pub trait MonitorPower: Send {
    /// `false` only when every screen is off. A dimmed screen counts as on.
    fn is_on(&mut self) -> Result<bool, OsError>;
}

pub struct SystemMonitor;

#[cfg(windows)]
pub use windows_impl::{off, on};

#[cfg(windows)]
impl MonitorPower for SystemMonitor {
    fn is_on(&mut self) -> Result<bool, OsError> {
        windows_impl::is_on()
    }
}

#[cfg(windows)]
mod windows_impl {
    use super::OsError;
    use std::ffi::c_void;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;
    use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE, LPARAM, WPARAM};
    use windows::Win32::System::Power::{
        DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, POWERBROADCAST_SETTING,
        PowerSettingRegisterNotification,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_MOVE, MOUSEINPUT, SendInput,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        DEVICE_NOTIFY_CALLBACK, HWND_BROADCAST, PBT_POWERSETTINGCHANGE, PostMessageW,
        SC_MONITORPOWER, WM_SYSCOMMAND,
    };
    use windows::core::GUID;

    /// `GUID_CONSOLE_DISPLAY_STATE`: 0 off, 1 on, 2 dimmed.
    const DISPLAY_STATE: GUID = GUID::from_u128(0x6fe69556_704a_47a0_8f24_c28d936fda47);
    const UNKNOWN: u32 = u32::MAX;
    static STATE: AtomicU32 = AtomicU32::new(UNKNOWN);

    unsafe extern "system" fn changed(_: *const c_void, kind: u32, data: *const c_void) -> u32 {
        if kind == PBT_POWERSETTINGCHANGE && !data.is_null() {
            let setting = unsafe { &*data.cast::<POWERBROADCAST_SETTING>() };
            if setting.PowerSetting == DISPLAY_STATE {
                STATE.store(setting.Data[0].into(), Ordering::Relaxed);
            }
        }
        0
    }

    /// Windows reports the current state once after subscribing, then every change.
    pub fn is_on() -> Result<bool, OsError> {
        static SUBSCRIBED: OnceLock<bool> = OnceLock::new();
        let ok = *SUBSCRIBED.get_or_init(|| {
            // Both live as long as the app, there is no unsubscribe.
            let params = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
                Callback: Some(changed),
                Context: std::ptr::null_mut(),
            }));
            let mut handle = std::ptr::null_mut();
            let recipient = HANDLE(std::ptr::from_mut(params).cast());
            let result = unsafe {
                PowerSettingRegisterNotification(
                    &DISPLAY_STATE,
                    DEVICE_NOTIFY_CALLBACK,
                    recipient,
                    &mut handle,
                )
            };
            // The first report comes from another thread. Without this wait the sensor list, which
            // asks only once, would show the sensor as not available.
            for _ in 0..50 {
                if result != ERROR_SUCCESS || STATE.load(Ordering::Relaxed) != UNKNOWN {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            result == ERROR_SUCCESS
        });
        match STATE.load(Ordering::Relaxed) {
            _ if !ok => Err(OsError::Unsupported("monitor state")),
            UNKNOWN => Err(OsError::SystemInfo("monitor state not reported yet".into())),
            state => Ok(state != 0),
        }
    }

    /// PostMessage, not SendMessage: a broadcast send blocks on any hung window.
    pub fn off() -> Result<(), OsError> {
        power(2)
    }

    /// Current Windows versions ignore "on" by itself, so a mouse nudge there and back follows.
    pub fn on() -> Result<(), OsError> {
        power(-1)?;
        let nudge = |dy| INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dy,
                    dwFlags: MOUSEEVENTF_MOVE,
                    ..Default::default()
                },
            },
        };
        let inputs = [nudge(1), nudge(-1)];
        let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize == inputs.len() {
            Ok(())
        } else {
            Err(OsError::Command("monitor on: SendInput was blocked".into()))
        }
    }

    fn power(state: isize) -> Result<(), OsError> {
        unsafe {
            PostMessageW(
                Some(HWND_BROADCAST),
                WM_SYSCOMMAND,
                WPARAM(SC_MONITORPOWER as usize),
                LPARAM(state),
            )
        }
        .map_err(|e| OsError::Command(format!("monitor power: {e}")))
    }
}

/// Linux: `/sys/class/drm/<connector>/{status,dpms}`, kept up to date by the kernel driver.
#[cfg(not(windows))]
impl MonitorPower for SystemMonitor {
    fn is_on(&mut self) -> Result<bool, OsError> {
        let screens: Vec<_> = std::fs::read_dir("/sys/class/drm")
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| {
                let read = |f| std::fs::read_to_string(e.path().join(f)).unwrap_or_default();
                (read("status"), read("dpms"))
            })
            .collect();
        any_on(&screens).ok_or(OsError::Unsupported("monitor state"))
    }
}

/// `screens` are (status, dpms). `None` without a connected screen (VM, WSL, driver without DRM).
#[cfg(any(not(windows), test))]
fn any_on(screens: &[(String, String)]) -> Option<bool> {
    screens
        .iter()
        .filter(|(status, _)| status.trim() == "connected")
        .map(|(_, dpms)| dpms.trim() == "On")
        .reduce(|a, b| a || b)
}

/// `None` behaves like an unsupported OS.
#[cfg(test)]
pub struct MockMonitor(pub Option<bool>);

#[cfg(test)]
impl MonitorPower for MockMonitor {
    fn is_on(&mut self) -> Result<bool, OsError> {
        self.0.ok_or(OsError::Unsupported("monitor state"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_when_any_connected_screen_is_on() {
        let screens = [
            ("disconnected\n", "On\n"),
            ("connected\n", "Off\n"),
            ("connected\n", "On\n"),
        ]
        .map(|(a, b)| (a.to_string(), b.to_string()));
        assert_eq!(any_on(&screens[..1]), None);
        assert_eq!(any_on(&screens[..2]), Some(false));
        assert_eq!(any_on(&screens), Some(true));
    }
}
