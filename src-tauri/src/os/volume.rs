//! Windows master volume and mute of the default output device via Core Audio.

use super::OsError;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};

fn err(e: windows::core::Error) -> OsError {
    OsError::Command(format!("audio: {e}"))
}

fn endpoint() -> Result<IAudioEndpointVolume, OsError> {
    // Ignored on purpose: S_FALSE (already initialised) and RPC_E_CHANGED_MODE (thread uses
    // another apartment) both still allow the calls below. COM is not uninitialised because
    // the blocking pool reuses this thread.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(err)?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(err)?;
        device.Activate(CLSCTX_ALL, None).map_err(err)
    }
}

/// `level` is 0-100 (already validated).
pub fn set_volume(level: u8) -> Result<(), OsError> {
    let volume = endpoint()?;
    unsafe { volume.SetMasterVolumeLevelScalar(f32::from(level) / 100.0, std::ptr::null()) }
        .map_err(err)
}

pub fn set_mute(mute: bool) -> Result<(), OsError> {
    let volume = endpoint()?;
    unsafe { volume.SetMute(mute, std::ptr::null()) }.map_err(err)
}

/// Master volume as 0.0-1.0 and the mute flag of the default output device.
pub fn read() -> Result<(f32, bool), OsError> {
    let volume = endpoint()?;
    let level = unsafe { volume.GetMasterVolumeLevelScalar() }.map_err(err)?;
    let muted = unsafe { volume.GetMute() }.map_err(err)?;
    Ok((level, muted.as_bool()))
}
