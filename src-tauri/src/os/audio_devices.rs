//! Switching the default audio output or input device by (part of) its name.
//! Windows: Core Audio lists the devices, the undocumented `IPolicyConfig` sets the default
//! (the same call SoundSwitch and NirCmd use; there is no public API). Linux: `pactl`.

use super::OsError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    Output,
    Input,
}

/// Index of the device to use: an exact name first, then the first name that contains `wanted`.
#[cfg_attr(not(any(windows, target_os = "linux", test)), allow(dead_code))]
fn pick(names: &[String], wanted: &str) -> Option<usize> {
    let wanted = wanted.to_lowercase();
    let lower: Vec<String> = names.iter().map(|n| n.to_lowercase()).collect();
    lower
        .iter()
        .position(|n| *n == wanted)
        .or_else(|| lower.iter().position(|n| n.contains(&wanted)))
}

fn not_found(wanted: &str) -> OsError {
    OsError::Command(format!("no audio device matches \"{wanted}\""))
}

#[cfg(target_os = "linux")]
impl Direction {
    /// What `pactl` calls it: the list and the command that sets the default.
    fn pactl(self) -> (&'static str, &'static str) {
        match self {
            Direction::Output => ("sinks", "set-default-sink"),
            Direction::Input => ("sources", "set-default-source"),
        }
    }
}

/// `pactl -f json list sinks|sources` as (internal name, description). Every output also shows
/// up as a `.monitor` source (a recording of what it plays), which is no microphone.
#[cfg(any(target_os = "linux", test))]
fn parse_sinks(json: &str) -> Vec<(String, String)> {
    let list: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            Some((
                s["name"].as_str()?.into(),
                s["description"].as_str()?.into(),
            ))
        })
        .filter(|(name, _): &(String, String)| !name.ends_with(".monitor"))
        .collect()
}

/// Names of the active devices, as `set_default` matches them.
#[cfg(target_os = "linux")]
pub fn list(direction: Direction) -> Result<Vec<String>, OsError> {
    let out = std::process::Command::new("pactl")
        .args(["-f", "json", "list", direction.pactl().0])
        .output()
        .map_err(|e| OsError::Command(format!("pactl: {e}")))?;
    Ok(parse_sinks(&String::from_utf8_lossy(&out.stdout))
        .into_iter()
        .map(|s| s.1)
        .collect())
}

