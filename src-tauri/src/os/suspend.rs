//! Windows: sleep (not hibernate). `rundll32 powrprof.dll,SetSuspendState` hibernates on PCs
//! with hibernation enabled, so the API is called directly.

use windows::Win32::System::Power::SetSuspendState;

/// The call only returns after the PC woke up again, so it runs on its own thread.
pub fn sleep() {
    std::thread::spawn(|| {
        if !unsafe { SetSuspendState(false, false, false) } {
            log::warn!("sleep: SetSuspendState failed");
        }
    });
}
