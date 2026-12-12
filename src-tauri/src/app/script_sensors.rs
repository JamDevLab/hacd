//! IPC for the script sensor list (settings window only).

use super::AppState;
use super::util::{lock, require_main};
use crate::sensors::script::{ScriptSensor, check_all};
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
