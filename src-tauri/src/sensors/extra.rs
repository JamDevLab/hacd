//! Sensors the user adds by picking a target: more drives, more network interfaces, programs, services,
//! windows, Bluetooth devices.
//! Their `unique_id` contains the target's name, so it stays the same in every session.

use super::network::rate_sensors;
use super::script::intern;
use super::system::disk_sensor;
use crate::ha::webhook::{Sensor, SensorType};
use crate::os::disk::DiskReading;
use crate::os::network::NetRates;
use crate::os::process::is_running;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet, HashSet};

const MAX_PER_KIND: usize = 10;
const MAX_NAME_CHARS: usize = 100;
const PREFIXES: [&str; 8] = [
    "disk_usage_",
    "network_received_",
    "network_sent_",
    "process_",
    "service_",
    "window_",
    "bluetooth_",
    "title_",
];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExtraSensors {
    /// Mount points (`D:\`, `/mnt/data`).
    pub disks: Vec<String>,
    pub interfaces: Vec<String>,
    /// Program names (`steam.exe`).
    pub processes: Vec<String>,
    /// Windows service names (`Spooler`).
    pub services: Vec<String>,
    /// Programs whose open window counts, not the process.
    pub windows: Vec<String>,
    /// Names of paired Bluetooth devices.
    pub bluetooth: Vec<String>,
    /// Texts to look for in the focused window's title. Only on or off leaves the PC.
    pub titles: Vec<String>,
}

/// `D:\` → `d`, `/mnt/data` → `mnt_data`, `/` → `root`. Other letters keep their code point so
/// two names never look the same only because of an umlaut.
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        match c {
            c if c.is_ascii_alphanumeric() => out.push(c),
            c if c.is_alphanumeric() => out.push_str(&format!("u{:x}", c as u32)),
            _ if !out.is_empty() && !out.ends_with('_') => out.push('_'),
            _ => {}
        }
    }
    match out.trim_end_matches('_') {
        "" => "root".into(),
        s => s.into(),
    }
}

impl ExtraSensors {
    pub fn check(&self) -> Result<(), String> {
        for list in [
            &self.disks,
            &self.interfaces,
            &self.processes,
            &self.services,
            &self.windows,
            &self.bluetooth,
            &self.titles,
        ] {
            if list.len() > MAX_PER_KIND {
                return Err(format!(
                    "At most {MAX_PER_KIND} additional sensors per kind."
                ));
            }
            let mut seen = HashSet::new();
            for name in list {
                let len = name.trim().chars().count();
                if !(1..=MAX_NAME_CHARS).contains(&len) || name.chars().any(char::is_control) {
                    return Err(format!("Name: 1 to {MAX_NAME_CHARS} characters."));
                }
                if !seen.insert(slug(name)) {
                    return Err(format!("\"{name}\" is already in the list."));
                }
            }
        }
        Ok(())
    }

    fn ids(&self) -> impl Iterator<Item = String> {
        let with = |prefix, list: &[String]| {
            list.iter()
                .map(|n| format!("{prefix}{}", slug(n)))
                .collect::<Vec<_>>()
        };
        with(PREFIXES[0], &self.disks)
            .into_iter()
            .chain(with(PREFIXES[1], &self.interfaces))
            .chain(with(PREFIXES[2], &self.interfaces))
            .chain(with(PREFIXES[3], &self.processes))
            .chain(with(PREFIXES[4], &self.services))
            .chain(with(PREFIXES[5], &self.windows))
            .chain(with(PREFIXES[6], &self.bluetooth))
            .chain(with(PREFIXES[7], &self.titles))
    }

    /// `id` belongs to this module but the user removed its target.
    pub fn is_removed(&self, id: &str) -> bool {
        PREFIXES.iter().any(|p| id.starts_with(p)) && !self.ids().any(|own| own == id)
    }
}

/// The same sensor under the id and name of one target.
fn renamed(s: Sensor, target: &str) -> Sensor {
    let label = target.trim_end_matches('\\');
    Sensor {
        unique_id: intern(&format!("{}_{}", s.unique_id, slug(target))),
        name: intern(&format!("{} {label}", s.name)),
        ..s
    }
}

/// `false`: the drive, adapter or service is not there right now.
pub(super) fn or_unavailable(s: Sensor, there: bool) -> Sensor {
    if there {
        s
    } else {
        Sensor {
            state: json!("unavailable"),
            ..s
        }
    }
}

pub fn disk_sensors(mount: &str, d: Option<DiskReading>) -> Sensor {
    let reading = d.unwrap_or(DiskReading {
        total_bytes: 0,
        free_bytes: 0,
    });
    or_unavailable(renamed(disk_sensor(&reading), mount), d.is_some())
}

pub fn interface_sensors(name: &str, r: Option<NetRates>) -> Vec<Sensor> {
    let rates = r.unwrap_or(NetRates {
        received_kbps: 0.0,
        sent_kbps: 0.0,
    });
    rate_sensors(&rates)
        .into_iter()
        .map(|s| or_unavailable(renamed(s, name), r.is_some()))
        .collect()
}

pub fn process_sensor(program: &str, running: &BTreeSet<String>) -> Sensor {
    Sensor::new(
        SensorType::BinarySensor,
        intern(&format!("process_{}", slug(program))),
        intern(&format!("{program} running")),
        "mdi:application-cog",
        json!(is_running(program, running)),
    )
    .device_class("running")
}

