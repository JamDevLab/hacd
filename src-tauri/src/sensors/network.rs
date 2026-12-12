//! Local IP and traffic rate sensors.

use super::round1;
use crate::ha::webhook::{Sensor, SensorType};
use crate::os::network::NetRates;
use serde_json::json;
use std::net::Ipv4Addr;

pub fn local_ip_sensor(ip: Ipv4Addr) -> Sensor {
    Sensor::new(
        SensorType::Sensor,
        "local_ip",
        "Local IP",
        "mdi:ip-network",
        json!(ip.to_string()),
    )
}

pub fn vpn_sensor(active: bool) -> Sensor {
    Sensor::new(
        SensorType::BinarySensor,
        "vpn_active",
        "VPN active",
        "mdi:vpn",
        json!(active),
    )
}

pub fn rate_sensors(r: &NetRates) -> Vec<Sensor> {
    let rate = |id, name, icon, kbps: f64| {
        Sensor::new(
            SensorType::Sensor,
            id,
            name,
            icon,
            json!(round1(kbps as f32)),
        )
        .device_class("data_rate")
        .measurement("kB/s")
    };
    vec![
        rate(
            "network_received",
            "Network received",
            "mdi:download-network",
            r.received_kbps,
        ),
        rate(
            "network_sent",
            "Network sent",
            "mdi:upload-network",
            r.sent_kbps,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ip_is_a_plain_string_without_state_class() {
        let s = local_ip_sensor(Ipv4Addr::new(192, 168, 1, 20));
        assert_eq!(s.state, json!("192.168.1.20"));
        assert_eq!(s.state_class, None);
    }

    #[test]
    fn vpn_is_a_binary_sensor() {
        let s = vpn_sensor(true);
        assert_eq!(s.unique_id, "vpn_active");
        assert_eq!(s.state, json!(true));
    }

    #[test]
    fn rates_in_kilobytes_per_second() {
        let s = rate_sensors(&NetRates {
            received_kbps: 12.34,
            sent_kbps: 0.0,
        });
        assert_eq!(s[0].state, json!(12.3));
        assert_eq!(s[0].unit_of_measurement, Some("kB/s"));
        assert_eq!(s[1].unique_id, "network_sent");
    }
}
