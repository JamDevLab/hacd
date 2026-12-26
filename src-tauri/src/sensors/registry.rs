//! Which sensors HA has been told about, so switching one off re-registers it as disabled
//! (`register_sensor` with `disabled: true`, docs/research/ha-protocol.md `register_sensor`).

use super::capabilities::CAPABILITIES_ID;
use super::extra::ExtraSensors;
use super::{CATALOG, SensorToggles};
use crate::ha::webhook::Sensor;
use serde_json::json;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Registrations {
    /// Newest reading per sensor; needed to re-register a sensor that was switched off.
    latest: HashMap<&'static str, Sensor>,
    /// Registered as enabled in this session.
    enabled: HashSet<&'static str>,
}

impl Registrations {
    /// Registrations to send before the next update: newly enabled sensors with `disabled: false`
    /// (lifts a disable by us, never a disable by the user) and, only for sensors HA already
    /// knows, switched-off ones with `disabled: true`.
    pub fn plan(
        &mut self,
        built: &[Sensor],
        toggles: &SensorToggles,
        extra: &ExtraSensors,
    ) -> Vec<Sensor> {
        for s in built {
            self.latest.insert(s.unique_id, s.clone());
        }
        let mut plan: Vec<Sensor> = built
            .iter()
            .filter(|s| !self.enabled.contains(s.unique_id))
            .map(|s| s.clone().disabled(false))
            .collect();
        plan.extend(
            self.enabled
                .iter()
                .filter(|id| {
                    let switched_off = CATALOG.iter().any(|d| d.id == **id) && !toggles.is_on(id);
                    switched_off || extra.is_removed(id)
                })
                .filter_map(|id| self.latest.get(id))
                .map(|s| s.clone().disabled(true)),
        );
        plan
    }

    /// Call after HA accepted the registration.
    pub fn confirm(&mut self, sensor: &Sensor) {
        if sensor.disabled == Some(true) {
            self.enabled.remove(sensor.unique_id);
        } else {
            self.enabled.insert(sensor.unique_id);
        }
    }

    /// HA lost the sensors (or we reconnected): register everything again.
    pub fn forget_registered(&mut self) {
        self.enabled.clear();
    }

    /// Latest values of the switched-on sensors for the UI: catalog order, then the ones the user added.
    pub fn current(&self, toggles: &SensorToggles) -> Vec<Sensor> {
        let added = self
            .enabled
            .iter()
            .filter(|id| **id != CAPABILITIES_ID && !CATALOG.iter().any(|d| d.id == **id))
            .filter_map(|id| self.latest.get(id).cloned());
        CATALOG
            .iter()
            .filter(|d| toggles.is_on(d.id))
            .filter_map(|d| self.latest.get(d.id).cloned())
            .chain(added)
            .collect()
    }

    /// Every registered sensor as `unavailable`, script sensors included. Not the capabilities:
    /// the integration needs their attributes to build its entities while the PC is off.
    pub fn unavailable(&self) -> Vec<Sensor> {
        self.enabled
            .iter()
            .filter(|id| **id != CAPABILITIES_ID)
            .filter_map(|id| self.latest.get(id).cloned())
            .map(|s| Sensor {
                state: json!("unavailable"),
                ..s
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ha::webhook::SensorType;

    const NONE: ExtraSensors = ExtraSensors {
        windows: Vec::new(),
        titles: Vec::new(),
        bluetooth: Vec::new(),
        disks: vec![],
        interfaces: vec![],
        processes: vec![],
        services: vec![],
    };

    fn s(id: &'static str) -> Sensor {
        Sensor::new(SensorType::Sensor, id, id, "mdi:x", json!(1))
    }

    #[test]
    fn first_round_registers_enabled_sensors_once() {
        let mut r = Registrations::default();
        let t = SensorToggles::default();
        let plan = r.plan(&[s("cpu_usage")], &t, &NONE);
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].disabled, Some(false));
        r.confirm(&plan[0]);
        assert!(r.plan(&[s("cpu_usage")], &t, &NONE).is_empty());
    }

    #[test]
    fn removed_target_registers_as_disabled_and_scripts_stay() {
        let mut r = Registrations::default();
        let t = SensorToggles::default();
        for p in r.plan(&[s("process_steam"), s("script_x")], &t, &NONE) {
            r.confirm(&p);
        }
        let plan = r.plan(&[], &t, &NONE);
        assert_eq!(plan.len(), 1);
        assert_eq!(
            (plan[0].unique_id, plan[0].disabled),
            ("process_steam", Some(true))
        );
    }

    #[test]
    fn switching_off_registers_as_disabled_once() {
        let mut r = Registrations::default();
        let mut t = SensorToggles::default();
        for p in r.plan(&[s("cpu_usage"), s("memory_usage")], &t, &NONE) {
            r.confirm(&p);
        }
        t.set("memory_usage", false);
        let plan = r.plan(&[s("cpu_usage")], &t, &NONE);
        assert_eq!(
            (plan[0].unique_id, plan[0].disabled),
            ("memory_usage", Some(true))
        );
        r.confirm(&plan[0]);
        assert!(r.plan(&[s("cpu_usage")], &t, &NONE).is_empty());
        assert_eq!(r.current(&t).len(), 1);
    }

    #[test]
    fn never_registered_sensor_is_not_registered_as_disabled() {
        let mut r = Registrations::default();
        assert!(
            r.plan(&[s("cpu_usage")], &SensorToggles::default(), &NONE)
                .iter()
                .all(|p| p.disabled == Some(false))
        );
    }

    #[test]
    fn forgetting_registers_again() {
        let mut r = Registrations::default();
        let t = SensorToggles::default();
        for p in r.plan(&[s("cpu_usage")], &t, &NONE) {
            r.confirm(&p);
        }
        r.forget_registered();
        assert_eq!(r.plan(&[s("cpu_usage")], &t, &NONE).len(), 1);
    }

    #[test]
    fn unavailable_covers_scripts_but_not_the_capabilities() {
        let mut r = Registrations::default();
        let built = [s("cpu_usage"), s("script_abc"), s(CAPABILITIES_ID)];
        for p in r.plan(&built, &SensorToggles::default(), &NONE) {
            r.confirm(&p);
        }
        let shown = r.current(&SensorToggles::default());
        let shown: Vec<_> = shown.iter().map(|s| s.unique_id).collect();
        assert_eq!(shown, ["cpu_usage", "script_abc"], "same choice for the UI");
        let mut off = r.unavailable();
        off.sort_by_key(|s| s.unique_id);
        let ids: Vec<_> = off.iter().map(|s| s.unique_id).collect();
        assert_eq!(ids, ["cpu_usage", "script_abc"]);
        assert!(off.iter().all(|s| s.state == json!("unavailable")));
    }
}
