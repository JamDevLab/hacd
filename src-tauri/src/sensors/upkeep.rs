//! Pending updates, required restart and print jobs.

use crate::ha::webhook::{Sensor, SensorType};
use serde_json::json;

pub fn updates_sensor(count: u32) -> Sensor {
    let (id, name) = ("pending_updates", "Pending updates");
    Sensor::new(
        SensorType::Sensor,
        id,
        name,
        "mdi:package-down",
        json!(count),
    )
}

pub fn restart_sensor(required: bool) -> Sensor {
    Sensor::new(
        SensorType::BinarySensor,
        "restart_required",
        "Restart required",
        "mdi:restart-alert",
        json!(required),
    )
}

pub fn print_jobs_sensor(count: u32) -> Sensor {
    let (id, name) = ("print_jobs", "Print jobs");
    Sensor::new(SensorType::Sensor, id, name, "mdi:printer", json!(count))
}
