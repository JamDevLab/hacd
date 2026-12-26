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
/// line is skipped by matching the key exactly. Windows translates every other label and the state, so
/// the signal is the only value in percent, and connected is what has both.
#[cfg(any(windows, test))]
fn parse_netsh(output: &str) -> Option<WifiReading> {
    let mut best = None;
    let (mut ssid, mut signal) = (None, None);
    for line in output.lines().chain(std::iter::once("")) {
        let Some((key, value)) = line.split_once(':') else {
            // A blank line ends one interface block.
            if line.trim().is_empty() {
                best = best.or(ssid.take().zip(signal.take()));
                (ssid, signal) = (None, None);
            }
            continue;
        };
        let value = value.trim();
        if key.trim() == "SSID" {
            ssid = Some(value.to_owned());
        } else if let Some(percent) = value.strip_suffix('%') {
            // A profile named "Cafe 100%" follows the signal.
            signal = signal.or(percent.trim().parse::<u8>().ok().map(|s| s.min(100)));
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
        let spanish = "    Nombre : Wi-Fi\n    Estado : conectado\n    SSID : Cafe 100%\n    BSSID : aa:bb:cc:dd:ee:ff\n    Señal : 85 %\n    Perfil : Cafe 100%\n";
        assert_eq!(
            parse_netsh(spanish),
            Some(WifiReading {
                ssid: "Cafe 100%".into(),
                signal_percent: 85
            })
        );
        let off = "    Name : Wi-Fi\n    State : disconnected\n";
        assert_eq!(parse_netsh(off), None);
    }
}
