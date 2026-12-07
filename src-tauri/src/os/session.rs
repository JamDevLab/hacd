//! Whether the screen is locked.

use super::OsError;

pub trait Session: Send {
    fn is_locked(&mut self) -> Result<bool, OsError>;
}

pub struct SystemSession;

/// Output of `loginctl show-session -p LockedHint --value`.
#[cfg(any(target_os = "linux", test))]
fn parse_locked_hint(output: &str) -> Option<bool> {
    match output.trim() {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    }
}

/// While locked, the input desktop is Winlogon's, not "Default".
#[cfg(any(windows, test))]
fn desktop_means_locked(name: &str) -> bool {
    name != "Default"
}

#[cfg(windows)]
impl Session for SystemSession {
    fn is_locked(&mut self) -> Result<bool, OsError> {
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::StationsAndDesktops::{
            CloseDesktop, DESKTOP_CONTROL_FLAGS, DESKTOP_SWITCHDESKTOP, GetUserObjectInformationW,
            OpenInputDesktop, UOI_NAME,
        };
        let Ok(desktop) =
            (unsafe { OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_SWITCHDESKTOP) })
        else {
            return Ok(true);
        };
        let mut buf = [0u16; 128];
        let mut needed = 0u32;
        let info = unsafe {
            GetUserObjectInformationW(
                HANDLE(desktop.0),
                UOI_NAME,
                Some(buf.as_mut_ptr().cast()),
                size_of_val(&buf) as u32,
                Some(&mut needed),
            )
        };
        let _ = unsafe { CloseDesktop(desktop) };
        info.map_err(|e| OsError::SystemInfo(format!("desktop name: {e}")))?;
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Ok(desktop_means_locked(&String::from_utf16_lossy(&buf[..len])))
    }
}

/// Linux: logind's `LockedHint` of our own session. The id is checked so it cannot become an option.
#[cfg(target_os = "linux")]
impl Session for SystemSession {
    fn is_locked(&mut self) -> Result<bool, OsError> {
        let id = std::env::var("XDG_SESSION_ID")
            .ok()
            .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()))
            .ok_or(OsError::Unsupported("XDG_SESSION_ID not set"))?;
        let out = std::process::Command::new("loginctl")
            .args(["show-session", &id, "-p", "LockedHint", "--value"])
            .output()
            .map_err(|_| OsError::Unsupported("loginctl not available"))?;
        parse_locked_hint(&String::from_utf8_lossy(&out.stdout))
            .ok_or(OsError::Unsupported("loginctl output not understood"))
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
impl Session for SystemSession {
    fn is_locked(&mut self) -> Result<bool, OsError> {
        Err(OsError::Unsupported("session lock"))
    }
}

/// `None` behaves like an unsupported OS.
#[cfg(test)]
pub struct MockSession(pub Option<bool>);

#[cfg(test)]
impl Session for MockSession {
    fn is_locked(&mut self) -> Result<bool, OsError> {
        self.0.ok_or(OsError::Unsupported("session lock"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_locked_hint() {
        assert_eq!(parse_locked_hint("yes\n"), Some(true));
        assert_eq!(parse_locked_hint("no\n"), Some(false));
        assert_eq!(parse_locked_hint(""), None);
    }

    #[test]
    fn only_default_desktop_is_unlocked() {
        assert!(!desktop_means_locked("Default"));
        assert!(desktop_means_locked("Winlogon"));
    }
}
