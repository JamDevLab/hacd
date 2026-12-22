//! IPC for the sensor list: which sensors exist, which are on, which this PC can report.

use super::AppState;
use super::util::{lock, require_main};
use crate::os;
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

/// What the disk and network selects offer, and what is chosen (empty = default).
#[derive(Serialize)]
pub struct SensorTargets {
    mounts: Vec<String>,
    interfaces: Vec<String>,
    disk_mount: String,
    network_interface: String,
}

#[tauri::command]
pub async fn get_sensor_targets(state: State<'_, AppState>) -> Result<SensorTargets, String> {
    let (mounts, interfaces) = tauri::async_runtime::spawn_blocking(|| {
        (os::disk::list_mounts(), os::network::list_interfaces())
    })
    .await
    .map_err(|e| e.to_string())?;
    let s = lock(&state.settings);
    Ok(SensorTargets {
        mounts,
        interfaces,
        disk_mount: s.disk_mount.clone(),
        network_interface: s.network_interface.clone(),
    })
}

/// Empty (the default) or one of the listed names.
fn validated(choice: &str, listed: &[String]) -> Result<String, String> {
    if choice.is_empty() || listed.iter().any(|n| n == choice) {
        Ok(choice.to_string())
    } else {
        Err(format!("unknown choice: {choice}"))
    }
}

#[tauri::command]
pub async fn set_sensor_target(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    kind: String,
    choice: String,
) -> Result<(), String> {
    require_main(&window)?;
    let disk = match kind.as_str() {
        "disk" => true,
        "network" => false,
        _ => return Err(format!("unknown kind: {kind}")),
    };
    let listed = tauri::async_runtime::spawn_blocking(move || {
        if disk {
            os::disk::list_mounts()
        } else {
            os::network::list_interfaces()
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    let choice = validated(&choice, &listed)?;
    let mut s = lock(&state.settings);
    if disk {
        s.disk_mount = choice
    } else {
        s.network_interface = choice
    }
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))?;
    state.sensor_wake.notify_one();
    Ok(())
}

#[tauri::command]
pub fn get_location_config(state: State<'_, AppState>) -> (bool, Vec<String>) {
    let s = lock(&state.settings);
    (s.report_location, s.home_wifi.clone())
}

#[tauri::command]
pub fn set_location_config(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    enabled: bool,
    home_wifi: Vec<String>,
) -> Result<(), String> {
    require_main(&window)?;
    let mut s = lock(&state.settings);
    s.report_location = enabled;
    s.home_wifi = home_wifi
        .iter()
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .collect();
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))?;
    state.sensor_wake.notify_one();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choice_must_be_empty_or_listed() {
        let listed = vec!["eth0".to_string()];
        assert_eq!(validated("", &listed).unwrap(), "");
        assert_eq!(validated("eth0", &listed).unwrap(), "eth0");
        assert!(validated("eth1", &listed).is_err());
    }
}

/// (normal, fast) seconds between sensor rounds.
#[tauri::command]
pub fn get_sensor_intervals(state: State<'_, AppState>) -> (u32, u32) {
    let s = lock(&state.settings);
    (s.sensor_interval_secs, s.sensor_fast_interval_secs)
}

#[tauri::command]
pub fn set_sensor_intervals(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    normal: u32,
    fast: u32,
) -> Result<(), String> {
    require_main(&window)?;
    if !super::settings::SENSOR_INTERVAL_RANGE.contains(&normal)
        || !super::settings::FAST_INTERVAL_RANGE.contains(&fast)
    {
        return Err("interval out of range".into());
    }
    let mut s = lock(&state.settings);
    s.sensor_interval_secs = normal;
    s.sensor_fast_interval_secs = fast;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))?;
    state.sensor_wake.notify_one();
    Ok(())
}
