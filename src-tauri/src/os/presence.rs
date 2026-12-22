//! Whether a camera or microphone is in use right now. Only yes/no, never which program.

use super::OsError;

pub trait Presence: Send {
    fn camera_in_use(&mut self) -> Result<bool, OsError>;
    fn microphone_in_use(&mut self) -> Result<bool, OsError>;
}

pub struct SystemPresence;

/// A Windows consent-store entry counts as "in use" while its last start is newer than its last
/// stop. Older builds write 0 as stop while capturing, some Win11 builds keep the previous one.
#[cfg(any(windows, test))]
fn consent_in_use(last_used_start: u64, last_used_stop: u64) -> bool {
    last_used_start > last_used_stop
}

/// Windows: `HKCU\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<kind>`,
/// one subkey per app, desktop apps below `NonPackaged`.
#[cfg(windows)]
fn consent_store_in_use(kind: &str) -> Result<bool, OsError> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};

    fn any_in_use(key: &RegKey, depth: u8) -> bool {
        let start: Option<u64> = key.get_value("LastUsedTimeStart").ok();
        let stop: Option<u64> = key.get_value("LastUsedTimeStop").ok();
        if consent_in_use(start.unwrap_or(0), stop.unwrap_or(u64::MAX)) {
            return true;
        }
        depth > 0
            && key
                .enum_keys()
                .flatten()
                .filter_map(|name| key.open_subkey_with_flags(name, KEY_READ).ok())
                .any(|sub| any_in_use(&sub, depth - 1))
    }

    let path = format!(
        r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\{kind}"
    );
    let root = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(path, KEY_READ)
        .map_err(|_| OsError::Unsupported("consent store not found"))?;
    Ok(any_in_use(&root, 2))
}

#[cfg(windows)]
impl Presence for SystemPresence {
    fn camera_in_use(&mut self) -> Result<bool, OsError> {
        super::camera::in_use().map_or_else(|| consent_store_in_use("webcam"), Ok)
    }

    fn microphone_in_use(&mut self) -> Result<bool, OsError> {
        capture_session_active().or_else(|_| consent_store_in_use("microphone"))
    }
}

