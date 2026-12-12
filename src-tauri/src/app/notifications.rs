//! Shows pushed notifications and reports button presses back to HA.
//! Style "system" uses the OS notification center (Windows toast, Linux D-Bus); where
//! that is missing or fails (e.g. minimal Linux setups) our own toast window is used instead.

use super::AppState;
use super::settings::NotificationStyle;
use super::status::{Part, set_push_status};
use super::util::{lock, send_webhook};
use crate::ha::client::Image;
use crate::ha::push::{Notification, Push};
use crate::ha::webhook::notification_action_body;
use crate::ha::ws_client::{PushChannel, PushStatus};
use crate::os::notify::{self, NativeNotification};
use crate::os::sound;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager};
use tokio::sync::mpsc;

const TOAST_WIDTH: f64 = 380.0;
const MARGIN: f64 = 16.0;
static NEXT_TOAST_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Serialize, Clone)]
struct Toast {
    id: u64,
    #[serde(flatten)]
    notification: Notification,
    /// `data:` URL, already loaded by Rust (the toast window has no network access).
    image_data: Option<String>,
}

/// One received notification as shown in the history. No image, actions or secrets.
#[derive(Serialize, Clone)]
pub struct NotificationEntry {
    title: String,
    message: String,
    tag: Option<String>,
    /// Unix seconds.
    time: u64,
}

#[tauri::command]
pub fn get_notifications(state: tauri::State<'_, AppState>) -> Vec<NotificationEntry> {
    lock(&state.notifications).newest_first()
}

fn record(app: &AppHandle, n: &Notification) {
    let entry = NotificationEntry {
        title: n.title.clone(),
        message: n.message.clone(),
        tag: n.tag.clone(),
        time: super::unix_now(),
    };
    lock(&app.state::<AppState>().notifications).push(entry.clone());
    super::windows::emit_ui(app, "notification-added", entry);
}

/// Opens the push channel and turns incoming pushes into toasts. Runs until aborted.
pub async fn run(app: AppHandle, channel: PushChannel) {
    let (tx, mut rx) = mpsc::channel::<Push>(16);
    let status_app = app.clone();
    let channel_task = tauri::async_runtime::spawn(channel.run(tx, move |st| {
        match &st {
            PushStatus::Retrying(_) | PushStatus::Stopped(_) => log::warn!("push channel: {st:?}"),
            _ => log::info!("push channel: {st:?}"),
        }
        let part = match st {
            PushStatus::Connecting => Part::Pending("connecting".into()),
            PushStatus::Connected => Part::Ok,
            PushStatus::Retrying(m) => Part::Pending(m),
            PushStatus::Stopped(m) => Part::Error(m),
        };
        set_push_status(&status_app, part);
    }));

    while let Some(push) = rx.recv().await {
        match push {
            Push::Show(n) => {
                record(&app, &n);
                // Own task: a slow image server must not delay later pushes.
                let app = app.clone();
                tauri::async_runtime::spawn(async move { show(&app, n).await });
            }
            // shortcut: clears only our toast window, not OS notifications; add WinRT tags if needed.
            Push::Clear { tag } => {
                let _ = app.emit_to("toast", "toast-clear", tag);
            }
            // Own task: a shutdown countdown must not block further pushes.
            Push::Command { name, data } => {
                tauri::async_runtime::spawn(super::commands::handle(app.clone(), name, data));
            }
        }
    }
    channel_task.abort();
}

/// Shows a notification the way the user chose (system or toast window).
pub(super) async fn show(app: &AppHandle, notification: Notification) {
    let allow_external = lock(&app.state::<AppState>().settings).allow_external_images;
    let image = match (&notification.image, conn_parts(app)) {
        (Some(image), Some((client, token, _))) => client
            .fetch_image(&token, image, allow_external)
            .await
            .map_err(|e| log::info!("notification image ignored: {e}"))
            .ok(),
        _ => None,
    };
    let id = NEXT_TOAST_ID.fetch_add(1, Ordering::Relaxed);
    let (style, sound) = {
        let state = app.state::<AppState>();
        let s = lock(&state.settings);
        (
            s.notification_style,
            sound::Choice::parse(&s.notification_sound),
        )
    };
    // A file is played by us, so the notification system stays quiet for it.
    if let sound::Choice::File(path) = &sound
        && let Err(e) = sound::play(std::path::Path::new(path))
    {
        log::warn!("notification sound: {e}");
    }
    let silent = matches!(sound, sound::Choice::Silent | sound::Choice::File(_));
    let sound_name = match &sound {
        sound::Choice::Named(n) => Some(n.clone()),
        _ => None,
    };
    if style == NotificationStyle::System
        && show_native(app, id, &notification, image.as_ref(), (silent, sound_name)).await
    {
        return;
    }
    let toast = Toast {
        id,
        image_data: image.as_ref().map(Image::data_url),
        notification,
    };
    let _ = app.emit_to("toast", "toast-show", toast);
}

