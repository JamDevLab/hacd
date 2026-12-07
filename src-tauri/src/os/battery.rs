//! Battery level and charging state of the machine.

use super::OsError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BatteryReading {
    pub percent: u8,
    pub charging: bool,
}

pub trait BatteryInfo: Send {
    /// `Ok(None)`: no battery found (desktop PC).
    fn read(&mut self) -> Result<Option<BatteryReading>, OsError>;
}

pub struct SystemBattery;

/// `GetSystemPowerStatus` flags: 8 = charging, 128 = no system battery, 255 = unknown.
#[cfg(any(windows, test))]
fn from_power_status(battery_flag: u8, life_percent: u8) -> Option<BatteryReading> {
    if battery_flag & 128 != 0 || battery_flag == 255 || life_percent > 100 {
        return None;
    }
    Some(BatteryReading {
        percent: life_percent,
        charging: battery_flag & 8 != 0,
    })
}

/// Windows: `GetSystemPowerStatus`.
#[cfg(windows)]
impl BatteryInfo for SystemBattery {
    fn read(&mut self) -> Result<Option<BatteryReading>, OsError> {
        use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        let mut status = SYSTEM_POWER_STATUS::default();
        unsafe { GetSystemPowerStatus(&mut status) }
            .map_err(|e| OsError::SystemInfo(e.to_string()))?;
        Ok(from_power_status(
            status.BatteryFlag,
            status.BatteryLifePercent,
        ))
    }
}

/// One `/sys/class/power_supply/<name>/` entry. `scope` is `Device` for peripherals such as a
/// wireless mouse, which must not count as the machine's battery.
#[cfg(any(target_os = "linux", test))]
fn parse_power_supply(
    kind: &str,
    scope: Option<&str>,
    capacity: &str,
    status: &str,
) -> Option<BatteryReading> {
    if kind.trim() != "Battery" || scope.is_some_and(|s| s.trim() == "Device") {
        return None;
    }
    let percent = capacity.trim().parse::<u8>().ok()?.min(100);
    Some(BatteryReading {
        percent,
        charging: status.trim() == "Charging",
    })
}

/// Linux: `/sys/class/power_supply/*` (kernel ABI, `type`, `scope`, `capacity`, `status`).
#[cfg(target_os = "linux")]
impl BatteryInfo for SystemBattery {
    fn read(&mut self) -> Result<Option<BatteryReading>, OsError> {
        let Ok(dir) = std::fs::read_dir("/sys/class/power_supply") else {
            return Ok(None);
        };
        let mut paths: Vec<_> = dir.flatten().map(|e| e.path()).collect();
        paths.sort();
        let read = |p: &std::path::Path, f: &str| std::fs::read_to_string(p.join(f)).ok();
        Ok(paths.iter().find_map(|p| {
            parse_power_supply(
                &read(p, "type")?,
                read(p, "scope").as_deref(),
                &read(p, "capacity")?,
                &read(p, "status").unwrap_or_default(),
            )
        }))
    }
}

// shortcut: macOS not implemented, upgrade when macOS CI exists.
#[cfg(not(any(windows, target_os = "linux")))]
impl BatteryInfo for SystemBattery {
    fn read(&mut self) -> Result<Option<BatteryReading>, OsError> {
        Err(OsError::Unsupported("battery"))
    }
}

#[cfg(test)]
pub struct MockBattery(pub Option<BatteryReading>);

#[cfg(test)]
impl BatteryInfo for MockBattery {
    fn read(&mut self) -> Result<Option<BatteryReading>, OsError> {
        Ok(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(percent: u8, charging: bool) -> Option<BatteryReading> {
        Some(BatteryReading { percent, charging })
    }

    #[test]
    fn sysfs_battery_charging_and_discharging() {
        assert_eq!(
            parse_power_supply("Battery\n", None, "87\n", "Charging\n"),
            r(87, true)
        );
        assert_eq!(
            parse_power_supply("Battery", Some("System"), "40", "Discharging"),
            r(40, false)
        );
        assert_eq!(
            parse_power_supply("Battery", None, "100", "Full"),
            r(100, false)
        );
    }

    #[test]
    fn sysfs_ignores_mains_peripherals_and_garbage() {
        assert_eq!(parse_power_supply("Mains", None, "1", "Charging"), None);
        assert_eq!(
            parse_power_supply("Battery", Some("Device\n"), "50", "Discharging"),
            None
        );
        assert_eq!(parse_power_supply("Battery", None, "n/a", "Unknown"), None);
    }

    #[test]
    fn windows_power_status() {
        assert_eq!(from_power_status(1, 80), r(80, false));
        assert_eq!(from_power_status(9, 55), r(55, true));
        assert_eq!(from_power_status(128, 255), None);
        assert_eq!(from_power_status(255, 255), None);
        assert_eq!(from_power_status(1, 255), None);
    }
}
