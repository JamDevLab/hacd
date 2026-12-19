//! Whether a full-screen app (game, video, presentation) is in front.

use super::OsError;

pub trait Fullscreen: Send {
    fn is_fullscreen(&mut self) -> Result<bool, OsError>;
}

pub struct SystemFullscreen;

/// `QUERY_USER_NOTIFICATION_STATE`: 2 busy (full-screen app), 3 Direct3D full screen, 4 presentation.
#[cfg(any(windows, test))]
fn state_means_fullscreen(state: i32) -> bool {
    matches!(state, 2..=4)
}

#[cfg(windows)]
impl Fullscreen for SystemFullscreen {
    fn is_fullscreen(&mut self) -> Result<bool, OsError> {
        use windows::Win32::UI::Shell::SHQueryUserNotificationState;
        let state = unsafe { SHQueryUserNotificationState() }
            .map_err(|e| OsError::SystemInfo(format!("notification state: {e}")))?;
        Ok(state_means_fullscreen(state.0))
    }
}

// shortcut: no reliable way on Linux (Wayland hides other windows), add if a desktop offers one.
#[cfg(not(windows))]
impl Fullscreen for SystemFullscreen {
    fn is_fullscreen(&mut self) -> Result<bool, OsError> {
        Err(OsError::Unsupported("full-screen detection"))
    }
}

/// `None` behaves like an unsupported OS.
#[cfg(test)]
pub struct MockFullscreen(pub Option<bool>);

#[cfg(test)]
impl Fullscreen for MockFullscreen {
    fn is_fullscreen(&mut self) -> Result<bool, OsError> {
        self.0.ok_or(OsError::Unsupported("full-screen detection"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_busy_d3d_and_presentation_count() {
        // 1 = not present, 5 = accepts notifications, 6 = quiet time, 7 = app
        for (state, expected) in [
            (1, false),
            (2, true),
            (3, true),
            (4, true),
            (5, false),
            (6, false),
            (7, false),
        ] {
            assert_eq!(state_means_fullscreen(state), expected, "{state}");
        }
    }
}
