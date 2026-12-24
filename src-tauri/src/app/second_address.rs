//! Two addresses of the same Home Assistant, usually the local and the external one: switches
//! the running services to the one that answers.

use super::AppState;
use super::util::{lock, require_main};
use crate::ha::address;
use crate::ha::client::HaClient;
use crate::ha::guard::{self, Guard};
use crate::os::wifi::{SystemWifi, WifiInfo};
use std::time::Duration;
use tauri::{AppHandle, Manager, State, WebviewWindow};

const EVERY: Duration = Duration::from_secs(20);

pub fn active_url(state: &AppState) -> Option<String> {
    let conn = lock(&state.conn);
    conn.as_ref().map(|c| c.client.base_url().to_string())
}

#[tauri::command]
pub fn set_second_url(
    window: WebviewWindow,
    state: State<'_, AppState>,
    url: String,
) -> Result<(), String> {
    require_main(&window)?;
    let mut s = lock(&state.settings);
    let mut new = s.clone();
    new.ha_url_second = address::check_second(&s.ha_url, &url)?;
    new.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))?;
    *s = new;
    Ok(())
}

/// Must run before the services start.
pub fn install_guard(app: &AppHandle) {
    let app = app.clone();
    guard::install(Guard {
        names: Box::new(move |url| {
            let state = app.state::<AppState>();
            let s = lock(&state.settings);
            guard::names(&s.ha_url, &s.ha_url_second, &s.home_wifi, url)
        }),
        wifi: || SystemWifi.read().ok().flatten().map(|w| w.ssid),
    });
}

/// Runs as long as the app.
pub async fn watch(app: AppHandle) {
    loop {
        tokio::time::sleep(EVERY).await;
        check(&app).await;
    }
}

async fn check(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (first, second) = {
        let s = lock(&state.settings);
        (s.ha_url.clone(), s.ha_url_second.clone())
    };
    let Some(active) = active_url(&state) else {
        return;
    };
    let Ok(first) = HaClient::new(&first) else {
        return;
    };
    let on_first = first.base_url().as_str() == active;
    let foreign = guard::check(first.base_url()).await.is_err();
    if foreign && on_first {
        // Its page signs in to HA again by itself.
        super::dashboard::discard(app);
    }
    let wanted = if second.is_empty() {
        // The second address was removed while it was in use.
        (!on_first).then_some(first)
    } else if on_first && !foreign && state.link.connected() {
        None
    } else if let Ok(second) = HaClient::new(&second) {
        address::pick(&first, &second).await
    } else {
        None
    };
    let Some(client) = wanted.filter(|c| c.base_url().as_str() != active) else {
        return;
    };
    // Disconnected or signed in again during the check: that wins.
    let (webhook_id, token) = {
        let conn = lock(&state.conn);
        match conn.as_ref() {
            Some(c) if c.client.base_url().as_str() == active => {
                (c.webhook_id.clone(), c.token.clone())
            }
            _ => return,
        }
    };
    log::info!("switching to the other address of Home Assistant");
    super::connect::start_services(app, client, webhook_id, token);
}
