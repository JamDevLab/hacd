//! Small shared helpers for the Tauri glue.

use super::AppState;
use serde_json::Value;
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, Manager};

/// Locks, ignoring poisoning: our guarded data stays valid after a panic elsewhere.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Posts a webhook body built from this device's id. `Err` if not connected or HA refuses.
pub async fn send_webhook(app: &AppHandle, body: impl FnOnce(&str) -> Value) -> Result<(), String> {
    let (client, _, webhook_id) = super::notifications::conn_parts(app).ok_or("not connected")?;
    let device_id = app.state::<AppState>().device_id();
    client
        .webhook(&webhook_id, &body(&device_id))
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}
