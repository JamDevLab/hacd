//! Desktop state sensors: screen lock, focused window, volume and mute.

use crate::ha::webhook::{Sensor, SensorType};
use crate::os::audio::VolumeReading;
use crate::os::window::WindowInfo;
use serde_json::json;

/// HA limits a sensor state to 255 characters.
const MAX_STATE_CHARS: usize = 255;

pub fn fullscreen_sensor(full: bool) -> Sensor {
    Sensor::new(
        SensorType::BinarySensor,
        "fullscreen_app",
        "Full-screen app",
        "mdi:fullscreen",
        json!(full),
    )
}

pub fn locked_sensor(locked: bool) -> Sensor {
    Sensor::new(
        SensorType::BinarySensor,
        "session_locked",
        "Session locked",
        "mdi:monitor-lock",
        json!(locked),
    )
}

pub fn monitor_sensor(on: bool) -> Sensor {
    Sensor::new(
        SensorType::BinarySensor,
        "monitor_on",
        "Monitor on",
        "mdi:monitor",
        json!(on),
    )
}

pub fn active_window_sensor(w: &WindowInfo) -> Sensor {
    let title: String = w.title.chars().take(MAX_STATE_CHARS).collect();
    Sensor::new(
        SensorType::Sensor,
        "active_window",
        "Active window",
        "mdi:application",
        json!(title),
    )
    .attributes(json!({ "process": w.process }))
}

pub fn audio_playing_sensor(playing: bool) -> Sensor {
    Sensor::new(
        SensorType::BinarySensor,
        "audio_playing",
        "Audio playing",
        "mdi:speaker-wireless",
        json!(playing),
    )
}

pub fn volume_sensors(v: &VolumeReading) -> Vec<Sensor> {
    vec![
        Sensor::new(
            SensorType::Sensor,
            "volume_level",
            "Volume level",
            "mdi:volume-high",
            json!(v.percent),
        )
        .measurement("%"),
        Sensor::new(
            SensorType::BinarySensor,
            "volume_muted",
            "Volume muted",
            "mdi:volume-off",
            json!(v.muted),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_titles_are_cut_at_255_chars() {
        let w = WindowInfo {
            title: "ä".repeat(300),
            process: "app.exe".into(),
        };
        let s = active_window_sensor(&w);
        assert_eq!(s.state.as_str().unwrap().chars().count(), 255);
        assert_eq!(s.attributes["process"], json!("app.exe"));
    }

    #[test]
    fn locked_and_volume_payloads() {
        assert_eq!(locked_sensor(true).state, json!(true));
        let v = volume_sensors(&VolumeReading {
            percent: 40,
            muted: true,
        });
        assert_eq!((&v[0].state, &v[1].state), (&json!(40), &json!(true)));
        assert_eq!(v[0].unit_of_measurement, Some("%"));
    }
}
