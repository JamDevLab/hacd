//! Experimental CPU and GPU temperature and GPU load sensors.

use super::round1;
use crate::ha::webhook::{Sensor, SensorType};
use crate::os::gpu::GpuReading;
use serde_json::json;

fn temperature(id: &'static str, name: &'static str, celsius: f32) -> Sensor {
    Sensor::new(
        SensorType::Sensor,
        id,
        name,
        "mdi:thermometer",
        json!(round1(celsius)),
    )
    .device_class("temperature")
    .measurement("°C")
}

pub fn cpu_temperature_sensor(celsius: f32) -> Sensor {
    temperature("cpu_temperature", "CPU temperature", celsius)
}

/// Only the values the GPU reported.
pub fn gpu_sensors(r: &GpuReading) -> Vec<Sensor> {
    let temp = r
        .temp_c
        .map(|t| temperature("gpu_temperature", "GPU temperature", t));
    let load = r.load_percent.map(|l| {
        Sensor::new(
            SensorType::Sensor,
            "gpu_load",
            "GPU load",
            "mdi:expansion-card",
            json!(round1(l)),
        )
        .measurement("%")
    });
    temp.into_iter().chain(load).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_temperature_payload() {
        let s = cpu_temperature_sensor(55.46);
        assert_eq!(s.state, json!(55.5));
        assert_eq!(s.device_class, Some("temperature"));
        assert_eq!(s.unit_of_measurement, Some("°C"));
    }

    #[test]
    fn gpu_sensors_only_for_reported_values() {
        let both = gpu_sensors(&GpuReading {
            temp_c: Some(60.0),
            load_percent: Some(12.0),
        });
        let ids: Vec<_> = both.iter().map(|s| s.unique_id).collect();
        assert_eq!(ids, ["gpu_temperature", "gpu_load"]);
        let load = gpu_sensors(&GpuReading {
            temp_c: None,
            load_percent: Some(1.0),
        });
        assert_eq!(load.len(), 1);
    }
}
