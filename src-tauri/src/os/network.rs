//! Primary local IPv4 address and traffic rates.

use super::OsError;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::time::Instant;
use sysinfo::{MacAddr, Networks};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NetRates {
    pub received_kbps: f64,
    pub sent_kbps: f64,
}

pub trait NetworkInfo: Send {
    fn local_ipv4(&mut self) -> Option<Ipv4Addr>;
    /// Averages since the previous call: the selection, then each of `extra` (`None` = not there).
    /// One call per round, because the counters restart with it.
    fn rates(&mut self, extra: &[String]) -> (NetRates, Vec<Option<NetRates>>);
    /// Counts only this interface from now on; empty = all non-loopback interfaces.
    fn select(&mut self, interface: &str);
    /// A VPN-looking interface exists.
    fn vpn_active(&mut self) -> bool;
}

/// shortcut: judged by interface name only and sysinfo reports no link state, so a leftover
/// adapter (Windows keeps TAP/WireGuard adapters) counts as active; upgrade to the OS adapter status if that bites.
fn is_vpn_name(name: &str, windows: bool) -> bool {
    let lower = name.to_ascii_lowercase();
    if lower.contains("vpn") {
        return true;
    }
    if windows {
        // TAP and TUN stay case-sensitive so "Teredo Tunneling" does not match.
        name.contains("TAP")
            || name.contains("TUN")
            || lower.contains("wireguard")
            || lower.contains("wintun")
    } else {
        ["tun", "tap", "wg", "ppp", "ipsec"]
            .iter()
            .any(|p| lower.starts_with(p))
    }
}

