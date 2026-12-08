//! Small shared helpers for the Tauri glue.

use super::AppState;
use serde_json::Value;
use tauri::{AppHandle, Manager, WebviewWindow};

pub use crate::sync::lock;

/// Sensitive commands (allowlist, updates, connection, hotkeys, autostart) may only come from
/// the settings window. The small popups show less code, so an XSS there must not reach them.
pub fn require_main(window: &WebviewWindow) -> Result<(), String> {
    if window.label() == super::windows::MAIN_WINDOW {
        Ok(())
    } else {
        Err("not allowed from this window".into())
    }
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
