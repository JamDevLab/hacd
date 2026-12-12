//! Seconds since the last keyboard or mouse input.

use super::OsError;

pub trait IdleTime: Send {
    fn idle_seconds(&mut self) -> Result<u64, OsError>;
}

pub struct SystemIdle;

/// Idle milliseconds from the 32-bit tick of `GetLastInputInfo`. That tick wraps every 49.7 days,
/// so the difference is taken in `u32`.
#[cfg(any(windows, test))]
fn idle_seconds_from_ticks(now_tick_ms: u64, last_input_tick: u32) -> u64 {
    u64::from((now_tick_ms as u32).wrapping_sub(last_input_tick)) / 1000
}

/// Windows: `GetLastInputInfo` against `GetTickCount64`.
#[cfg(windows)]
impl IdleTime for SystemIdle {
    fn idle_seconds(&mut self) -> Result<u64, OsError> {
        use windows::Win32::System::SystemInformation::GetTickCount64;
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
        let mut info = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if !unsafe { GetLastInputInfo(&mut info) }.as_bool() {
            return Err(OsError::SystemInfo("GetLastInputInfo failed".into()));
        }
        Ok(idle_seconds_from_ticks(
            unsafe { GetTickCount64() },
            info.dwTime,
        ))
    }
}

/// Linux: GNOME's Mutter idle monitor, else KDE's `org.freedesktop.ScreenSaver` (both in ms).
// shortcut: X11 without either desktop is not tried, upgrade on request.
#[cfg(target_os = "linux")]
impl IdleTime for SystemIdle {
    fn idle_seconds(&mut self) -> Result<u64, OsError> {
        use std::time::Duration;
        let conn = dbus::blocking::Connection::new_session()
            .map_err(|_| OsError::Unsupported("no D-Bus session bus"))?;
        let timeout = Duration::from_secs(2);
        let gnome = conn
            .with_proxy(
                "org.gnome.Mutter.IdleMonitor",
                "/org/gnome/Mutter/IdleMonitor/Core",
                timeout,
            )
            .method_call("org.gnome.Mutter.IdleMonitor", "GetIdletime", ())
            .map(|(ms,): (u64,)| ms);
        let ms = gnome.or_else(|_| {
            conn.with_proxy("org.freedesktop.ScreenSaver", "/ScreenSaver", timeout)
                .method_call("org.freedesktop.ScreenSaver", "GetSessionIdleTime", ())
                .map(|(ms,): (u32,)| u64::from(ms))
        });
        ms.map(|ms| ms / 1000)
            .map_err(|_| OsError::Unsupported("idle time (needs GNOME or KDE)"))
    }
}

// shortcut: no idle time on macOS, upgrade when macOS CI exists.
#[cfg(not(any(windows, target_os = "linux")))]
impl IdleTime for SystemIdle {
    fn idle_seconds(&mut self) -> Result<u64, OsError> {
        Err(OsError::Unsupported("idle time"))
    }
}

/// `None` behaves like an unsupported OS.
#[cfg(test)]
pub struct MockIdle(pub Option<u64>);

#[cfg(test)]
impl IdleTime for MockIdle {
    fn idle_seconds(&mut self) -> Result<u64, OsError> {
        self.0.ok_or(OsError::Unsupported("idle time"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_from_ticks() {
        assert_eq!(idle_seconds_from_ticks(10_500, 4_000), 6);
    }

    #[test]
    fn idle_survives_tick_wrap() {
        // Last input 2 s before the 32-bit counter wrapped, now 3 s after it.
        let now = u64::from(u32::MAX) + 1 + 3_000;
        assert_eq!(idle_seconds_from_ticks(now, u32::MAX - 1_999), 5);
    }
}
