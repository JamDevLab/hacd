//! Name and signal strength of the connected Wi-Fi network (`nmcli` on Linux, `netsh` on Windows).

use super::OsError;

#[derive(Debug, Clone, PartialEq)]
pub struct WifiReading {
    pub ssid: String,
    pub signal_percent: u8,
}

pub trait WifiInfo: Send {
    /// `None` when there is no Wi-Fi connection (or no adapter).
    fn read(&mut self) -> Result<Option<WifiReading>, OsError>;
}

pub struct SystemWifi;

/// `nmcli -t -f ACTIVE,SSID,SIGNAL dev wifi`: lines like `yes:My\:Net:78` (colons in the name are escaped).
#[cfg(any(target_os = "linux", test))]
fn parse_nmcli(output: &str) -> Option<WifiReading> {
    output.lines().find_map(|line| {
        let rest = line.strip_prefix("yes:")?;
        let (ssid, signal) = rest.rsplit_once(':')?;
        Some(WifiReading {
            ssid: ssid.replace("\\:", ":").replace("\\\\", "\\"),
            signal_percent: signal.trim().parse::<u8>().ok()?.min(100),
        })
    })
}

/// `netsh wlan show interfaces`: `    SSID   : name` and `    Signal : 85%` per interface; the `BSSID`
/// line is skipped by matching the key exactly. Only an interface whose state is "connected" counts.
#[cfg(any(windows, test))]
fn parse_netsh(output: &str) -> Option<WifiReading> {
    let mut best = None;
    let (mut ssid, mut signal, mut connected) = (None, None, false);
    for line in output.lines().chain(std::iter::once("")) {
        let Some((key, value)) = line.split_once(':') else {
            // A blank line ends one interface block.
            if line.trim().is_empty() {
                if connected && best.is_none() {
                    best = ssid.take().zip(signal.take());
                }
                (ssid, signal, connected) = (None, None, false);
            }
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "SSID" => ssid = Some(value.to_owned()),
            "Signal" => {
                signal = value
                    .trim_end_matches('%')
                    .parse::<u8>()
                    .ok()
                    .map(|s| s.min(100))
            }
            "State" | "Status" | "Zustand" => {
                connected = value.eq_ignore_ascii_case("connected")
                    || value.eq_ignore_ascii_case("verbunden")
            }
            _ => {}
        }
    }
    best.map(|(ssid, signal_percent)| WifiReading {
        ssid,
        signal_percent,
    })
}

#[cfg(target_os = "linux")]
impl WifiInfo for SystemWifi {
    fn read(&mut self) -> Result<Option<WifiReading>, OsError> {
        let mut cmd = std::process::Command::new("nmcli");
        cmd.args(["-t", "-f", "ACTIVE,SSID,SIGNAL", "dev", "wifi"]);
        cmd.env("LC_ALL", "C");
        let out = super::gpu::output_with_timeout(cmd, std::time::Duration::from_secs(5))
            .ok_or(OsError::Unsupported("nmcli not available"))?;
        Ok(parse_nmcli(&out))
    }
}

#[cfg(windows)]
impl WifiInfo for SystemWifi {
    fn read(&mut self) -> Result<Option<WifiReading>, OsError> {
        use std::os::windows::process::CommandExt;
        let mut cmd = std::process::Command::new("netsh");
        cmd.args(["wlan", "show", "interfaces"]);
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        let out = super::gpu::output_with_timeout(cmd, std::time::Duration::from_secs(5))
            .ok_or(OsError::Unsupported("netsh not available"))?;
        Ok(parse_netsh(&out))
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
impl WifiInfo for SystemWifi {
    fn read(&mut self) -> Result<Option<WifiReading>, OsError> {
        Err(OsError::Unsupported("Wi-Fi details"))
    }
}

pub struct MockWifi(pub Option<WifiReading>);

impl WifiInfo for MockWifi {
    fn read(&mut self) -> Result<Option<WifiReading>, OsError> {
        Ok(self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nmcli_picks_the_active_network_and_unescapes_colons() {
        let out = "no:Other:90\nyes:My\\:Net:78\nno:Third:10\n";
        assert_eq!(
            parse_nmcli(out),
            Some(WifiReading {
                ssid: "My:Net".into(),
                signal_percent: 78
            })
        );
        assert_eq!(parse_nmcli("no:Other:90\n"), None);
        assert_eq!(parse_nmcli(""), None);
    }

    #[test]
    fn netsh_reads_the_connected_interface() {
        let out = "\nThere is 1 interface on the system:\n\n    Name                   : Wi-Fi\n    State                  : connected\n    SSID                   : HomeNet\n    BSSID                  : aa:bb:cc:dd:ee:ff\n    Signal                 : 85%\n";
        assert_eq!(
            parse_netsh(out),
            Some(WifiReading {
                ssid: "HomeNet".into(),
                signal_percent: 85
            })
        );
        let off = "    Name : Wi-Fi\n    State : disconnected\n";
        assert_eq!(parse_netsh(off), None);
    }
}
