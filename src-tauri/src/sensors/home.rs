//! Decides whether the PC is at home, for the device_tracker that HA creates per device.

use std::net::IpAddr;
use std::time::Duration;
use url::Url;

/// A chosen Wi-Fi name wins while the PC is on Wi-Fi. Otherwise the PC is at home when the
/// address of Home Assistant leads into a private network. `None` = cannot tell.
pub fn is_home(wifi: Option<&str>, home_wifi: &[String], ha: &[IpAddr]) -> Option<bool> {
    if let Some(ssid) = wifi
        && !home_wifi.is_empty()
    {
        return Some(home_wifi.iter().any(|w| w == ssid));
    }
    if ha.is_empty() {
        return None;
    }
    Some(ha.iter().any(|ip| crate::ha::client::is_local_ip(*ip)))
}

/// Addresses the Home Assistant host name has right now; empty if the lookup fails.
pub async fn ha_addresses(base: &Url) -> Vec<IpAddr> {
    match base.host() {
        Some(url::Host::Ipv4(ip)) => vec![ip.into()],
        Some(url::Host::Ipv6(ip)) => vec![ip.into()],
        Some(url::Host::Domain(name)) => {
            let lookup = tokio::net::lookup_host((name, 0));
            match tokio::time::timeout(Duration::from_secs(3), lookup).await {
                Ok(Ok(found)) => found.map(|a| a.ip()).collect(),
                _ => Vec::new(),
            }
        }
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAN: &str = "192.168.1.10";
    const PUBLIC: &str = "203.0.113.7";

    fn ips(ip: &str) -> Vec<IpAddr> {
        vec![ip.parse().unwrap()]
    }

    #[test]
    fn a_chosen_wifi_name_wins_over_the_address() {
        let home = ["Home".to_string()];
        assert_eq!(is_home(Some("Home"), &home, &ips(PUBLIC)), Some(true));
        // On a VPN the address is private although the laptop is in a cafe.
        assert_eq!(is_home(Some("Cafe"), &home, &ips(LAN)), Some(false));
    }

    #[test]
    fn without_a_known_wifi_the_address_decides() {
        let home = ["Home".to_string()];
        assert_eq!(is_home(None, &home, &ips(LAN)), Some(true));
        assert_eq!(is_home(Some("Any"), &[], &ips(PUBLIC)), Some(false));
        assert_eq!(is_home(None, &[], &[]), None);
    }

    #[tokio::test]
    async fn an_ip_address_needs_no_lookup() {
        let base = Url::parse("http://192.168.1.10:8123/").unwrap();
        assert_eq!(ha_addresses(&base).await, ips(LAN));
    }
}
