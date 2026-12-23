//! Global hotkey on Ctrl+Pause for Windows. With Ctrl held the key arrives as `VK_CANCEL` ("Break"), which the
//! global-shortcut plugin cannot register. Mechanism: `RegisterHotKey` on its own thread.

use super::OsError;

/// Whether Ctrl+Pause needs this module instead of the plugin.
pub const NEEDED: bool = cfg!(windows);

/// Modifiers held in addition to Ctrl.
#[derive(Debug, Clone, Copy, Default)]
pub struct Extra {
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

#[cfg(windows)]
pub use imp::BreakHotkey;

#[cfg(windows)]
mod imp {
    use super::{Extra, OsError};
    use std::sync::mpsc;
    use std::thread::JoinHandle;
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey, UnregisterHotKey,
        VK_CANCEL,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetMessageW, MSG, PostThreadMessageW, WM_HOTKEY, WM_QUIT,
    };

    /// Hotkey ids are per thread, and each thread here has one.
    const ID: i32 = 1;

    /// Registered until dropped.
    pub struct BreakHotkey {
        thread_id: u32,
        thread: Option<JoinHandle<()>>,
    }

    impl BreakHotkey {
        /// `on_press` runs on the hotkey thread and must not block: dropping waits for it.
        pub fn register(
            extra: Extra,
            on_press: impl Fn() + Send + 'static,
        ) -> Result<Self, OsError> {
            let mut mods = MOD_CONTROL | MOD_NOREPEAT;
            for (held, flag) in [
                (extra.alt, MOD_ALT),
                (extra.shift, MOD_SHIFT),
                (extra.win, MOD_WIN),
            ] {
                if held {
                    mods |= flag;
                }
            }
            let (tx, rx) = mpsc::channel();
            let thread = std::thread::spawn(move || unsafe {
                let registered = RegisterHotKey(None, ID, mods, VK_CANCEL.0.into());
                let ok = registered.is_ok();
                let _ = tx.send(registered.map(|()| GetCurrentThreadId()));
                if !ok {
                    return;
                }
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    if msg.message == WM_HOTKEY {
                        on_press();
                    }
                }
                let _ = UnregisterHotKey(None, ID);
            });
            let thread_id = rx
                .recv()
                .map_err(|e| OsError::Command(e.to_string()))?
                .map_err(|e| OsError::Command(e.message()))?;
            Ok(Self {
                thread_id,
                thread: Some(thread),
            })
        }
    }

    impl Drop for BreakHotkey {
        fn drop(&mut self) {
            let quit = unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
            if let (Ok(()), Some(thread)) = (quit, self.thread.take()) {
                let _ = thread.join();
            }
        }
    }
}

#[cfg(not(windows))]
pub struct BreakHotkey;

#[cfg(not(windows))]
impl BreakHotkey {
    pub fn register(_: Extra, _: impl Fn() + Send + 'static) -> Result<Self, OsError> {
        Err(OsError::Unsupported("break key"))
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
        VIRTUAL_KEY, VK_CANCEL, VK_CONTROL,
    };

    fn event(vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    dwFlags: flags,
                    ..Default::default()
                },
            },
        }
    }

    #[test]
    fn fires_and_is_free_again_after_drop() {
        let (tx, rx) = mpsc::channel();
        let first = BreakHotkey::register(Extra::default(), move || {
            let _ = tx.send(());
        })
        .unwrap();
        assert!(
            BreakHotkey::register(Extra::default(), || {}).is_err(),
            "taken while registered"
        );
        let down = KEYBD_EVENT_FLAGS(0);
        let keys = [
            event(VK_CONTROL, down),
            event(VK_CANCEL, down),
            event(VK_CANCEL, KEYEVENTF_KEYUP),
            event(VK_CONTROL, KEYEVENTF_KEYUP),
        ];
        // Without an interactive desktop Windows accepts no input; then only registering is tested.
        if unsafe { SendInput(&keys, std::mem::size_of::<INPUT>() as i32) } == 4 {
            rx.recv_timeout(Duration::from_secs(5)).unwrap();
        }
        drop(first);
        BreakHotkey::register(Extra::default(), || {}).unwrap();
    }
}
