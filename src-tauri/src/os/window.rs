//! Title and program of the focused window, and which programs have a window open.

use super::OsError;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub struct WindowInfo {
    pub title: String,
    /// Executable file name only, never the path.
    pub process: String,
}

pub trait ActiveWindow: Send {
    fn read(&mut self) -> Result<WindowInfo, OsError>;
    /// Programs with an open window. Empty where `HAS_WINDOW_LIST` is false.
    fn programs(&mut self) -> BTreeSet<String>;
}

/// Wayland tells no program about the windows of others.
pub const HAS_WINDOW_LIST: bool = cfg!(windows);

pub struct SystemWindow;

#[cfg(any(windows, test))]
fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// File name of the program a window belongs to; empty if Windows does not tell.
#[cfg(windows)]
fn program_of(hwnd: windows::Win32::Foundation::HWND) -> String {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
    use windows::core::PWSTR;

    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    let Ok(handle) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
        return String::new();
    };
    let mut path = [0u16; 520];
    let mut len = path.len() as u32;
    let buffer = PWSTR(path.as_mut_ptr());
    let ok = unsafe { QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, buffer, &mut len) };
    let _ = unsafe { CloseHandle(handle) };
    if ok.is_err() {
        return String::new();
    }
    file_name(&String::from_utf16_lossy(&path[..len as usize])).to_string()
}

/// What the taskbar would show: visible (also minimized) windows with a title.
///
/// shortcut: Store apps all belong to `ApplicationFrameHost.exe`; look up their core window if someone needs them.
#[cfg(windows)]
unsafe extern "system" fn add_program(
    hwnd: windows::Win32::Foundation::HWND,
    list: windows::Win32::Foundation::LPARAM,
) -> windows::core::BOOL {
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetShellWindow, GetWindowLongW, GetWindowTextLengthW, IsWindowVisible,
        WS_EX_TOOLWINDOW,
    };

    let mut cloaked = 0u32;
    let real = unsafe {
        // Suspended Store apps keep a window that is "visible" but cloaked.
        let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
        IsWindowVisible(hwnd).as_bool()
            && cloaked == 0
            && hwnd != GetShellWindow()
            && GetWindowTextLengthW(hwnd) > 0
            && GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0
    };
    if real {
        unsafe { &mut *(list.0 as *mut BTreeSet<String>) }.insert(program_of(hwnd));
    }
    true.into()
}

#[cfg(windows)]
impl ActiveWindow for SystemWindow {
    fn programs(&mut self) -> BTreeSet<String> {
        use windows::Win32::Foundation::LPARAM;
        use windows::Win32::UI::WindowsAndMessaging::EnumWindows;

        let mut list = BTreeSet::new();
        let _ = unsafe { EnumWindows(Some(add_program), LPARAM(&raw mut list as isize)) };
        list
    }

    fn read(&mut self) -> Result<WindowInfo, OsError> {
        use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW};

        let hwnd = unsafe { GetForegroundWindow() };
        let mut title_buf = [0u16; 512];
        let n = unsafe { GetWindowTextW(hwnd, &mut title_buf) }.max(0) as usize;
        let title = String::from_utf16_lossy(&title_buf[..n]);

        let process = program_of(hwnd);
        Ok(WindowInfo { title, process })
    }
}

// shortcut: Wayland offers no portable API for the focused window, X11 would need an extra crate.
// Upgrade when a Linux user asks for it.
#[cfg(not(windows))]
impl ActiveWindow for SystemWindow {
    fn programs(&mut self) -> BTreeSet<String> {
        BTreeSet::new()
    }

    fn read(&mut self) -> Result<WindowInfo, OsError> {
        Err(OsError::Unsupported("active window"))
    }
}

/// Windows: keeps a shown window off the screen while it takes its size and draws (DWM cloaking).
#[cfg(windows)]
pub fn set_cloaked(window: &tauri::WebviewWindow, cloaked: bool) {
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
    use windows::core::BOOL;

    let Ok(hwnd) = window.hwnd() else { return };
    let value = BOOL::from(cloaked);
    let result = unsafe { DwmSetWindowAttribute(hwnd, DWMWA_CLOAK, (&raw const value).cast(), 4) };
    if let Err(e) = result {
        log::warn!("window cloak={cloaked}: {e}");
    }
}

#[cfg(not(windows))]
pub fn set_cloaked(_window: &tauri::WebviewWindow, _cloaked: bool) {}

/// `None` behaves like an unsupported OS.
#[cfg(test)]
pub struct MockWindow(pub Option<WindowInfo>);

#[cfg(test)]
impl ActiveWindow for MockWindow {
    fn programs(&mut self) -> BTreeSet<String> {
        self.0.iter().map(|w| w.process.clone()).collect()
    }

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
