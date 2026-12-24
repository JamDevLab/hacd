//! IPC for the sensors the user adds: own programs, drives, interfaces, services (settings window only).

use super::AppState;
use super::util::{lock, require_main};
use crate::os::{
    self,
    bluetooth::{Bluetooth, SystemBluetooth},
    process::{Processes, SystemProcesses},
};
use crate::sensors::extra::ExtraSensors;
use crate::sensors::script::{ScriptSensor, check_all, check_program};
use crate::sensors::script_runner::{TestRun, test_run};
use std::collections::BTreeSet;
use tauri::State;

#[tauri::command]
pub fn get_script_sensors(state: State<'_, AppState>) -> Vec<ScriptSensor> {
    lock(&state.settings).script_sensors.clone()
}

#[tauri::command]
pub fn set_script_sensors(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    list: Vec<ScriptSensor>,
) -> Result<(), String> {
    require_main(&window)?;
    check_all(&list)?;
    let mut s = lock(&state.settings);
    s.script_sensors = list;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))?;
    state.sensor_wake.notify_one();
    Ok(())
}

/// Runs the entry once as it stands in the form, saved or not.
#[tauri::command]
pub async fn test_script_sensor(
    window: tauri::WebviewWindow,
    program: String,
    args: Vec<String>,
) -> Result<TestRun, String> {
    require_main(&window)?;
    check_program(&program, &args)?;
    tauri::async_runtime::spawn_blocking(move || test_run(&program, &args))
        .await
        .map_err(|e| e.to_string())
}

/// The chosen targets and what this PC offers right now.
#[derive(serde::Serialize)]
pub struct ExtraConfig {
    chosen: ExtraSensors,
    mounts: Vec<String>,
    interfaces: Vec<String>,
    programs: BTreeSet<String>,
    has_services: bool,
    has_windows: bool,
    /// Names of the paired devices.
    bluetooth: Vec<String>,
}

#[tauri::command]
pub async fn get_extra_sensors(state: State<'_, AppState>) -> Result<ExtraConfig, String> {
    let chosen = lock(&state.settings).extra_sensors.clone();
    tauri::async_runtime::spawn_blocking(|| ExtraConfig {
        chosen,
        mounts: os::disk::list_mounts(),
        interfaces: os::network::list_interfaces(),
        programs: SystemProcesses.names(),
        has_services: os::upkeep::HAS_SERVICES,
        has_windows: os::window::HAS_WINDOW_LIST,
        bluetooth: SystemBluetooth
            .devices()
            .map_or_else(Vec::new, |d| d.into_keys().collect()),
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_extra_sensors(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    chosen: ExtraSensors,
) -> Result<(), String> {
    require_main(&window)?;
    chosen.check()?;
    let mut s = lock(&state.settings);
    s.extra_sensors = chosen;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))?;
    state.sensor_wake.notify_one();
    Ok(())
}
