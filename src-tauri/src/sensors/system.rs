//! CPU, memory, boot time and system drive sensors.

use super::round1;
use crate::ha::webhook::{Sensor, SensorType};
use crate::os::SystemReading;
use crate::os::disk::DiskReading;
use serde_json::json;

/// Unique ids are part of the public contract with HA, never change them.
pub fn system_sensors(r: &SystemReading) -> Vec<Sensor> {
    vec![
        Sensor::new(
            SensorType::Sensor,
            "cpu_usage",
            "CPU usage",
            "mdi:cpu-64-bit",
            json!(round1(r.cpu_percent)),
        )
        .measurement("%"),
        Sensor::new(
            SensorType::Sensor,
            "memory_usage",
            "Memory usage",
            "mdi:memory",
            json!(round1(r.memory_used_percent)),
        )
        .measurement("%"),
        Sensor::new(
            SensorType::Sensor,
            "last_boot",
            "Last boot",
            "mdi:restart",
            json!(r.boot_time.map(iso8601_utc)),
        )
        .device_class("timestamp")
        .category("diagnostic"),
    ]
}

const GB: f64 = 1_000_000_000.0;

/// Percent used of the system drive; total and free space as attributes.
pub fn disk_sensor(d: &DiskReading) -> Sensor {
    let used = d.total_bytes.saturating_sub(d.free_bytes) as f64;
    let percent = used / d.total_bytes.max(1) as f64 * 100.0;
    Sensor::new(
        SensorType::Sensor,
        "disk_usage",
        "Disk usage",
        "mdi:harddisk",
        json!(round1(percent as f32)),
    )
    .measurement("%")
    .attributes(json!({
        "total_gb": round1((d.total_bytes as f64 / GB) as f32),
        "free_gb": round1((d.free_bytes as f64 / GB) as f32),
    }))
}

/// Unix seconds to `YYYY-MM-DDTHH:MM:SS+00:00` without a date crate (civil-from-days, H. Hinnant).
fn iso8601_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}+00:00",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(cpu: f32) -> SystemReading {
        SystemReading {
            cpu_percent: cpu,
            memory_used_percent: 41.26,
            boot_time: Some(1_764_979_200),
        }
    }

    #[test]
    fn builds_three_sensors_with_stable_ids() {
        let ids: Vec<_> = system_sensors(&reading(5.0))
            .iter()
            .map(|s| s.unique_id)
            .collect();
        assert_eq!(ids, ["cpu_usage", "memory_usage", "last_boot"]);
    }

    #[test]
    fn rounds_percent_to_one_decimal() {
        assert_eq!(system_sensors(&reading(5.0))[1].state, json!(41.3));
    }

    #[test]
    fn boot_time_is_iso8601_utc() {
        assert_eq!(iso8601_utc(0), "1970-01-01T00:00:00+00:00");
        assert_eq!(iso8601_utc(1_764_979_200), "2025-12-06T00:00:00+00:00");
        assert_eq!(iso8601_utc(951_782_400 + 3661), "2000-02-29T01:01:01+00:00");
    }

    #[test]
    fn disk_percent_and_attributes() {
        let s = disk_sensor(&DiskReading {
            total_bytes: 500_000_000_000,
            free_bytes: 125_000_000_000,
        });
        assert_eq!(s.state, json!(75.0));
        assert_eq!(s.attributes, json!({"total_gb": 500.0, "free_gb": 125.0}));
    }

    #[test]
    fn empty_disk_does_not_divide_by_zero() {
        assert_eq!(
            disk_sensor(&DiskReading {
                total_bytes: 0,
                free_bytes: 0
            })
            .state,
            json!(0.0)
        );
    }
}
