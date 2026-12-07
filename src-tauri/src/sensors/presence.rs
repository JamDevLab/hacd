//! Home-office sensors: idle time and whether the user is active, camera and microphone in use.

use crate::ha::webhook::{Sensor, SensorType};
use serde_json::json;

/// Idle for less than this counts as active.
const ACTIVE_BELOW_SECS: u64 = 300;

pub fn idle_sensors(idle_secs: u64) -> Vec<Sensor> {
    vec![
        Sensor::new(
            SensorType::Sensor,
            "idle_time",
            "Idle time",
            "mdi:timer-sand",
            json!(idle_secs),
        )
        .device_class("duration")
        .measurement("s"),
        Sensor::new(
            SensorType::BinarySensor,
            "user_active",
            "User active",
            "mdi:account-check",
            json!(idle_secs < ACTIVE_BELOW_SECS),
        ),
    ]
}

pub fn camera_sensor(in_use: bool) -> Sensor {
    Sensor::new(
        SensorType::BinarySensor,
        "camera_in_use",
        "Camera in use",
        "mdi:webcam",
        json!(in_use),
    )
}

pub fn microphone_sensor(in_use: bool) -> Sensor {
    Sensor::new(
        SensorType::BinarySensor,
        "microphone_in_use",
        "Microphone in use",
        "mdi:microphone",
        json!(in_use),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_is_active_below_five_minutes() {
        assert_eq!(idle_sensors(299)[1].state, json!(true));
        assert_eq!(idle_sensors(300)[1].state, json!(false));
        assert_eq!(idle_sensors(299)[0].state, json!(299));
    }

    #[test]
    fn camera_and_mic_states_are_json_bools() {
        assert_eq!(camera_sensor(true).state, json!(true));
        assert_eq!(microphone_sensor(false).state, json!(false));
        assert_eq!(camera_sensor(true).state_class, None);
    }
}
