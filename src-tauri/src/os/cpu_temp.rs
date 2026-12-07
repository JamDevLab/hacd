//! CPU package temperature from the sensors `sysinfo` exposes (hwmon on Linux, WMI thermal
//! zones on Windows, which often needs admin and may list nothing).

use sysinfo::Components;

pub trait CpuTemperature: Send {
    /// `None` if no CPU sensor is found.
    fn celsius(&mut self) -> Option<f32>;
}

/// Label fragments in order of preference (lowercase).
const PREFERRED: [&str; 4] = [
    "k10temp tctl",
    "coretemp package id 0",
    "cpu_thermal",
    "acpitz",
];

/// Picks the best CPU reading from `(label, celsius)` pairs; implausible values are ignored.
pub fn pick_cpu(readings: &[(String, f32)]) -> Option<f32> {
    PREFERRED.iter().find_map(|want| {
        readings
            .iter()
            .find(|(label, t)| label.to_lowercase().contains(want) && *t > 0.0 && *t < 150.0)
            .map(|(_, t)| *t)
    })
}

pub struct SysinfoCpuTemp {
    /// `None` if the OS refused (e.g. WMI without admin); that must not stop other sensors.
    components: Option<Components>,
    logged_missing: bool,
}

impl Default for SysinfoCpuTemp {
    fn default() -> Self {
        Self {
            components: Components::new().ok(),
            logged_missing: false,
        }
    }
}

impl CpuTemperature for SysinfoCpuTemp {
    fn celsius(&mut self) -> Option<f32> {
        if let Some(c) = self.components.as_mut() {
            c.refresh(true);
        }
        let readings: Vec<_> = self
            .components
            .iter()
            .flat_map(|c| c.iter())
            .filter_map(|c| Some((c.label().to_string(), c.temperature()?)))
            .collect();
        let found = pick_cpu(&readings);
        if found.is_none() && !self.logged_missing {
            self.logged_missing = true;
            let labels: Vec<_> = readings.iter().map(|(l, _)| l.as_str()).collect();
            log::info!("no CPU temperature sensor found (components: {labels:?})");
        }
        found
    }
}

#[cfg(test)]
pub struct MockCpuTemp(pub Option<f32>);

#[cfg(test)]
impl CpuTemperature for MockCpuTemp {
    fn celsius(&mut self) -> Option<f32> {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(label: &str, t: f32) -> (String, f32) {
        (label.into(), t)
    }

    #[test]
    fn prefers_amd_over_acpi() {
        let v = [r("acpitz temp1", 40.0), r("k10temp Tctl", 55.5)];
        assert_eq!(pick_cpu(&v), Some(55.5));
    }

    #[test]
    fn intel_package_not_core() {
        let v = [r("coretemp Core 0", 50.0), r("coretemp Package id 0", 61.0)];
        assert_eq!(pick_cpu(&v), Some(61.0));
    }

    #[test]
    fn nothing_or_garbage_gives_none() {
        assert_eq!(pick_cpu(&[]), None);
        assert_eq!(pick_cpu(&[r("nvme Composite", 40.0)]), None);
        assert_eq!(pick_cpu(&[r("k10temp Tctl", 0.0)]), None);
    }
}