/// `running` is `None` when Windows knows no such service.
pub fn service_sensor(name: &str, running: Option<bool>) -> Sensor {
    let s = Sensor::new(
        SensorType::BinarySensor,
        intern(&format!("service_{}", slug(name))),
        intern(&format!("Service {name}")),
        "mdi:cog-play",
        json!(running.unwrap_or(false)),
    )
    .device_class("running");
    or_unavailable(s, running.is_some())
}

pub fn window_sensor(program: &str, open: &BTreeSet<String>) -> Sensor {
    Sensor::new(
        SensorType::BinarySensor,
        intern(&format!("window_{}", slug(program))),
        intern(&format!("{program} window")),
        "mdi:application-outline",
        json!(is_running(program, open)),
    )
    .device_class("opening")
}

/// `title` is `None` when the system does not tell.
pub fn title_sensor(text: &str, title: Option<&str>) -> Sensor {
    let found = title.map(|t| t.to_lowercase().contains(&text.trim().to_lowercase()));
    let s = Sensor::new(
        SensorType::BinarySensor,
        intern(&format!("title_{}", slug(text))),
        intern(&format!("Window title contains {text}")),
        "mdi:text-search",
        json!(found.unwrap_or(false)),
    );
    or_unavailable(s, found.is_some())
}

/// Unavailable without Bluetooth and for a device that is no longer paired.
pub fn bluetooth_sensor(name: &str, devices: Option<&BTreeMap<String, bool>>) -> Sensor {
    let connected = devices.and_then(|d| d.get(name));
    let s = Sensor::new(
        SensorType::BinarySensor,
        intern(&format!("bluetooth_{}", slug(name))),
        intern(&format!("Bluetooth {name}")),
        "mdi:bluetooth",
        json!(connected.copied().unwrap_or(false)),
    )
    .device_class("connectivity");
    or_unavailable(s, connected.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn slugs_are_stable_and_distinct() {
        assert_eq!(slug("D:\\"), "d");
        assert_eq!(slug("/mnt/data"), "mnt_data");
        assert_eq!(slug("/"), "root");
        assert_eq!(slug("Ethernet 2"), "ethernet_2");
        assert_ne!(slug("Büro"), slug("Buro"));
    }

    #[test]
    fn check_refuses_duplicates_and_bad_names() {
        let with = |processes| ExtraSensors {
            processes,
            ..Default::default()
        };
        assert!(with(list(&["steam.exe", "obs64.exe"])).check().is_ok());
        assert!(with(list(&["steam.exe", "Steam.exe"])).check().is_err());
        assert!(with(list(&[" "])).check().is_err());
        assert!(with(vec!["a".into(); 11]).check().is_err());
    }

    #[test]
    fn only_own_ids_without_a_target_are_removed() {
        let e = ExtraSensors {
            interfaces: list(&["eth0"]),
            ..Default::default()
        };
        assert!(!e.is_removed("network_sent_eth0"));
        assert!(e.is_removed("network_sent_wlan0"));
        assert!(e.is_removed("disk_usage_d"));
        for other in ["disk_usage", "network_sent", "script_x", "cpu_usage"] {
            assert!(!e.is_removed(other), "{other}");
        }
    }

    #[test]
    fn unknown_service_is_unavailable() {
        let s = service_sensor("Spooler", Some(true));
        assert_eq!((s.unique_id, s.state), ("service_spooler", json!(true)));
        assert_eq!(service_sensor("Spoler", None).state, json!("unavailable"));
    }

    #[test]
    fn title_rule_sends_on_or_off_and_never_the_title() {
        let s = title_sensor("Besprechung", Some("BESPRECHUNG mit Dana | Teams"));
        assert_eq!((s.unique_id, &s.state), ("title_besprechung", &json!(true)));
        assert!(!serde_json::to_string(&s).unwrap().contains("Dana"));
        assert_eq!(title_sensor("Übung", Some("übung.docx")).state, json!(true));
        assert_eq!(title_sensor("Zoom", Some("")).state, json!(false));
        assert_eq!(title_sensor("Zoom", None).state, json!("unavailable"));
        let e = ExtraSensors {
            titles: list(&["Zoom"]),
            ..Default::default()
        };
        assert!(!e.is_removed("title_zoom") && e.is_removed("title_teams"));
    }

    #[test]
    fn unpaired_device_is_unavailable_and_an_absent_one_is_off() {
        let paired = BTreeMap::from([("WH-1000".to_string(), false)]);
        let s = bluetooth_sensor("WH-1000", Some(&paired));
        assert_eq!((s.unique_id, s.state), ("bluetooth_wh_1000", json!(false)));
        for s in [
            bluetooth_sensor("Mouse", Some(&paired)),
            bluetooth_sensor("Mouse", None),
        ] {
            assert_eq!(s.state, json!("unavailable"));
        }
    }

    #[test]
    fn unplugged_drive_is_unavailable() {
        let s = disk_sensors("D:\\", None);
        assert_eq!((s.unique_id, s.name), ("disk_usage_d", "Disk usage D:"));
        assert_eq!(s.state, json!("unavailable"));
    }
}
