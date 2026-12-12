//! Whether the screen is locked.

use super::OsError;

pub trait Session: Send {
    fn is_locked(&mut self) -> Result<bool, OsError>;
}

pub struct SystemSession;

/// `XDG_SESSION_ID` if it is a plain id, else loginctl's `auto` (the caller's own session):
/// GUI processes on systemd desktops often have no such variable, and it must never become an option.
#[cfg(target_os = "linux")]
pub fn session_id() -> String {
    pick_session_id(std::env::var("XDG_SESSION_ID").ok())
}

#[cfg(any(target_os = "linux", test))]
fn pick_session_id(env: Option<String>) -> String {
    env.filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()))
        .unwrap_or_else(|| "auto".into())
}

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
        let out = std::process::Command::new("loginctl")
            .args(["show-session", &session_id(), "-p", "LockedHint", "--value"])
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
    fn session_id_falls_back_to_auto() {
        assert_eq!(pick_session_id(Some("c2".into())), "c2");
        for bad in [None, Some(String::new()), Some("--x y".into())] {
            assert_eq!(pick_session_id(bad), "auto");
        }
    }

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
