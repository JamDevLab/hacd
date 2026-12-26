//! Registering this PC in HA and (re)starting the background services.

use super::status::{Part, update_status};
use super::util::{lock, require_main};
use super::{AppState, Conn, SECRET_TOKEN, SECRET_WEBHOOK_ID, hotkeys, notifications, sensor_loop};
use crate::actions::Action;
use crate::ha::client::HaClient;
use crate::ha::guard;
use crate::ha::oauth;
use crate::ha::registration::{self, RegistrationRequest};
use crate::ha::ws_client::PushChannel;
use crate::os::{self, OsError, SecretStore};
use tauri::{AppHandle, Manager};

/// Home Assistant instances that answer mDNS on this network (listens for 3 seconds).
#[tauri::command]
pub async fn discover_ha(
    window: tauri::WebviewWindow,
) -> Result<Vec<crate::ha::discover::Found>, String> {
    super::util::require_main(&window)?;
    tauri::async_runtime::spawn_blocking(|| {
        crate::ha::discover::browse(std::time::Duration::from_secs(3))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Browser login: opens HA's sign-in page, waits for the redirect to a loopback port, then connects
/// with a long-lived token made for this PC (the token never reaches the UI).
#[tauri::command]
pub async fn login_with_browser(
    window: tauri::WebviewWindow,
    app: AppHandle,
    ha_url: String,
    device_name: String,
) -> Result<(), String> {
    require_main(&window)?;
    let base = HaClient::new(&ha_url).map_err(|e| e.to_string())?;
    // Before the user types a password into a page that may not be Home Assistant.
    guard::check(base.base_url())
        .await
        .map_err(|e| e.to_string())?;
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let state = uuid::Uuid::new_v4().simple().to_string();
    let url = oauth::authorize_url(base.base_url(), port, &state).map_err(|e| e.to_string())?;
    os::command::execute(&Action::OpenUrl(url.to_string())).map_err(|e| e.to_string())?;
    let code = oauth::wait_for_code(listener, &state)
        .await
        .map_err(|e| e.to_string())?;
    let access = oauth::exchange(base.base_url(), port, &code)
        .await
        .map_err(|e| e.to_string())?;
    // HA refuses a second long-lived token with the same name, so a retry needs a new one.
    let name = format!(
        "HA Companion Desktop ({}) {}",
        device_name.trim(),
        &uuid::Uuid::new_v4().simple().to_string()[..6]
    );
    let token = oauth::long_lived_token(base.base_url(), &access, &name)
        .await
        .map_err(|e| e.to_string())?;
    connect(window, app, ha_url, token, device_name).await
}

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
    {
        let mut s = lock(&state.settings);
        if s.ha_url != ha_url.trim() {
            // It may belong to another Home Assistant and would get the new token.
            s.ha_url_second.clear();
        }
        s.ha_url = ha_url.trim().to_string();
        s.device_name = device_name;
        s.save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
    }

    start_services(&app, client, reg.webhook_id, token.trim().to_string());
    Ok(())
}

/// Stops the services and forgets the token. The webhook id and device id stay, so connecting
/// again reuses this device instead of creating a duplicate in HA.
#[tauri::command]
pub fn disconnect(window: tauri::WebviewWindow, app: AppHandle) -> Result<(), String> {
    require_main(&window)?;
    let state = app.state::<AppState>();
    forget_token(state.secrets.as_ref()).map_err(|e| e.to_string())?;
    for task in lock(&state.tasks).drain(..) {
        task.abort();
    }
    *lock(&state.conn) = None;
    state.link.reset();
    super::tray_values::refresh(&app);
    update_status(&app, |s| {
        s.sensors = Part::Off;
        s.push = Part::Off;
    });
    *lock(&state.sensors) = None;
    Ok(())
}

pub(super) fn forget_token(secrets: &dyn SecretStore) -> Result<(), OsError> {
    forget_in(secrets, &os::KeyringStore::legacy())
}

/// The old entry goes first: `migrate` would copy it back at the next start.
fn forget_in(secrets: &dyn SecretStore, legacy: &dyn SecretStore) -> Result<(), OsError> {
    legacy.delete(SECRET_TOKEN)?;
    secrets.delete(SECRET_TOKEN)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::os::MemorySecrets;

    #[test]
    fn forgetting_the_token_keeps_the_webhook_id() {
        let secrets = MemorySecrets::default();
        secrets.set(SECRET_TOKEN, "t").unwrap();
        secrets.set(SECRET_WEBHOOK_ID, "w").unwrap();
        let legacy = MemorySecrets::default();
        legacy.set(SECRET_TOKEN, "old").unwrap();
        forget_in(&secrets, &legacy).unwrap();
        forget_in(&secrets, &legacy).unwrap();
        assert_eq!(legacy.get(SECRET_TOKEN).unwrap(), None);
        assert_eq!(secrets.get(SECRET_TOKEN).unwrap(), None);
        assert_eq!(
            secrets.get(SECRET_WEBHOOK_ID).unwrap().as_deref(),
            Some("w")
        );
    }
}
