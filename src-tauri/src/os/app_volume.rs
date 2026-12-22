//! Volume of one program in the system mixer. Windows: the audio sessions of Core Audio.
//! Linux: `pactl` sink inputs. A program shows up only after it has opened an audio stream.

use super::OsError;

fn not_playing(name: &str) -> OsError {
    OsError::Command(format!("no program \"{name}\" in the volume mixer"))
}

/// Stream numbers of `wanted` from `pactl -f json list sink-inputs`.
#[cfg(any(target_os = "linux", test))]
fn matching_streams(json: &str, wanted: &str) -> Vec<u64> {
    use super::process::base_name;
    let list: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let wanted = base_name(wanted);
    list.as_array()
        .into_iter()
        .flatten()
        .filter(|s| {
            ["application.process.binary", "application.name"]
                .iter()
                .filter_map(|key| s["properties"][*key].as_str())
                .any(|n| base_name(n) == wanted)
        })
        .filter_map(|s| s["index"].as_u64())
        .collect()
}

/// `level` is 0-100 (already validated).
#[cfg(target_os = "linux")]
pub fn set(name: &str, level: u8) -> Result<(), OsError> {
    let run = |args: &[&str]| {
        std::process::Command::new("pactl")
            .args(args)
            .output()
            .map_err(|e| OsError::Command(format!("pactl: {e}")))
    };
    let out = run(&["-f", "json", "list", "sink-inputs"])?;
    let streams = matching_streams(&String::from_utf8_lossy(&out.stdout), name);
    if streams.is_empty() {
        return Err(not_playing(name));
    }
    for index in streams {
        let set = run(&[
            "set-sink-input-volume",
            &index.to_string(),
            &format!("{level}%"),
        ])?;
        if !set.status.success() {
            return Err(OsError::Command("pactl could not set the volume".into()));
        }
    }
    Ok(())
}

// shortcut: macOS not implemented, upgrade when macOS CI exists.
#[cfg(not(any(windows, target_os = "linux")))]
pub fn set(_: &str, _: u8) -> Result<(), OsError> {
    Err(OsError::Unsupported("volume of one program"))
}

#[cfg(windows)]
pub use windows_impl::set;

#[cfg(windows)]
mod windows_impl {
    use super::{OsError, not_playing};
    use crate::os::process::base_name;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Media::Audio::{
        DEVICE_STATE_ACTIVE, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
        ISimpleAudioVolume, MMDeviceEnumerator, eRender,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    use windows::core::{Interface, PWSTR};

    fn err(e: windows::core::Error) -> OsError {
        OsError::Command(format!("volume mixer: {e}"))
    }

    /// File name of the program behind `pid`; `None` for the system sounds (pid 0) and
    /// processes this user may not query.
    fn program(pid: u32) -> Option<String> {
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let read = QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(path.as_mut_ptr()),
                &mut len,
            );
            let _ = CloseHandle(process);
            read.ok()?;
        }
        let path = String::from_utf16_lossy(&path[..len as usize]);
        path.rsplit('\\').next().map(Into::into)
    }

    /// Every output device has its own sessions, so all of them are searched.
    pub fn set(name: &str, level: u8) -> Result<(), OsError> {
        // Same reasoning as in `volume.rs` for ignoring the result.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let wanted = base_name(name);
        let mut found = false;
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(err)?;
            let devices = enumerator
                .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
                .map_err(err)?;
            for d in 0..devices.GetCount().map_err(err)? {
                let device = devices.Item(d).map_err(err)?;
                let manager: IAudioSessionManager2 =
                    device.Activate(CLSCTX_ALL, None).map_err(err)?;
                let sessions = manager.GetSessionEnumerator().map_err(err)?;
                for i in 0..sessions.GetCount().map_err(err)? {
                    let session = sessions.GetSession(i).map_err(err)?;
                    let control: IAudioSessionControl2 = session.cast().map_err(err)?;
                    let Ok(pid) = control.GetProcessId() else {
                        continue;
                    };
                    if program(pid).is_none_or(|p| base_name(&p) != wanted) {
                        continue;
                    }
                    let volume: ISimpleAudioVolume = session.cast().map_err(err)?;
                    volume
                        .SetMasterVolume(f32::from(level) / 100.0, std::ptr::null())
                        .map_err(err)?;
                    found = true;
                }
            }
        }
        found.then_some(()).ok_or_else(|| not_playing(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_stream_of_the_program() {
        let json = r#"[
            {"index":7,"properties":{"application.name":"Firefox","application.process.binary":"firefox"}},
            {"index":9,"properties":{"application.name":"Spotify"}},
            {"index":12,"properties":{"application.process.binary":"firefox"}}
        ]"#;
        assert_eq!(matching_streams(json, "Firefox.exe"), [7, 12]);
        assert_eq!(matching_streams(json, "spotify"), [9]);
        assert!(matching_streams(json, "fire").is_empty());
        assert!(matching_streams("", "firefox").is_empty());
    }
}
