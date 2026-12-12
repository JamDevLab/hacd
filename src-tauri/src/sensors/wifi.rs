//! Wi-Fi name and signal strength.

use crate::ha::webhook::{Sensor, SensorType};
use crate::os::wifi::WifiReading;
use serde_json::json;

pub fn wifi_sensors(w: &WifiReading) -> Vec<Sensor> {
    vec![
        Sensor::new(
            SensorType::Sensor,
            "wifi_ssid",
            "Wi-Fi network",
            "mdi:wifi",
            json!(w.ssid),
        ),
        Sensor::new(
            SensorType::Sensor,
            "wifi_signal",
            "Wi-Fi signal",
            "mdi:wifi-strength-3",
            json!(w.signal_percent),
        )
        .measurement("%"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssid_is_text_and_signal_a_percentage() {
        let s = wifi_sensors(&WifiReading {
            ssid: "Home".into(),
            signal_percent: 70,
        });
        assert_eq!(
            (s[0].unique_id, s[0].state.clone()),
            ("wifi_ssid", json!("Home"))
        );
        assert_eq!(s[1].unit_of_measurement, Some("%"));
    }
}