#[cfg(windows)]
pub fn list(direction: Direction) -> Result<Vec<String>, OsError> {
    windows_impl::list(direction)
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn list(_: Direction) -> Result<Vec<String>, OsError> {
    Err(OsError::Unsupported("audio devices"))
}

#[cfg(target_os = "linux")]
pub fn set_default(direction: Direction, wanted: &str) -> Result<(), OsError> {
    let run = |args: &[&str]| {
        std::process::Command::new("pactl")
            .args(args)
            .output()
            .map_err(|e| OsError::Command(format!("pactl: {e}")))
    };
    let out = run(&["-f", "json", "list", direction.pactl().0])?;
    let sinks = parse_sinks(&String::from_utf8_lossy(&out.stdout));
    let names: Vec<String> = sinks.iter().map(|s| s.1.clone()).collect();
    let (id, _) = &sinks[pick(&names, wanted).ok_or_else(|| not_found(wanted))?];
    // The id comes from pactl's own list, never from HA.
    let set = run(&[direction.pactl().1, id])?;
    set.status
        .success()
        .then_some(())
        .ok_or_else(|| OsError::Command("pactl could not set the default device".into()))
}

#[cfg(windows)]
pub fn set_default(direction: Direction, wanted: &str) -> Result<(), OsError> {
    windows_impl::set_default(direction, wanted)
}

// shortcut: macOS not implemented, upgrade when macOS CI exists.
#[cfg(not(any(windows, target_os = "linux")))]
pub fn set_default(_: Direction, _: &str) -> Result<(), OsError> {
    Err(OsError::Unsupported("audio devices"))
}

#[cfg(windows)]
#[allow(non_snake_case)] // COM method names of IPolicyConfig
mod windows_impl {
    use super::{Direction, OsError, not_found, pick};
    use std::ffi::c_void;
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Media::Audio::{
        DEVICE_STATE_ACTIVE, ERole, IMMDeviceEnumerator, MMDeviceEnumerator, eCapture,
        eCommunications, eConsole, eMultimedia, eRender,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
        STGM_READ, StructuredStorage::PropVariantToStringAlloc,
    };

    use windows::core::{GUID, HRESULT, PCWSTR};
    use windows_core::{IUnknown, IUnknown_Vtbl, interface};

    /// Only `SetDefaultEndpoint` is used; the other slots keep the vtable order of the
    /// Windows 10/11 `IPolicyConfig` and are never called.
    #[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
    unsafe trait IPolicyConfig: IUnknown {
        unsafe fn GetMixFormat(&self, device: PCWSTR, format: *mut *mut c_void) -> HRESULT;
        unsafe fn GetDeviceFormat(
            &self,
            device: PCWSTR,
            default: i32,
            format: *mut *mut c_void,
        ) -> HRESULT;
        unsafe fn ResetDeviceFormat(&self, device: PCWSTR) -> HRESULT;
        unsafe fn SetDeviceFormat(
            &self,
            device: PCWSTR,
            endpoint: *mut c_void,
            mix: *mut c_void,
        ) -> HRESULT;
        unsafe fn GetProcessingPeriod(
            &self,
            device: PCWSTR,
            default: i32,
            a: *mut i64,
            b: *mut i64,
        ) -> HRESULT;
        unsafe fn SetProcessingPeriod(&self, device: PCWSTR, period: *mut i64) -> HRESULT;
        unsafe fn GetShareMode(&self, device: PCWSTR, mode: *mut c_void) -> HRESULT;
        unsafe fn SetShareMode(&self, device: PCWSTR, mode: *mut c_void) -> HRESULT;
        unsafe fn GetPropertyValue(
            &self,
            device: PCWSTR,
            fx: i32,
            key: *const c_void,
            value: *mut c_void,
        ) -> HRESULT;
        unsafe fn SetPropertyValue(
            &self,
            device: PCWSTR,
            fx: i32,
            key: *const c_void,
            value: *mut c_void,
        ) -> HRESULT;
        unsafe fn SetDefaultEndpoint(&self, device: PCWSTR, role: ERole) -> HRESULT;
        unsafe fn SetEndpointVisibility(&self, device: PCWSTR, visible: i32) -> HRESULT;
    }

    const POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

    fn err(e: windows::core::Error) -> OsError {
        OsError::Command(format!("audio device: {e}"))
    }

    /// Active devices as (endpoint id, friendly name).
    fn devices(direction: Direction) -> Result<Vec<(Vec<u16>, String)>, OsError> {
        let flow = match direction {
            Direction::Output => eRender,
            Direction::Input => eCapture,
        };
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(err)?;
            let list = enumerator
                .EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)
                .map_err(err)?;
            let mut out = Vec::new();
            for i in 0..list.GetCount().map_err(err)? {
                let device = list.Item(i).map_err(err)?;
                let id = device.GetId().map_err(err)?;
                let mut wide = id.as_wide().to_vec();
                wide.push(0);
                CoTaskMemFree(Some(id.0 as _));
                let store = device.OpenPropertyStore(STGM_READ).map_err(err)?;
                let value = store.GetValue(&PKEY_Device_FriendlyName).map_err(err)?;
                let text = PropVariantToStringAlloc(&value).map_err(err)?;
                let name = text.to_string().unwrap_or_default();
                CoTaskMemFree(Some(text.0 as _));
                out.push((wide, name));
            }
            Ok(out)
        }
    }

    pub fn list(direction: Direction) -> Result<Vec<String>, OsError> {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Ok(devices(direction)?.into_iter().map(|d| d.1).collect())
    }

    pub fn set_default(direction: Direction, wanted: &str) -> Result<(), OsError> {
        // Same reasoning as in `volume.rs` for ignoring the result.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let list = devices(direction)?;
        let names: Vec<String> = list.iter().map(|d| d.1.clone()).collect();
        let (id, _) = &list[pick(&names, wanted).ok_or_else(|| not_found(wanted))?];
        unsafe {
            let policy: IPolicyConfig =
                CoCreateInstance(&POLICY_CONFIG_CLIENT, None, CLSCTX_ALL).map_err(err)?;
            for role in [eConsole, eMultimedia, eCommunications] {
                policy
                    .SetDefaultEndpoint(PCWSTR(id.as_ptr()), role)
                    .ok()
                    .map_err(err)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> Vec<String> {
        ["Speakers (Realtek)", "Headphones (USB DAC)", "Headphones"]
            .map(String::from)
            .to_vec()
    }

    #[test]
    fn exact_name_beats_a_partial_match() {
        assert_eq!(pick(&names(), "headphones"), Some(2));
    }

    #[test]
    fn partial_match_ignores_case_and_takes_the_first() {
        assert_eq!(pick(&names(), "usb"), Some(1));
        assert_eq!(pick(&names(), "REALTEK"), Some(0));
    }

    #[test]
    fn unknown_name_matches_nothing() {
        assert_eq!(pick(&names(), "hdmi"), None);
    }

    #[test]
    fn reads_pactl_json() {
        let json = r#"[{"name":"alsa_output.a","description":"Built-in Audio","index":1},{"name":"bluez_output.b","description":"Buds"},{"name":"alsa_output.a.monitor","description":"Monitor of Built-in Audio"}]"#;
        assert_eq!(
            parse_sinks(json),
            vec![
                ("alsa_output.a".into(), "Built-in Audio".into()),
                ("bluez_output.b".into(), "Buds".into())
            ]
        );
        assert!(parse_sinks("not json").is_empty());
    }
}
