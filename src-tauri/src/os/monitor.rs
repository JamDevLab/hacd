//! Windows: switch the monitors off (they wake on the next input).

use super::OsError;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, PostMessageW, SC_MONITORPOWER, WM_SYSCOMMAND,
};

/// PostMessage, not SendMessage: a broadcast send blocks on any hung window.
pub fn off() -> Result<(), OsError> {
    unsafe {
        PostMessageW(
            Some(HWND_BROADCAST),
            WM_SYSCOMMAND,
            WPARAM(SC_MONITORPOWER as usize),
            LPARAM(2),
        )
    }
    .map_err(|e| OsError::Command(format!("monitor off: {e}")))
}
