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

/// Program and title are separate sensors: a title can hold private text and needs its own switch.
pub fn active_window_sensors(w: &WindowInfo) -> Vec<Sensor> {
    let title: String = w.title.chars().take(MAX_STATE_CHARS).collect();
    vec![
        Sensor::new(
            SensorType::Sensor,
            "active_window",
            "Active window",
            "mdi:application",
            json!(w.process),
        )
        .attributes(json!({ "process": w.process })),
        Sensor::new(
            SensorType::Sensor,
            "active_window_title",
            "Active window title",
            "mdi:format-title",
            json!(title),
        ),
    ]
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
        let v = active_window_sensors(&w);
        assert_eq!(v[1].state.as_str().unwrap().chars().count(), 255);
    }

    #[test]
    fn the_program_sensor_never_holds_the_title() {
        let v = active_window_sensors(&WindowInfo {
            title: "Secret".into(),
            process: "app.exe".into(),
        });
        assert_eq!(
            (v[0].unique_id, &v[0].state),
            ("active_window", &json!("app.exe"))
        );
        assert!(!serde_json::to_string(&v[0]).unwrap().contains("Secret"));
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
