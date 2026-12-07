//! Primary local IPv4 address and traffic rates.

use super::OsError;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::time::Instant;
use sysinfo::Networks;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NetRates {
    pub received_kbps: f64,
    pub sent_kbps: f64,
}

pub trait NetworkInfo: Send {
    fn local_ipv4(&mut self) -> Option<Ipv4Addr>;
    /// Average since the previous call.
    fn rates(&mut self) -> Option<NetRates>;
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

/// `sysinfo` counters, summed over all non-loopback interfaces.
pub struct SysinfoNetwork {
    networks: Networks,
    last: Instant,
}

impl SysinfoNetwork {
    pub fn new() -> Result<Self, OsError> {
        Ok(Self {
            networks: Networks::new_with_refreshed_list()
                .map_err(|e| OsError::SystemInfo(e.to_string()))?,
            last: Instant::now(),
        })
    }
}

impl NetworkInfo for SysinfoNetwork {
    fn local_ipv4(&mut self) -> Option<Ipv4Addr> {
        route_source_ip()
    }

    fn rates(&mut self) -> Option<NetRates> {
        self.networks.refresh(true);
        let elapsed = self.last.elapsed().as_secs_f64();
        self.last = Instant::now();
        let (rx, tx) = self
            .networks
            .iter()
            .filter(|(name, _)| !is_loopback(&name.to_string_lossy()))
            .fold((0, 0), |(rx, tx), (_, d)| {
                (rx + d.received(), tx + d.transmitted())
            });
        Some(NetRates {
            received_kbps: rate_kbps(rx, elapsed),
            sent_kbps: rate_kbps(tx, elapsed),
        })
    }
}

#[cfg(test)]
pub struct MockNetwork {
    pub ip: Option<Ipv4Addr>,
    pub rates: Option<NetRates>,
}

#[cfg(test)]
impl NetworkInfo for MockNetwork {
    fn local_ipv4(&mut self) -> Option<Ipv4Addr> {
        self.ip
    }

    fn rates(&mut self) -> Option<NetRates> {
        self.rates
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
    fn loopback_names() {
        assert!(is_loopback("lo"));
        assert!(is_loopback("Loopback Pseudo-Interface 1"));
        assert!(!is_loopback("eth0"));
        assert!(!is_loopback("Ethernet"));
    }

    #[test]
    fn route_lookup_never_returns_loopback() {
        // No route (CI sandbox) is fine; a result must be a usable address.
        if let Some(ip) = route_source_ip() {
            assert!(!ip.is_loopback() && !ip.is_unspecified());
        }
    }
}
