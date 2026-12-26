//! Turns OS readings into HA sensors and decides what needs to be sent.

pub mod capabilities;
mod collect;
mod desktop;
pub mod extra;
mod hardware;
pub mod home;
mod media;
mod network;
mod power;
mod presence;
pub mod probes;
mod registry;
pub mod script;
pub mod script_runner;
mod system;
mod upkeep;
mod wifi;

pub use collect::Sources;
pub use registry::Registrations;
pub use system::system_sensors;

use crate::ha::webhook::Sensor;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    System,
    Power,
    Network,
    HomeOffice,
}

/// One switchable sensor. `id` is the HA `unique_id`.
pub struct SensorDef {
    pub id: &'static str,
    pub group: Group,
    pub default_on: bool,
}

const fn def(id: &'static str, group: Group, default_on: bool) -> SensorDef {
    SensorDef {
        id,
        group,
        default_on,
    }
}

/// Everything the user can switch, in display order. Only the first three were there before M6
/// and stay on by default; everything else is opt-in.
pub const CATALOG: [SensorDef; 33] = [
    def("cpu_usage", Group::System, true),
    def("memory_usage", Group::System, true),
    def("last_boot", Group::System, true),
    def("disk_usage", Group::System, false),
    def("cpu_temperature", Group::System, false),
    def("gpu_temperature", Group::System, false),
    def("gpu_load", Group::System, false),
    def("pending_updates", Group::System, false),
    def("restart_required", Group::System, false),
    def("print_jobs", Group::System, false),
    def("battery_level", Group::Power, false),
    def("battery_charging", Group::Power, false),
    def("local_ip", Group::Network, false),
    def("network_received", Group::Network, false),
    def("network_sent", Group::Network, false),
    def("vpn_active", Group::Network, false),
    def("wifi_ssid", Group::Network, false),
    def("wifi_signal", Group::Network, false),
    def("connection_latency", Group::Network, false),
    def("external_ip", Group::Network, false),
    def("idle_time", Group::HomeOffice, false),
    def("user_active", Group::HomeOffice, false),
    def("camera_in_use", Group::HomeOffice, false),
    def("microphone_in_use", Group::HomeOffice, false),
    def("session_locked", Group::HomeOffice, false),
    def("monitor_on", Group::HomeOffice, false),
    def("fullscreen_app", Group::HomeOffice, false),
    def("active_window", Group::HomeOffice, false),
    def("active_window_title", Group::HomeOffice, false),
    def("volume_level", Group::System, false),
    def("volume_muted", Group::System, false),
    def("audio_playing", Group::System, false),
    def("now_playing", Group::HomeOffice, false),
];

/// Sensors measured over the network in the sensor loop, not by `Sources::collect`.
pub const NETWORK_PROBES: [&str; 2] = ["connection_latency", "external_ip"];

/// Ids that are read every few seconds instead of every 30 s.
pub const FAST_IDS: [&str; 4] = [
    "camera_in_use",
    "microphone_in_use",
    "now_playing",
    "audio_playing",
];

/// User choices by sensor id. Ids not in the map use the catalog default, so old settings files
/// and partial maps keep the previous three sensors on.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SensorToggles(BTreeMap<String, bool>);

impl SensorToggles {
    pub fn is_on(&self, id: &str) -> bool {
        self.0
            .get(id)
            .copied()
            .unwrap_or_else(|| CATALOG.iter().any(|d| d.id == id && d.default_on))
    }

    /// `false` for ids that are not in the catalog.
    pub fn set(&mut self, id: &str, on: bool) -> bool {
        let known = CATALOG.iter().any(|d| d.id == id);
        if known {
            self.0.insert(id.to_string(), on);
        }
        known
    }

    pub fn all_on() -> Self {
        Self(CATALOG.iter().map(|d| (d.id.to_string(), true)).collect())
    }

    pub fn any_fast(&self) -> bool {
        FAST_IDS.iter().any(|id| self.is_on(id))
    }
}

fn round1(v: f32) -> f64 {
    (f64::from(v) * 10.0).round() / 10.0
}

/// Remembers the last sent state per sensor so only changes go to HA.
#[derive(Default)]
pub struct ChangeTracker {
    last: HashMap<&'static str, (Value, Value)>,
}

impl ChangeTracker {
    pub fn changed(&mut self, sensors: Vec<Sensor>) -> Vec<Sensor> {
        sensors
            .into_iter()
            .filter(|s| {
                let now = (s.state.clone(), s.attributes.clone());
                self.last.insert(s.unique_id, now.clone()) != Some(now)
            })
            .collect()
    }

    /// Forget everything, e.g. after reconnecting, so the next round sends all values.
    pub fn reset(&mut self) {
        self.last.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn s(id: &'static str, state: Value) -> Sensor {
        Sensor::new(
            crate::ha::webhook::SensorType::Sensor,
            id,
            id,
            "mdi:x",
            state,
        )
    }

    #[test]
    fn tracker_sends_only_changed_sensors() {
        let mut t = ChangeTracker::default();
        assert_eq!(t.changed(vec![s("a", json!(1)), s("b", json!(1))]).len(), 2);
        let second = t.changed(vec![s("a", json!(2)), s("b", json!(1))]);
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].unique_id, "a");
        t.reset();
        assert_eq!(t.changed(vec![s("a", json!(2))]).len(), 1);
    }

    #[test]
    fn tracker_sends_when_only_attributes_change() {
        let mut t = ChangeTracker::default();
        let with = |a| s("a", json!("playing")).attributes(a);
        assert_eq!(t.changed(vec![with(json!({"t": 1}))]).len(), 1);
        assert_eq!(t.changed(vec![with(json!({"t": 1}))]).len(), 0);
        assert_eq!(t.changed(vec![with(json!({"t": 2}))]).len(), 1);
    }

    #[test]
    fn defaults_keep_old_three_on_and_new_ones_off() {
        let t = SensorToggles::default();
        for d in &CATALOG {
            assert_eq!(t.is_on(d.id), d.default_on, "{}", d.id);
        }
        assert!(t.is_on("cpu_usage") && !t.is_on("idle_time") && !t.is_on("unknown"));
    }

    #[test]
    fn partial_map_keeps_other_defaults() {
        let t: SensorToggles =
            serde_json::from_str(r#"{"idle_time":true,"cpu_usage":false}"#).unwrap();
        assert!(t.is_on("idle_time") && !t.is_on("cpu_usage") && t.is_on("memory_usage"));
    }

    #[test]
    fn set_rejects_unknown_ids() {
        let mut t = SensorToggles::default();
        assert!(t.set("camera_in_use", true) && t.is_on("camera_in_use") && t.any_fast());
        assert!(!t.set("rm -rf", true));
    }

    #[test]
    fn catalog_ids_are_unique() {
        let mut ids: Vec<_> = CATALOG.iter().map(|d| d.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), CATALOG.len());
    }
}