/// Whether any program records from an active input device (Core Audio sessions).
#[cfg(windows)]
fn capture_session_active() -> Result<bool, OsError> {
    use windows::Win32::Media::Audio::{
        AudioSessionStateActive, DEVICE_STATE_ACTIVE, IAudioSessionManager2, IMMDevice,
        IMMDeviceEnumerator, MMDeviceEnumerator, eCapture,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
    };

    fn recording(device: &IMMDevice) -> windows::core::Result<bool> {
        unsafe {
            let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
            let sessions = manager.GetSessionEnumerator()?;
            for i in 0..sessions.GetCount()? {
                if sessions.GetSession(i)?.GetState()? == AudioSessionStateActive {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    let err = |e: windows::core::Error| OsError::Command(format!("capture sessions: {e}"));
    // Same reasoning as in `volume.rs` for ignoring the result.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut result = Ok(false);
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(err)?;
        let devices = enumerator
            .EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)
            .map_err(err)?;
        for d in 0..devices.GetCount().map_err(err)? {
            // One unreadable device must not hide a recording on another one.
            match devices.Item(d).and_then(|device| recording(&device)) {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(e) => result = Err(err(e)),
            }
        }
    }
    result
}

/// A `/proc/<pid>/fd/*` link target of a video capture device.
#[cfg(any(target_os = "linux", test))]
fn is_video_device(link_target: &str) -> bool {
    link_target
        .strip_prefix("/dev/video")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// `/proc/asound/card*/pcm*c/sub*/status` of an open capture stream.
#[cfg(any(target_os = "linux", test))]
fn asound_status_running(status: &str) -> bool {
    status.lines().any(|l| l.trim() == "state: RUNNING")
}

/// `pactl list short sources`: an input device some program records from. Every output also has a
/// `.monitor` source, which is no microphone.
#[cfg(any(target_os = "linux", test))]
fn source_recording(list: &str) -> bool {
    list.lines().any(|line| {
        let mut fields = line.split('\t');
        let name = fields.nth(1).unwrap_or_default();
        !name.ends_with(".monitor") && fields.next_back().map(str::trim) == Some("RUNNING")
    })
}

#[cfg(target_os = "linux")]
fn alsa_recording() -> Result<bool, OsError> {
    let cards = std::fs::read_dir("/proc/asound")
        .map_err(|_| OsError::Unsupported("no sound card found"))?;
    let statuses = cards
        .flatten()
        .filter(|c| c.file_name().to_string_lossy().starts_with("card"))
        .filter_map(|c| std::fs::read_dir(c.path()).ok())
        .flat_map(|pcms| pcms.flatten())
        .filter(|p| {
            let n = p.file_name().to_string_lossy().into_owned();
            n.starts_with("pcm") && n.ends_with('c')
        })
        .filter_map(|p| std::fs::read_dir(p.path()).ok())
        .flat_map(|subs| subs.flatten())
        .map(|s| s.path().join("status"));
    Ok(statuses
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .any(|t| asound_status_running(&t)))
}

/// Linux: a process holds `/dev/video*` open (only our own user's processes are readable) and ALSA
/// reports a running capture substream (`/proc/asound`). Bluetooth headsets bypass ALSA, so the
/// sound server is asked as well (`pactl`, PipeWire and PulseAudio).
#[cfg(target_os = "linux")]
impl Presence for SystemPresence {
    fn camera_in_use(&mut self) -> Result<bool, OsError> {
        let has_camera = std::fs::read_dir("/dev")
            .map(|d| {
                d.flatten()
                    .any(|e| is_video_device(&format!("/dev/{}", e.file_name().to_string_lossy())))
            })
            .unwrap_or(false);
        if !has_camera {
            return Err(OsError::Unsupported("no camera found"));
        }
        let Ok(procs) = std::fs::read_dir("/proc") else {
            return Err(OsError::Unsupported("/proc not readable"));
        };
        Ok(procs
            .flatten()
            .filter(|p| {
                p.file_name()
                    .to_string_lossy()
                    .bytes()
                    .all(|b| b.is_ascii_digit())
            })
            .filter_map(|p| std::fs::read_dir(p.path().join("fd")).ok())
            .flat_map(|fds| fds.flatten())
            .filter_map(|fd| std::fs::read_link(fd.path()).ok())
            .any(|target| target.to_str().is_some_and(is_video_device)))
    }

    fn microphone_in_use(&mut self) -> Result<bool, OsError> {
        let alsa = alsa_recording();
        if let Ok(true) = alsa {
            return alsa;
        }
        let args = ["list", "short", "sources"].map(String::from);
        match super::capture::run_capture("pactl", &args, std::time::Duration::from_secs(2)) {
            Some(list) => Ok(source_recording(&list)),
            None => alsa,
        }
    }
}

// shortcut: macOS not implemented, upgrade when macOS CI exists.
#[cfg(not(any(windows, target_os = "linux")))]
impl Presence for SystemPresence {
    fn camera_in_use(&mut self) -> Result<bool, OsError> {
        Err(OsError::Unsupported("camera"))
    }

    fn microphone_in_use(&mut self) -> Result<bool, OsError> {
        Err(OsError::Unsupported("microphone"))
    }
}

/// `None` behaves like an unsupported OS.
#[cfg(test)]
pub struct MockPresence {
    pub camera: Option<bool>,
    pub microphone: Option<bool>,
}

#[cfg(test)]
impl Presence for MockPresence {
    fn camera_in_use(&mut self) -> Result<bool, OsError> {
        self.camera.ok_or(OsError::Unsupported("camera"))
    }

    fn microphone_in_use(&mut self) -> Result<bool, OsError> {
        self.microphone.ok_or(OsError::Unsupported("microphone"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consent_needs_a_start_newer_than_the_stop() {
        assert!(consent_in_use(133_000_000_000, 0));
        assert!(consent_in_use(133_000_000_000, 132_000_000_000)); // Win11: stop of the previous use
        assert!(!consent_in_use(133_000_000_000, 133_000_000_500));
        assert!(!consent_in_use(0, 0));
    }

    #[test]
    fn video_device_links() {
        assert!(is_video_device("/dev/video0"));
        assert!(is_video_device("/dev/video12"));
        assert!(!is_video_device("/dev/video"));
        assert!(!is_video_device("/dev/video0-extra"));
        assert!(!is_video_device("/dev/null"));
        assert!(!is_video_device("socket:[1234]"));
    }

    #[test]
    fn recording_source_of_the_sound_server() {
        let source =
            |name: &str, state: &str| format!("52\t{name}\tPipeWire\ts16le 1ch 16000Hz\t{state}\n");
        let headset = "bluez_input.AA_BB_CC_DD_EE_FF.0";
        assert!(source_recording(&source(headset, "RUNNING")));
        assert!(!source_recording(&source(headset, "SUSPENDED")));
        let music = source("alsa_output.pci-0000.monitor", "RUNNING");
        assert!(!source_recording(
            &(music.clone() + &source(headset, "IDLE"))
        ));
        assert!(source_recording(&(music + &source(headset, "RUNNING"))));
        assert!(!source_recording(""));
    }

    #[test]
    fn asound_status() {
        assert!(asound_status_running(
            "state: RUNNING\nowner_pid   : 1234\ntrigger_time: 1.2\n"
        ));
        assert!(!asound_status_running("closed\n"));
        assert!(!asound_status_running("state: PREPARED\n"));
    }

    #[test]
    #[cfg_attr(not(target_os = "linux"), ignore)]
    fn real_reads_do_not_panic() {
        let mut p = SystemPresence;
        let _ = p.camera_in_use();
        let _ = p.microphone_in_use();
    }
}
