//! Paired Bluetooth devices and whether they are connected. Windows: device enumeration (classic
//! and low energy). Linux: BlueZ on the system bus. Nothing is searched for or connected.

use std::collections::BTreeMap;

pub trait Bluetooth: Send {
    /// Name of each paired device and whether it is connected. `None` without Bluetooth.
    fn devices(&mut self) -> Option<BTreeMap<String, bool>>;
}

pub struct SystemBluetooth;

/// Two devices can have the same name (the two halves of a headset): one connected is enough.
#[cfg(any(target_os = "linux", test))]
fn merged(list: impl Iterator<Item = (String, bool)>) -> BTreeMap<String, bool> {
    let mut out = BTreeMap::new();
    for (name, connected) in list.filter(|(name, _)| !name.is_empty()) {
        *out.entry(name).or_default() |= connected;
    }
    out
}

#[cfg(target_os = "linux")]
impl Bluetooth for SystemBluetooth {
    fn devices(&mut self) -> Option<BTreeMap<String, bool>> {
        use dbus::arg::prop_cast;
        use dbus::blocking::Connection;
        use dbus::blocking::stdintf::org_freedesktop_dbus::ObjectManager;

        let conn = Connection::new_system().ok()?;
        let bluez = conn.with_proxy("org.bluez", "/", std::time::Duration::from_secs(2));
        let objects = bluez.get_managed_objects().ok()?;
        if !objects
            .values()
            .any(|o| o.contains_key("org.bluez.Adapter1"))
        {
            return None;
        }
        let devices = objects.values().filter_map(|o| o.get("org.bluez.Device1"));
        Some(merged(devices.filter_map(|d| {
            let is = |key| prop_cast::<bool>(d, key).copied().unwrap_or_default();
            let name = prop_cast::<String>(d, "Alias")?.clone();
            is("Paired").then(|| (name, is("Connected")))
        })))
    }
}

#[cfg(windows)]
impl Bluetooth for SystemBluetooth {
    fn devices(&mut self) -> Option<BTreeMap<String, bool>> {
        use windows::Devices::Bluetooth::{
            BluetoothConnectionStatus, BluetoothDevice, BluetoothLEDevice,
        };
        use windows::Devices::Enumeration::DeviceInformation;
        use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
        use windows::core::{HSTRING, Result};

        fn names(selector: Result<HSTRING>) -> Result<Vec<String>> {
            let found = DeviceInformation::FindAllAsyncAqsFilter(&selector?)?.join()?;
            (0..found.Size()?)
                .map(|i| Ok(found.GetAt(i)?.Name()?.to_string()))
                .collect()
        }

        // Ignored on purpose, same reasoning as in os/volume.rs.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let on = BluetoothConnectionStatus::Connected;
        let classic = names(BluetoothDevice::GetDeviceSelectorFromPairingState(true));
        let low_energy = names(BluetoothLEDevice::GetDeviceSelectorFromPairingState(true));
        if classic.is_err() && low_energy.is_err() {
            return None;
        }
        let connected: Vec<_> = [
            BluetoothDevice::GetDeviceSelectorFromConnectionStatus(on),
            BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(on),
        ]
        .into_iter()
        .flat_map(|s| names(s).unwrap_or_default())
        .collect();
        let paired = classic.into_iter().chain(low_energy).flatten();
        Some(
            paired
                .filter(|n| !n.is_empty())
                .map(|n| (n.clone(), connected.contains(&n)))
                .collect(),
        )
    }
}

// shortcut: macOS not implemented, upgrade when macOS CI exists.
#[cfg(not(any(windows, target_os = "linux")))]
impl Bluetooth for SystemBluetooth {
    fn devices(&mut self) -> Option<BTreeMap<String, bool>> {
        None
    }
}

#[cfg(test)]
pub struct MockBluetooth(pub Vec<(&'static str, bool)>);

#[cfg(test)]
impl Bluetooth for MockBluetooth {
    fn devices(&mut self) -> Option<BTreeMap<String, bool>> {
        Some(merged(self.0.iter().map(|(n, c)| (n.to_string(), *c))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_name_counts_once_and_nameless_devices_not_at_all() {
        let list = MockBluetooth(vec![("Buds", false), ("Buds", true), ("", true)]).devices();
        assert_eq!(list, Some(BTreeMap::from([("Buds".into(), true)])));
    }
}
