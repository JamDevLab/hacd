//! Update check against GitHub Releases (tauri-plugin-updater). Never installs without a click.

use super::AppState;
use super::util::{lock, require_main};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_updater::UpdaterExt;

/// Version found by the check on start, so the Info page can show it later.
#[derive(Default)]
pub struct Pending(Mutex<Option<String>>);

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UpdateStatus {
    UpToDate,
    Available {
        version: String,
    },
    /// No release or no `latest.json` published yet.
    NoInfo,
    Error {
        message: String,
    },
}

async fn check(app: &AppHandle) -> UpdateStatus {
    let updater = match app.updater() {
        Ok(u) => u,
        Err(e) => {
            return UpdateStatus::Error {
                message: e.to_string(),
            };
        }
    };
    // A non-success status from the endpoint (e.g. 404 before the first release) comes back as
    // `ReleaseNotFound`, which `classify` turns into `NoInfo`.
    match updater.check().await {
        Ok(Some(u)) => UpdateStatus::Available { version: u.version },
        Ok(None) => UpdateStatus::UpToDate,
        Err(e) => classify(&e),
    }
}

/// GitHub answers 404 until the first release with a `latest.json` exists.
fn classify(e: &tauri_plugin_updater::Error) -> UpdateStatus {
    let msg = e.to_string();
    if msg.contains("404") || matches!(e, tauri_plugin_updater::Error::ReleaseNotFound) {
        UpdateStatus::NoInfo
    } else {
        UpdateStatus::Error { message: msg }
    }
}

/// Background check on start; the result goes to the log and `Pending`.
pub fn check_on_start(app: &AppHandle) {
    let enabled = lock(&app.state::<AppState>().settings).check_updates_on_start;
    if !enabled {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match check(&app).await {
            UpdateStatus::Available { version } => {
                log::info!("update {version} is available");
                set_pending(&app, Some(version));
            }
            UpdateStatus::Error { message } => log::warn!("update check failed: {message}"),
            _ => {}
        }
    });
}

#[tauri::command]
pub async fn check_for_updates(app: AppHandle) -> UpdateStatus {
    let status = check(&app).await;
    // Keep the "pending" hint in sync with what the user just saw.
    match &status {
        UpdateStatus::Available { version } => set_pending(&app, Some(version.clone())),
        UpdateStatus::UpToDate => set_pending(&app, None),
        _ => {}
    }
    status
}

fn set_pending(app: &AppHandle, version: Option<String>) {
    *lock(&app.state::<Pending>().0) = version;
}

#[tauri::command]
pub fn get_pending_update(pending: State<'_, Pending>) -> Option<String> {
    lock(&pending.0).clone()
}

/// Downloads and installs the update, then restarts. The plugin verifies the signature.
#[tauri::command]
pub async fn install_update(app: AppHandle, window: tauri::WebviewWindow) -> Result<(), String> {
    require_main(&window)?;
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or("no update available")?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    app.restart()
}

#[tauri::command]
pub fn set_check_updates_on_start(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), String> {
    super::util::require_main(&window)?;
    let mut s = lock(&state.settings);
    s.check_updates_on_start = enabled;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}
