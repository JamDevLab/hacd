//! Tells HA that this PC's values are no longer current when the app ends.

use super::AppState;
use super::util::lock;
use crate::ha::webhook::update_sensor_states_body;
use crate::os;
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// Windows ends an app that takes longer than about 5 seconds during a shutdown.
const SIGN_OFF_TIMEOUT: Duration = Duration::from_secs(2);

/// Ends the app the normal way when the OS asks for it, so `run` below gets its turn.
pub fn watch_shutdown(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        os::shutdown::requested().await;
        log::info!("the system asked the app to end");
        app.exit(0);
    });
}

/// Blocks shortly: the process ends right after `RunEvent::Exit`.
pub fn run(app: &AppHandle) {
    let state = app.state::<AppState>();
    // The sensor loop must not send fresh values after the sign-off.
    for task in lock(&state.tasks).drain(..) {
        task.abort();
    }
    let sensors = std::mem::take(&mut *lock(&state.sign_off));
    let Some((client, _, webhook_id)) = super::notifications::conn_parts(app) else {
        return;
    };
    if sensors.is_empty() {
        return;
    }
    let body = update_sensor_states_body(&sensors);
    match tauri::async_runtime::block_on(client.webhook_within(
        &webhook_id,
        &body,
        SIGN_OFF_TIMEOUT,
    )) {
        Ok(_) => log::info!("signed off: {} sensors set to unavailable", sensors.len()),
        Err(e) => log::warn!("could not sign off: {e}"),
    }
}