/// True if the OS showed it; false means "use the toast window".
async fn show_native(
    app: &AppHandle,
    id: u64,
    n: &Notification,
    image: Option<&Image>,
    (silent, sound_name): (bool, Option<String>),
) -> bool {
    let native = NativeNotification {
        title: if n.title.is_empty() {
            "Home Assistant".into()
        } else {
            n.title.clone()
        },
        body: n.message.clone(),
        image: image.and_then(|img| save_image(app, id, img)),
        actions: n
            .actions
            .iter()
            .map(|a| (a.action.clone(), a.title.clone()))
            .collect(),
        silent,
        sound_name,
    };
    let (handle, tag) = (app.clone(), n.tag.clone());
    let on_action: notify::OnAction = Box::new(move |action| {
        tauri::async_runtime::spawn(async move {
            if let Err(e) = send_action(&handle, &action, tag.as_deref()).await {
                log::warn!("could not report notification action: {e}");
            }
        });
    });
    // Both calls talk to the OS synchronously (D-Bus / WinRT).
    let result = tauri::async_runtime::spawn_blocking(move || {
        notify::available().then(|| notify::show(native, on_action))
    })
    .await;
    match result {
        Ok(Some(Ok(()))) => {
            log::info!("native notification shown");
            true
        }
        Ok(Some(Err(e))) => {
            log::warn!("native notification failed, using toast window: {e}");
            false
        }
        _ => false,
    }
}

/// OS notifications need a local file. Rotating slots keep the cache small.
fn save_image(app: &AppHandle, id: u64, img: &Image) -> Option<PathBuf> {
    let dir = app.path().app_cache_dir().ok()?.join("notification-images");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{}.{}", id % 20, img.extension()));
    std::fs::write(&path, &img.bytes).ok()?;
    Some(path)
}

/// Tag of the countdown toast; the toast page sends its Cancel button to `cancel_pending_command`.
const COUNTDOWN_TAG: &str = "pc-command-countdown";
pub const CANCEL_ACTION: &str = "__cancel_command";

/// Shows the countdown in the toast window (always visible, unlike OS notifications).
pub fn show_countdown(app: &AppHandle, message: String) {
    let toast = Toast {
        id: NEXT_TOAST_ID.fetch_add(1, Ordering::Relaxed),
        notification: Notification {
            title: "HA Companion Desktop".into(),
            message,
            tag: Some(COUNTDOWN_TAG.into()),
            image: None,
            actions: vec![crate::ha::push::Action {
                action: CANCEL_ACTION.into(),
                title: "Cancel".into(),
            }],
        },
        image_data: None,
    };
    let _ = app.emit_to("toast", "toast-show", toast);
}

pub fn clear_countdown(app: &AppHandle) {
    let _ = app.emit_to("toast", "toast-clear", COUNTDOWN_TAG);
}

pub(super) fn conn_parts(app: &AppHandle) -> Option<(crate::ha::client::HaClient, String, String)> {
    let state = app.state::<AppState>();
    let conn = lock(&state.conn);
    conn.as_ref()
        .map(|c| (c.client.clone(), c.token.clone(), c.webhook_id.clone()))
}

async fn send_action(app: &AppHandle, action: &str, tag: Option<&str>) -> Result<(), String> {
    send_webhook(app, |id| notification_action_body(action, tag, id)).await
}

/// A toast-window button was clicked: tell HA via the `fire_event` webhook.
#[tauri::command]
pub async fn notification_action(
    app: AppHandle,
    action: String,
    tag: Option<String>,
) -> Result<(), String> {
    send_action(&app, &action, tag.as_deref()).await
}

/// Keeps the window on screen; the page scrolls when its content is taller.
fn capped_height(height: f64, screen_height: f64) -> f64 {
    height.min((screen_height - MARGIN * 5.0).max(120.0))
}

/// The toast page reports its content height; 0 hides the window.
#[tauri::command]
pub fn toast_layout(app: AppHandle, height: f64) -> Result<(), String> {
    let window = app.get_webview_window("toast").ok_or("no toast window")?;
    if height <= 0.0 {
        return window.hide().map_err(|e| e.to_string());
    }
    // Wayland compositors report no primary monitor or ignore positions: then the
    // compositor decides where the window goes.
    let monitor = window
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| window.current_monitor().ok().flatten())
        .or_else(|| window.available_monitors().ok()?.into_iter().next());
    let height = monitor.as_ref().map_or(height, |m| {
        capped_height(height, m.size().to_logical::<f64>(m.scale_factor()).height)
    });
    window
        .set_size(LogicalSize::new(TOAST_WIDTH, height))
        .map_err(|e| e.to_string())?;
    if let Some(monitor) = monitor {
        let scale = monitor.scale_factor();
        let screen = monitor.size().to_logical::<f64>(scale);
        let origin = monitor.position().to_logical::<f64>(scale);
        // Bottom right, above a typical taskbar.
        let x = origin.x + screen.width - TOAST_WIDTH - MARGIN;
        let y = origin.y + screen.height - height - MARGIN * 4.0;
        let _ = window.set_position(LogicalPosition::new(x, y));
    }
    window.show().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_height_stays_on_screen() {
        assert_eq!(capped_height(200.0, 1080.0), 200.0);
        assert_eq!(capped_height(5000.0, 1080.0), 1080.0 - MARGIN * 5.0);
        assert_eq!(capped_height(5000.0, 100.0), 120.0);
    }
}
