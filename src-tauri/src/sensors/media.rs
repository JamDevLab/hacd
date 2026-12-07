//! The now playing sensor: state is playing, paused or idle, details are attributes.

use crate::ha::webhook::{Sensor, SensorType};
use crate::os::media::{MediaSession, MediaStatus};
use serde_json::{Map, Value, json};

/// HA limits a sensor state to 255 characters; attribute values get the same cap.
const MAX_CHARS: usize = 255;

fn state(status: MediaStatus) -> &'static str {
    match status {
        MediaStatus::Playing => "playing",
        MediaStatus::Paused => "paused",
        MediaStatus::Stopped => "idle",
    }
}

pub fn now_playing_sensor(session: Option<&MediaSession>) -> Sensor {
    let mut attrs = Map::new();
    if let Some(m) = session.filter(|m| m.status != MediaStatus::Stopped) {
        for (key, val) in [
            ("media_title", &m.title),
            ("media_artist", &m.artist),
            ("media_album", &m.album),
            ("app", &m.app),
        ] {
            if !val.is_empty() {
                attrs.insert(
                    key.into(),
                    json!(val.chars().take(MAX_CHARS).collect::<String>()),
                );
            }
        }
        if let Some(d) = m.duration_secs {
            attrs.insert("media_duration".into(), json!(d));
        }
    }
    let status = session.map_or(MediaStatus::Stopped, |m| m.status);
    Sensor::new(
        SensorType::Sensor,
        "now_playing",
        "Now playing",
        "mdi:music",
        json!(state(status)),
    )
    .attributes(Value::Object(attrs))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(status: MediaStatus) -> MediaSession {
        MediaSession {
            status,
            title: "Song".into(),
            artist: String::new(),
            album: "ä".repeat(300),
            app: "spotify".into(),
            duration_secs: Some(180),
        }
    }

    #[test]
    fn playing_carries_attributes_and_cuts_long_values() {
        let s = now_playing_sensor(Some(&session(MediaStatus::Playing)));
        assert_eq!(s.state, json!("playing"));
        assert_eq!(s.attributes["media_title"], json!("Song"));
        assert_eq!(
            s.attributes["media_album"]
                .as_str()
                .unwrap()
                .chars()
                .count(),
            255
        );
        assert!(s.attributes.get("media_artist").is_none());
        assert_eq!(s.attributes["media_duration"], json!(180));
    }

    #[test]
    fn paused_keeps_title_and_no_session_or_stopped_is_idle() {
        let p = now_playing_sensor(Some(&session(MediaStatus::Paused)));
        assert_eq!(p.state, json!("paused"));
        assert_eq!(p.attributes["app"], json!("spotify"));
        for s in [None, Some(session(MediaStatus::Stopped))] {
            let i = now_playing_sensor(s.as_ref());
            assert_eq!(i.state, json!("idle"));
            assert_eq!(i.attributes, json!({}));
        }
    }
}
