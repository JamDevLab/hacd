//! IPC for the sensor list: which sensors exist, which are on, which this PC can report.

use super::AppState;
use super::util::{lock, require_main};
use crate::sensors::{CATALOG, Group, Sources};
use serde::Serialize;
use std::sync::OnceLock;
use tauri::State;

static AVAILABLE: OnceLock<Vec<&'static str>> = OnceLock::new();

#[derive(Serialize)]
pub struct SensorEntry {
    id: &'static str,
    group: Group,
    enabled: bool,
    /// The OS can report it (a battery exists, idle time is supported, ...).
    available: bool,
}

#[tauri::command]
pub async fn get_sensor_config(state: State<'_, AppState>) -> Result<Vec<SensorEntry>, String> {
    // Probing reads /proc and the registry and may start nvidia-smi, so it runs once per start,
    // off the async runtime. shortcut: hardware added later shows up after a restart.
    let available = match AVAILABLE.get() {
        Some(ids) => ids,
        None => {
            let ids = tauri::async_runtime::spawn_blocking(|| {
                Sources::real().map(|mut s| s.available_ids())
            })
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
            AVAILABLE.get_or_init(|| ids)
        }
    };
    let toggles = lock(&state.settings).sensors.clone();
    Ok(CATALOG
        .iter()
        .map(|d| SensorEntry {
            id: d.id,
            group: d.group,
            enabled: toggles.is_on(d.id),
            available: available.contains(&d.id),
        })
        .collect())
}

/// Saves the switch and wakes the sensor loop, which registers or disables the sensor in HA.
#[tauri::command]
pub fn set_sensor_enabled(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<(), String> {
    require_main(&window)?;
    let mut s = lock(&state.settings);
    if !s.sensors.set(&id, enabled) {
        return Err(format!("unknown sensor: {id}"));
    }
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))?;
    state.sensor_wake.notify_one();
    Ok(())
}
