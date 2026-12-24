//! IPC commands for the settings window that only read or change simple settings.

use super::settings;
use super::status::Status;
use super::util::{lock, require_main};
use super::{AppState, SensorsView, tray};
use crate::os;
use serde::Serialize;
use tauri::Manager;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

#[derive(Serialize)]
pub struct StatusView {
    ha_url: String,
    ha_url_second: String,
    /// The address in use right now; empty = not configured.
    active_url: String,
    device_name: String,
    notification_style: settings::NotificationStyle,
    dashboard_enabled: bool,
    dashboard_keep_loaded: bool,
    flyout_keep_loaded: bool,
    flyout_enabled: bool,
    flyout_light: bool,
    flyout_light_keep_loaded: bool,
    person_map: bool,
    language: settings::Language,
    tray_click: settings::TrayClick,
    tray_icon: settings::TrayIconStyle,
    autostart: bool,
    check_updates_on_start: bool,
    notify_connection_errors: bool,
    notification_sound: String,
    allow_external_images: bool,
    /// A registration exists (the services were started).
    configured: bool,
    setup_again: bool,
    status: Status,
}

pub const PROJECT_URL: &str = "https://github.com/JamDevLab/hacd";

/// Opens the fixed project page; the UI cannot pass its own URL here.
#[tauri::command]
pub fn open_project_page() -> Result<(), String> {
    os::command::execute(&crate::actions::Action::OpenUrl(PROJECT_URL.into()))
        .map_err(|e| e.to_string())
}

/// Opens the log folder in the file manager.
#[tauri::command]
pub fn open_log_folder(app: AppHandle) -> Result<(), String> {
    let dir = app.path().app_log_dir().map_err(|e| e.to_string())?;
    os::command::execute(&crate::actions::Action::OpenUrl(
        dir.to_string_lossy().into_owned(),
    ))
    .map_err(|e| e.to_string())
}

/// Opens a new GitHub issue from the project's form. Only the app version and OS are
/// pre-filled; no URL, name or token.
#[tauri::command]
pub fn open_issue(app: AppHandle, feature: bool) -> Result<(), String> {
    let mut url =
        url::Url::parse(&format!("{PROJECT_URL}/issues/new")).map_err(|e| e.to_string())?;
    {
        let mut q = url.query_pairs_mut();
        if feature {
            q.append_pair("template", "feature_request.yml");
        } else {
            q.append_pair("template", "bug_report.yml")
                .append_pair("version", &app.package_info().version.to_string())
                .append_pair("environment", std::env::consts::OS);
        }
    }
    os::command::execute(&crate::actions::Action::OpenUrl(url.into())).map_err(|e| e.to_string())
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
        ha_url_second: s.ha_url_second,
        active_url: super::second_address::active_url(&state).unwrap_or_default(),
        notification_style: s.notification_style,
        dashboard_enabled: s.dashboard_enabled,
        dashboard_keep_loaded: s.dashboard_keep_loaded,
        flyout_keep_loaded: s.flyout_keep_loaded,
        flyout_enabled: s.flyout_enabled,
        flyout_light: s.flyout_light,
        flyout_light_keep_loaded: s.flyout_light_keep_loaded,
        person_map: s.person_map,
        language: s.language,
        tray_click: s.tray_click,
        tray_icon: s.tray_icon,
        // The OS is the source of truth (asked without holding a lock); unreadable means "off".
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        check_updates_on_start: s.check_updates_on_start,
        notify_connection_errors: s.notify_connection_errors,
        notification_sound: s.notification_sound.clone(),
        allow_external_images: s.allow_external_images,
        setup_again: s.setup_again,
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

/// Takes effect in the webview windows on reload and in the tray menu after a restart.
#[tauri::command]
pub fn set_language(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    language: settings::Language,
) -> Result<(), String> {
    require_main(&window)?;
    os::locale::set_german(language.german());
    {
        let mut s = lock(&state.settings);
        s.language = language;
        s.save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
    }
    // A kept panel still shows the old language.
    super::flyout::reload(window.app_handle());
    Ok(())
}

#[tauri::command]
pub fn set_person_map(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), String> {
    require_main(&window)?;
    let mut s = lock(&state.settings);
    s.person_map = enabled;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

/// Opens the fixed OSM copyright page (the map's attribution link).
#[tauri::command]
pub fn open_osm_copyright() -> Result<(), String> {
    os::command::execute(&crate::actions::Action::OpenUrl(
        "https://www.openstreetmap.org/copyright".into(),
    ))
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_dashboard_keep_loaded(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    keep: bool,
) -> Result<(), String> {
    require_main(&window)?;
    let mut s = lock(&state.settings);
    s.dashboard_keep_loaded = keep;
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

#[tauri::command]
pub fn set_notification_sound(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    sound: String,
) -> Result<(), String> {
    require_main(&window)?;
    if sound.len() > 600 {
        return Err("sound setting too long".into());
    }
    let mut s = lock(&state.settings);
    s.notification_sound = sound;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

/// Plays the chosen sound (file, or a test notification with the system sound).
#[tauri::command]
pub fn test_notification_sound(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
) -> Result<(), String> {
    require_main(&window)?;
    let entry = lock(&state.settings).notification_sound.clone();
    match os::sound::Choice::parse(&entry) {
        os::sound::Choice::File(path) => {
            os::sound::play(std::path::Path::new(&path)).map_err(|e| e.to_string())
        }
        os::sound::Choice::Named(name) => {
            let test = os::notify::NativeNotification {
                title: "HA Companion Desktop".into(),
                body: name.clone(),
                image: None,
                actions: Vec::new(),
                silent: false,
                sound_name: Some(name),
            };
            os::notify::show(test, Box::new(|_| {})).map_err(|e| e.to_string())
        }
        _ => Err("nothing to test".into()),
    }
}

/// System sounds this OS offers for notifications.
#[tauri::command]
pub fn get_sound_names() -> Vec<&'static str> {
    os::sound::names().to_vec()
}
