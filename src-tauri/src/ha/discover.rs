//! Finding Home Assistant on the local network via mDNS (`_home-assistant._tcp`).

use mdns_sd::{ServiceDaemon, ServiceEvent};
use serde::Serialize;
use std::time::{Duration, Instant};
use url::Url;

const SERVICE: &str = "_home-assistant._tcp.local.";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Found {
    pub name: String,
    pub url: String,
}

/// The URL to offer: the advertised `base_url` if it is plain http(s), otherwise the first address and port.
fn pick_url(base_url: Option<&str>, address: Option<&str>, port: u16) -> Option<String> {
    let advertised = base_url
        .and_then(|u| Url::parse(u).ok())
        .filter(|u| matches!(u.scheme(), "http" | "https") && u.host_str().is_some());
    match (advertised, address) {
        (Some(u), _) => Some(u.as_str().trim_end_matches('/').to_owned()),
        (None, Some(a)) if port != 0 => Some(format!("http://{a}:{port}")),
        _ => None,
    }
}

/// Browses for `listen` and returns every Home Assistant that answered, de-duplicated by URL.
pub fn browse(listen: Duration) -> Result<Vec<Found>, String> {
    let daemon = ServiceDaemon::new().map_err(|e| e.to_string())?;
    let events = daemon.browse(SERVICE).map_err(|e| e.to_string())?;
    let deadline = Instant::now() + listen;
    let mut found: Vec<Found> = Vec::new();
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let Ok(ServiceEvent::ServiceResolved(info)) = events.recv_timeout(left) else {
            continue;
        };
        let address = info
            .get_addresses_v4()
            .into_iter()
            .next()
            .map(|a| a.to_string());
        let base = info.get_property_val_str("base_url");
        let Some(url) = pick_url(base, address.as_deref(), info.get_port()) else {
            continue;
        };
        let name = info
            .get_property_val_str("location_name")
            .unwrap_or("Home Assistant")
            .to_owned();
        if !found.iter().any(|f| f.url == url) {
            found.push(Found { name, url });
        }
    }
    let _ = daemon.shutdown();
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_the_advertised_url() {
        assert_eq!(
            pick_url(Some("http://ha.local:8123/"), Some("10.0.0.2"), 8123).as_deref(),
            Some("http://ha.local:8123")
        );
    }

    #[test]
    fn falls_back_to_address_and_port() {
        assert_eq!(
            pick_url(None, Some("10.0.0.2"), 8123).as_deref(),
            Some("http://10.0.0.2:8123")
        );
        assert_eq!(
            pick_url(Some("javascript:alert(1)"), Some("10.0.0.2"), 8123).as_deref(),
            Some("http://10.0.0.2:8123")
        );
        assert_eq!(pick_url(None, None, 8123), None);
        assert_eq!(pick_url(None, Some("10.0.0.2"), 0), None);
    }
}
