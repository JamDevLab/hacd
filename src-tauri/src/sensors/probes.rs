//! Sensors measured over the network: latency to Home Assistant and the public IP address.

use crate::ha::webhook::{Sensor, SensorType};
use serde_json::json;
use std::net::IpAddr;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::time::timeout;
use url::Url;

/// Plain-text "what is my IP" service; asked rarely and only when the sensor is on.
const IP_SERVICE: &str = "https://api.ipify.org";
/// The public IP changes rarely, so it is looked up at most this often.
pub const IP_REFRESH: Duration = Duration::from_secs(10 * 60);

pub fn latency_sensor(ms: u32) -> Sensor {
    Sensor::new(
        SensorType::Sensor,
        "connection_latency",
        "Connection latency",
        "mdi:timer-outline",
        json!(ms),
    )
    .device_class("duration")
    .measurement("ms")
}

pub fn external_ip_sensor(ip: IpAddr) -> Sensor {
    Sensor::new(
        SensorType::Sensor,
        "external_ip",
        "External IP",
        "mdi:ip",
        json!(ip.to_string()),
    )
}

/// Milliseconds a TCP connection to the Home Assistant host takes (name lookup included).
pub async fn connect_latency(base: &Url) -> Option<u32> {
    let host = base.host_str()?;
    let port = base.port_or_known_default()?;
    let start = Instant::now();
    let stream = timeout(Duration::from_secs(3), TcpStream::connect((host, port))).await;
    stream.ok()?.ok()?;
    Some(start.elapsed().as_millis().min(u128::from(u32::MAX)) as u32)
}

pub fn parse_ip(body: &str) -> Option<IpAddr> {
    body.trim().parse().ok()
}

pub async fn external_ip() -> Option<IpAddr> {
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .ok()?;
    let resp = http.get(IP_SERVICE).send().await.ok()?;
    if !resp.status().is_success() || resp.content_length().unwrap_or(0) > 100 {
        return None;
    }
    // Content-Length can be absent (chunked), so cap what is actually read.
    let mut resp = resp;
    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await.ok()? {
        body.extend_from_slice(&chunk);
        if body.len() > 100 {
            return None;
        }
    }
    parse_ip(&String::from_utf8_lossy(&body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bare_ip_is_accepted() {
        assert_eq!(
            parse_ip("203.0.113.7\n"),
            Some("203.0.113.7".parse().unwrap())
        );
        assert!(parse_ip("<html>blocked</html>").is_none());
        assert!(parse_ip("").is_none());
    }

    #[tokio::test]
    async fn latency_of_a_local_listener_is_measured() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = Url::parse(&format!(
            "http://127.0.0.1:{}/",
            listener.local_addr().unwrap().port()
        ))
        .unwrap();
        assert!(connect_latency(&base).await.is_some());
        drop(listener);
        assert!(connect_latency(&base).await.is_none());
    }
}
