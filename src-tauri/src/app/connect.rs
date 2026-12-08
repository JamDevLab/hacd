//! Registering this PC in HA and (re)starting the background services.

use super::util::{lock, require_main};
use super::{AppState, Conn, SECRET_TOKEN, SECRET_WEBHOOK_ID, hotkeys, notifications, sensor_loop};
use crate::ha::client::HaClient;
use crate::ha::registration::{self, RegistrationRequest};
use crate::ha::ws_client::PushChannel;
use crate::os;
use tauri::{AppHandle, Manager};

/// Registers this PC in HA, stores the secrets and starts sending sensors.
#[tauri::command]
pub async fn connect(
    window: tauri::WebviewWindow,
    app: AppHandle,
    ha_url: String,
    token: String,
    device_name: String,
) -> Result<(), String> {
    require_main(&window)?;
    let state = app.state::<AppState>();
    let device_name = device_name.trim().to_string();
    if token.trim().is_empty() || device_name.is_empty() {
        return Err("Token and device name are required.".into());
    }
    let client = HaClient::new(&ha_url).map_err(|e| e.to_string())?;
    let device_id = state.device_id();
    let req = registration_request(&device_id, &device_name);
    let reg = client
        .register(token.trim(), &req)
        .await
        .map_err(|e| e.to_string())?;
    if !registration::valid_webhook_id(&reg.webhook_id) {
        return Err("Home Assistant returned an invalid webhook id.".into());
    }

    state
        .secrets
        .set(SECRET_TOKEN, token.trim())
        .and_then(|_| state.secrets.set(SECRET_WEBHOOK_ID, &reg.webhook_id))
        .map_err(|e| e.to_string())?;
    let settings = {
        let mut s = lock(&state.settings);
        s.ha_url = ha_url.trim().to_string();
        s.device_name = device_name;
        s.clone()
    };
    settings
        .save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))?;

    start_services(&app, client, reg.webhook_id, token.trim().to_string());
    Ok(())
}

fn registration_request(device_id: &str, device_name: &str) -> RegistrationRequest {
    let (manufacturer, model) = os::hardware::manufacturer_and_model();
    RegistrationRequest::new(device_id, device_name, &os::os_name(), &os::os_version())
        .hardware(manufacturer, model)
}

/// Keeps HA's device page current (app version, OS, model) on every start.
async fn update_registration(app: AppHandle, client: HaClient, webhook_id: String) {
    let body = {
        let s = lock(&app.state::<AppState>().settings).clone();
        registration_request(&s.device_id, &s.device_name).update_body()
    };
    match client.webhook(&webhook_id, &body).await {
        Ok(_) => log::info!("device info sent to Home Assistant"),
        Err(e) => log::warn!("could not update device info: {e}"),
    }
}

/// (Re)starts the sensor loop and the push channel for the given registration.
pub fn start_services(app: &AppHandle, client: HaClient, webhook_id: String, token: String) {
    let state = app.state::<AppState>();
    for old in lock(&state.tasks).drain(..) {
        old.abort();
    }
    let link = state.link.clone();
    link.reset();
    let channel = PushChannel {
        base_url: client.base_url().clone(),
        token: token.clone(),
        webhook_id: webhook_id.clone(),
        link: link.clone(),
    };
    *lock(&state.conn) = Some(Conn {
        client: client.clone(),
        webhook_id: webhook_id.clone(),
        token,
    });
    let tasks = vec![
        tauri::async_runtime::spawn(update_registration(
            app.clone(),
            client.clone(),
            webhook_id.clone(),
        )),
        tauri::async_runtime::spawn(sensor_loop::run(app.clone(), client, webhook_id)),
        tauri::async_runtime::spawn(notifications::run(app.clone(), channel)),
        tauri::async_runtime::spawn(hotkeys::entities_feed(app.clone(), link)),
    ];
    *lock(&state.tasks) = tasks;
}