/// Interface names `select` accepts (no loopback).
pub fn list_interfaces() -> Vec<String> {
    let mut names: Vec<String> = Networks::new_with_refreshed_list()
        .map(|n| {
            n.keys()
                .map(|k| k.to_string_lossy().into_owned())
                .filter(|k| !is_loopback(k))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

fn counts(selected: &str, name: &str) -> bool {
    if selected.is_empty() {
        !is_loopback(name)
    } else {
        name == selected
    }
}

/// kB/s (1 kB = 1000 B, the unit HA uses for `data_rate`). Needs at least 1 s of data.
fn rate_kbps(bytes: u64, elapsed_secs: f64) -> f64 {
    if elapsed_secs < 1.0 {
        return 0.0;
    }
    bytes as f64 / 1000.0 / elapsed_secs
}

fn is_loopback(name: &str) -> bool {
    name == "lo" || name.starts_with("Loopback")
}

/// Which local address the OS would use to reach the outside: `connect` on a UDP socket only picks a
/// route, no packet is sent. 192.0.2.1 is TEST-NET-1 (RFC 5737), never routed on a LAN.
fn route_source_ip() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_unspecified() && !ip.is_loopback() => Some(ip),
        _ => None,
    }
}

/// Hardware address of the interface the OS uses to reach the outside, for Wake-on-LAN.
/// `None` without one, e.g. while a VPN tunnel carries the traffic.
pub fn local_mac() -> Option<String> {
    let ip = IpAddr::V4(route_source_ip()?);
    let networks = Networks::new_with_refreshed_list().ok()?;
    mac_of(
        ip,
        networks.values().map(|n| {
            let ips = n.ip_networks().iter().map(|i| i.addr).collect();
            (ips, n.mac_address())
        }),
    )
}

fn mac_of(ip: IpAddr, interfaces: impl Iterator<Item = (Vec<IpAddr>, MacAddr)>) -> Option<String> {
    interfaces
        .filter(|(ips, mac)| ips.contains(&ip) && !mac.is_unspecified())
        .map(|(_, mac)| mac.to_string())
        .next()
}

/// `sysinfo` counters, summed over all non-loopback interfaces.
pub struct SysinfoNetwork {
    networks: Networks,
    last: Instant,
    interface: String,
}

impl SysinfoNetwork {
    pub fn new() -> Result<Self, OsError> {
        Ok(Self {
            networks: Networks::new_with_refreshed_list()
                .map_err(|e| OsError::SystemInfo(e.to_string()))?,
            last: Instant::now(),
            interface: String::new(),
        })
    }
}

impl NetworkInfo for SysinfoNetwork {
    fn vpn_active(&mut self) -> bool {
        self.networks.refresh(true);
        self.networks
            .keys()
            .any(|n| is_vpn_name(&n.to_string_lossy(), cfg!(windows)))
    }

    fn select(&mut self, interface: &str) {
        self.interface = interface.into();
    }

    fn local_ipv4(&mut self) -> Option<Ipv4Addr> {
        route_source_ip()
    }

    fn rates(&mut self, extra: &[String]) -> (NetRates, Vec<Option<NetRates>>) {
        self.networks.refresh(true);
        let elapsed = self.last.elapsed().as_secs_f64();
        self.last = Instant::now();
        let (rx, tx) = self
            .networks
            .iter()
            .filter(|(name, _)| counts(&self.interface, &name.to_string_lossy()))
            .fold((0, 0), |(rx, tx), (_, d)| {
                (rx + d.received(), tx + d.transmitted())
            });
        let rates = |rx, tx| NetRates {
            received_kbps: rate_kbps(rx, elapsed),
            sent_kbps: rate_kbps(tx, elapsed),
        };
        let extra = extra
            .iter()
            .map(|wanted| {
                self.networks
                    .iter()
                    .find(|(name, _)| name.to_string_lossy() == wanted.as_str())
                    .map(|(_, d)| rates(d.received(), d.transmitted()))
            })
            .collect();
        (rates(rx, tx), extra)
    }
}

#[cfg(test)]
pub struct MockNetwork {
    pub ip: Option<Ipv4Addr>,
    pub rates: NetRates,
    pub vpn: bool,
}

#[cfg(test)]
impl NetworkInfo for MockNetwork {
    fn local_ipv4(&mut self) -> Option<Ipv4Addr> {
        self.ip
    }

    fn rates(&mut self, extra: &[String]) -> (NetRates, Vec<Option<NetRates>>) {
        (self.rates, vec![Some(self.rates); extra.len()])
    }

    fn select(&mut self, _interface: &str) {}

    fn vpn_active(&mut self) -> bool {
        self.vpn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_uses_measured_time() {
        assert_eq!(rate_kbps(50_000, 10.0), 5.0);
        assert_eq!(rate_kbps(50_000, 0.2), 0.0);
    }

    #[test]
    fn mac_belongs_to_the_interface_with_the_address() {
        let ip = |n| IpAddr::V4(Ipv4Addr::new(10, 0, 0, n));
        let list = || {
            [
                (vec![ip(1)], MacAddr([1; 6])),
                (vec![ip(2)], MacAddr([0xab; 6])),
                (vec![ip(3)], MacAddr::UNSPECIFIED),
            ]
            .into_iter()
        };
        assert_eq!(mac_of(ip(2), list()).as_deref(), Some("ab:ab:ab:ab:ab:ab"));
        assert_eq!(mac_of(ip(3), list()), None);
        assert_eq!(mac_of(ip(4), list()), None);
    }

    #[test]
    fn loopback_names() {
        assert!(is_loopback("lo"));
        assert!(is_loopback("Loopback Pseudo-Interface 1"));
        assert!(!is_loopback("eth0"));
        assert!(!is_loopback("Ethernet"));
    }

    #[test]
    fn vpn_names() {
        for n in ["tun0", "tap1", "wg0", "ppp0", "ipsec0", "NordVPN-lan"] {
            assert!(is_vpn_name(n, false), "{n}");
        }
        for n in ["eth0", "wlan0", "docker0", "br-tunnel", "lo"] {
            assert!(!is_vpn_name(n, false), "{n}");
        }
        for n in [
            "TAP-Windows Adapter V9",
            "Wintun Userspace Tunnel",
            "WireGuard Tunnel",
            "OpenVPN Data Channel Offload",
            "TUN Adapter",
        ] {
            assert!(is_vpn_name(n, true), "{n}");
        }
        for n in ["Ethernet", "Wi-Fi", "Teredo Tunneling Pseudo-Interface"] {
            assert!(!is_vpn_name(n, true), "{n}");
        }
    }

    #[test]
    fn selection_filters_interfaces() {
        assert!(counts("", "eth0") && !counts("", "lo"));
        assert!(counts("eth0", "eth0") && !counts("eth0", "wlan0"));
        assert!(!list_interfaces().iter().any(|n| is_loopback(n)));
    }

    #[test]
    fn route_lookup_never_returns_loopback() {
        // No route (CI sandbox) is fine; a result must be a usable address.
        if let Some(ip) = route_source_ip() {
            assert!(!ip.is_loopback() && !ip.is_unspecified());
        }
    }
}
