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
use tauri::{AppHandle, Manager};
use tokio::sync::{Semaphore, mpsc};

static NEXT_TOAST_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Serialize, Clone)]
pub(super) struct Toast {
    id: u64,
    #[serde(flatten)]
    notification: Notification,
    /// `data:` URL, already loaded by Rust (the toast window has no network access).
    image_data: Option<String>,
}

impl Toast {
    pub(super) fn tag(&self) -> Option<&str> {
        self.notification.tag.as_deref()
    }
}

#[cfg(test)]
impl Toast {
    pub(super) fn test(id: u64, tag: Option<&str>) -> Self {
        let notification = Notification {
            title: String::new(),
            message: String::new(),
            tag: tag.map(Into::into),
            image: None,
            actions: Vec::new(),
        };
        Self {
            id,
            notification,
            image_data: None,
        }
    }

    pub(super) fn id(&self) -> u64 {
        self.id
    }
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

/// The last three for the light panel, cut to what fits a tooltip.
pub fn latest(state: &AppState) -> Vec<serde_json::Value> {
    let entries = lock(&state.notifications).newest_first();
    let cut = |s: &str| s.chars().take(300).collect::<String>();
    let note = |n: &NotificationEntry| {
        let title = if n.title.is_empty() {
            "HA Companion Desktop"
        } else {
            &n.title
        };
        serde_json::json!({ "title": cut(title), "message": cut(&n.message) })
    };
    entries.iter().take(3).map(note).collect()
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
    // Aborting `run` (reconnect) drops this guard, which stops the channel task with it.
    let _channel_task = AbortOnDrop(tauri::async_runtime::spawn(channel.run(tx, move |st| {
        match &st {
            PushStatus::Retrying(_) | PushStatus::Stopped(_) => log::warn!("push channel: {st:?}"),
            _ => log::info!("push channel: {st:?}"),
        }
        if st == PushStatus::Connected {
            // The integration marks the values unavailable while the PC is gone.
            let state = status_app.state::<AppState>();
            state.resend_sensors.store(true, Ordering::Relaxed);
            state.sensor_wake.notify_one();
        }
        let part = match st {
            PushStatus::Connecting => Part::Pending("connecting".into()),
            PushStatus::Connected => Part::Ok,
            PushStatus::Retrying(m) => Part::Pending(m),
            PushStatus::Stopped(m) => Part::Error(m),
        };
        set_push_status(&status_app, part);
    })));

    while let Some(push) = rx.recv().await {
        match push {
            Push::Show(n) => {
                record(&app, &n);
                // Own task: a slow image server must not delay later pushes.
                let app = app.clone();
                spawn_limited(&SHOWING, "notification", async move { show(&app, n).await });
            }
            // shortcut: clears only our toast window, not OS notifications; add WinRT tags if needed.
            // The countdown keeps its cancel button.
            Push::Clear { tag } if tag == COUNTDOWN_TAG => {}
            Push::Clear { tag } => {
                super::toast::clear(&app, &tag);
            }
            // Own task: a shutdown countdown must not block further pushes.
            Push::Command { name, data } => {
                let command = super::commands::handle(app.clone(), name, data);
                spawn_limited(&COMMANDS, "command", command);
            }
        }
    }
}

/// Separate limits, so a flood of notifications does not hold up a command.
static SHOWING: Semaphore = Semaphore::const_new(32);
static COMMANDS: Semaphore = Semaphore::const_new(16);

/// Runs `task` unless too many are running already. False if it was dropped.
fn spawn_limited(
    limit: &'static Semaphore,
    what: &str,
    task: impl Future<Output = ()> + Send + 'static,
) -> bool {
    let Ok(slot) = limit.try_acquire() else {
        log::warn!("{what} dropped: too many at once");
        return false;
    };
    tauri::async_runtime::spawn(async move {
        task.await;
        drop(slot);
    });
    true
}

struct AbortOnDrop(tauri::async_runtime::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Shows a notification the way the user chose (system or toast window).
pub(super) async fn show(app: &AppHandle, notification: Notification) {
    let allow_external = lock(&app.state::<AppState>().settings).allow_external_images;
    // Each can take 5 MiB until its notification is shown; in a flood the others come without.
    static IMAGES: Semaphore = Semaphore::const_new(8);
    let slot = IMAGES.try_acquire();
    let image = match (&notification.image, conn_parts(app)) {
        (Some(image), Some((client, token, _))) if slot.is_ok() => client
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
    // Only our own window has a text field that works the same on every system.
    let needs_text = notification.actions.iter().any(|a| a.reply);
    if style == NotificationStyle::System
        && !needs_text
        && show_native(app, id, &notification, image.as_ref(), (silent, sound_name)).await
    {
        return;
    }
    let toast = Toast {
        id,
        image_data: image.as_ref().map(Image::data_url),
        notification,
    };
    super::toast::show(app, toast);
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
            if let Err(e) = send_action(&handle, &action, tag.as_deref(), None).await {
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
    // It can be a camera picture.
    super::settings::write_private(&path, &img.bytes).ok()?;
    Some(path)
}

/// Tag of the countdown toast; the toast page sends its Cancel button to `cancel_pending_command`.
pub(super) const COUNTDOWN_TAG: &str = "pc-command-countdown";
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
                reply: false,
            }],
        },
        image_data: None,
    };
    super::toast::show(app, toast);
}

/// A short message from the app itself, shown the way the user chose for notifications.
pub fn show_notice(app: &AppHandle, message: String) {
    let app = app.clone();
    let notice = Notification {
        title: "HA Companion Desktop".into(),
        message,
        tag: None,
        image: None,
        actions: Vec::new(),
    };
    tauri::async_runtime::spawn(async move { show(&app, notice).await });
}

pub fn clear_countdown(app: &AppHandle) {
    super::toast::clear(app, COUNTDOWN_TAG);
}

pub(super) fn conn_parts(app: &AppHandle) -> Option<(crate::ha::client::HaClient, String, String)> {
    let state = app.state::<AppState>();
    let conn = lock(&state.conn);
    conn.as_ref()
        .map(|c| (c.client.clone(), c.token.clone(), c.webhook_id.clone()))
}

async fn send_action(
    app: &AppHandle,
    action: &str,
    tag: Option<&str>,
    reply: Option<&str>,
) -> Result<(), String> {
    send_webhook(app, |id| notification_action_body(action, tag, reply, id)).await
}

/// A toast-window button was clicked: tell HA via the `fire_event` webhook.
#[tauri::command]
pub async fn notification_action(
    app: AppHandle,
    action: String,
    tag: Option<String>,
    reply: Option<String>,
) -> Result<(), String> {
    send_action(&app, &action, tag.as_deref(), reply.as_deref()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_flood_is_dropped_until_a_task_ends() {
        static LIMIT: Semaphore = Semaphore::const_new(2);
        let (end, ended) = tokio::sync::oneshot::channel::<()>();
        assert!(spawn_limited(&LIMIT, "test", async {
            let _ = ended.await;
        }));
        assert!(spawn_limited(&LIMIT, "test", std::future::pending()));
        assert!(!spawn_limited(&LIMIT, "test", async {}));
        end.send(()).unwrap();
        // Returns once the first task has given its slot back.
        drop(LIMIT.acquire().await.unwrap());
        assert!(spawn_limited(&LIMIT, "test", async {}));
    }
}
