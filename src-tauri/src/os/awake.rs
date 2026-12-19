//! Keeps the PC from sleeping (`command_keep_awake`) until `set(false)` or until the app quits.
//! Windows: `SetThreadExecutionState` on a thread that stays alive (the state belongs to the
//! thread). Linux: `systemd-inhibit` around `cat`; when the app dies, stdin closes and the lock goes.

use super::OsError;
use crate::sync::lock;
use std::sync::Mutex;

pub fn set(on: bool) -> Result<(), OsError> {
    let mut held = lock(&HELD);
    held.take(); // dropping the old hold releases it
    if on {
        *held = Some(imp::hold()?);
    }
    Ok(())
}

pub fn is_on() -> bool {
    lock(&HELD).is_some()
}

static HELD: Mutex<Option<imp::Hold>> = Mutex::new(None);

#[cfg(windows)]
mod imp {
    use super::OsError;
    use std::sync::mpsc;
    use windows::Win32::System::Power::{
        ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
    };

    /// Dropping the sender ends the thread, which clears the request.
    pub struct Hold(#[allow(dead_code)] mpsc::Sender<()>);

    pub fn hold() -> Result<Hold, OsError> {
        let (tx, rx) = mpsc::channel::<()>();
        std::thread::spawn(move || {
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED)
            };
            let _ = rx.recv(); // returns when the sender is dropped
            unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
        });
        Ok(Hold(tx))
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::OsError;
    use std::process::{Child, ChildStdin, Command, Stdio};

    pub struct Hold(Child, #[allow(dead_code)] Option<ChildStdin>);

    pub fn hold() -> Result<Hold, OsError> {
        let mut child = Command::new("systemd-inhibit")
            .args([
                "--what=idle:sleep",
                "--who=HA Companion Desktop",
                "--why=Requested by Home Assistant",
                "cat",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| OsError::Command(format!("systemd-inhibit: {e}")))?;
        let stdin = child.stdin.take();
        Ok(Hold(child, stdin))
    }

    impl Drop for Hold {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod imp {
    use super::OsError;

    pub struct Hold;

    pub fn hold() -> Result<Hold, OsError> {
        Err(OsError::Unsupported("keep awake"))
    }
}
