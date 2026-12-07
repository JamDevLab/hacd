//! Battery sensors.

use crate::ha::webhook::{Sensor, SensorType};
use crate::os::battery::BatteryReading;
use serde_json::json;

pub fn battery_sensors(b: &BatteryReading) -> Vec<Sensor> {
    vec![
        Sensor::new(
            SensorType::Sensor,
            "battery_level",
            "Battery level",
            "mdi:battery",
            json!(b.percent),
        )
        .device_class("battery")
        .measurement("%"),
        Sensor::new(
            SensorType::BinarySensor,
            "battery_charging",
            "Battery charging",
            "mdi:battery-charging",
            json!(b.charging),
        )
        .device_class("battery_charging"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_and_charging() {
        let s = battery_sensors(&BatteryReading {
            percent: 64,
            charging: true,
        });
        assert_eq!((s[0].unique_id, &s[0].state), ("battery_level", &json!(64)));
        assert_eq!(
            (s[1].unique_id, &s[1].state),
            ("battery_charging", &json!(true))
        );
        assert_eq!(s[1].state_class, None);
    }
}
