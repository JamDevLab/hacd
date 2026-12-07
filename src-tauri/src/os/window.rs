//! Title and program of the focused window.

use super::OsError;

#[derive(Debug, Clone, PartialEq)]
pub struct WindowInfo {
    pub title: String,
    /// Executable file name only, never the path.
    pub process: String,
}

pub trait ActiveWindow: Send {
    fn read(&mut self) -> Result<WindowInfo, OsError>;
}

pub struct SystemWindow;

#[cfg(any(windows, test))]
fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

#[cfg(windows)]
impl ActiveWindow for SystemWindow {
    fn read(&mut self) -> Result<WindowInfo, OsError> {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Threading::{
            OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
            QueryFullProcessImageNameW,
        };
        use windows::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
        };
        use windows::core::PWSTR;

        let hwnd = unsafe { GetForegroundWindow() };
        let mut title_buf = [0u16; 512];
        let n = unsafe { GetWindowTextW(hwnd, &mut title_buf) }.max(0) as usize;
        let title = String::from_utf16_lossy(&title_buf[..n]);

        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        let mut process = String::new();
        if let Ok(handle) = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) } {
            let mut path = [0u16; 520];
            let mut len = path.len() as u32;
            let ok = unsafe {
                QueryFullProcessImageNameW(
                    handle,
                    PROCESS_NAME_WIN32,
                    PWSTR(path.as_mut_ptr()),
                    &mut len,
                )
            };
            if ok.is_ok() {
                process = file_name(&String::from_utf16_lossy(&path[..len as usize])).to_string();
            }
            let _ = unsafe { CloseHandle(handle) };
        }
        Ok(WindowInfo { title, process })
    }
}

// shortcut: Wayland offers no portable API for the focused window, X11 would need an extra crate.
// Upgrade when a Linux user asks for it.
#[cfg(not(windows))]
impl ActiveWindow for SystemWindow {
    fn read(&mut self) -> Result<WindowInfo, OsError> {
        Err(OsError::Unsupported("active window"))
    }
}

/// `None` behaves like an unsupported OS.
#[cfg(test)]
pub struct MockWindow(pub Option<WindowInfo>);

#[cfg(test)]
impl ActiveWindow for MockWindow {
    fn read(&mut self) -> Result<WindowInfo, OsError> {
        self.0.clone().ok_or(OsError::Unsupported("active window"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_file_name() {
        assert_eq!(file_name(r"C:\Program Files\App\app.exe"), "app.exe");
        assert_eq!(file_name("app.exe"), "app.exe");
    }
}
