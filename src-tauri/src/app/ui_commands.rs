//! IPC commands for the settings window that only read or change simple settings.

use super::settings;
use super::status::Status;
use super::util::{lock, require_main};
use super::{AppState, SensorsView, tray};
use crate::os;
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

#[derive(Serialize)]
pub struct StatusView {
    ha_url: String,
    device_name: String,
    notification_style: settings::NotificationStyle,
    dashboard_enabled: bool,
    tray_click: settings::TrayClick,
    tray_icon: settings::TrayIconStyle,
    autostart: bool,
    check_updates_on_start: bool,
    notify_connection_errors: bool,
    allow_external_images: bool,
    /// A registration exists (the services were started).
    configured: bool,
    status: Status,
}

pub const PROJECT_URL: &str = "https://github.com/JamDevLab/hacd";

/// Opens the fixed project page; the UI cannot pass its own URL here.
#[tauri::command]
pub fn open_project_page() -> Result<(), String> {
    os::command::execute(&crate::actions::Action::OpenUrl(PROJECT_URL.into()))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_status(app: AppHandle, state: State<'_, AppState>) -> StatusView {
    let s = lock(&state.settings).clone();
    StatusView {
        device_name: if s.device_name.is_empty() {
            os::host_name()
        } else {
            s.device_name
        },
        ha_url: s.ha_url,
        notification_style: s.notification_style,
        dashboard_enabled: s.dashboard_enabled,
        tray_click: s.tray_click,
        tray_icon: s.tray_icon,
        // The OS is the source of truth (asked without holding a lock); unreadable means "off".
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        check_updates_on_start: s.check_updates_on_start,
        notify_connection_errors: s.notify_connection_errors,
        allow_external_images: s.allow_external_images,
        configured: lock(&state.conn).is_some(),
        status: lock(&state.status).clone(),
    }
}

#[tauri::command]
pub fn get_sensors(state: State<'_, AppState>) -> Option<SensorsView> {
    lock(&state.sensors).clone()
}

#[tauri::command]
pub fn set_notification_style(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    style: settings::NotificationStyle,
) -> Result<(), String> {
    super::util::require_main(&window)?;
    let mut s = lock(&state.settings);
    s.notification_style = style;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

#[tauri::command]
pub fn set_allow_external_images(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    allow: bool,
) -> Result<(), String> {
    require_main(&window)?;
    let mut s = lock(&state.settings);
    s.allow_external_images = allow;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

#[tauri::command]
pub fn set_tray_click(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    click: settings::TrayClick,
) -> Result<(), String> {
    super::util::require_main(&window)?;
    let mut s = lock(&state.settings);
    s.tray_click = click;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

#[tauri::command]
pub fn set_tray_icon(
    window: tauri::WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    style: settings::TrayIconStyle,
) -> Result<(), String> {
    super::util::require_main(&window)?;
    if let Some(tray) = app.tray_by_id("main") {
        tray.set_icon(Some(tray::icon(&app, style)))
            .map_err(|e| e.to_string())?;
    }
    let mut s = lock(&state.settings);
    s.tray_icon = style;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

#[tauri::command]
pub fn set_notify_connection_errors(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), String> {
    super::util::require_main(&window)?;
    let mut s = lock(&state.settings);
    s.notify_connection_errors = enabled;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

#[tauri::command]
pub fn set_autostart(
    app: AppHandle,
    window: tauri::WebviewWindow,
    enabled: bool,
) -> Result<(), String> {
    require_main(&window)?;
    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    result.map_err(|e| format!("could not change autostart: {e}"))
}
