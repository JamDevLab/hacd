//! Our own toast window. It exists only while a toast is shown: an idle tray app holds no
//! webview at all (WebView2 alone costs hundreds of MB).

use super::notifications::{COUNTDOWN_TAG, Toast};
use super::util::lock;
use super::windows::builder;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewWindow};

const LABEL: &str = "toast";
const TOAST_WIDTH: f64 = 380.0;
const MARGIN: f64 = 16.0;
const MAX_PENDING: usize = 10;

#[derive(Default)]
struct Queue {
    /// The page is mounted and listens for events.
    ready: bool,
    /// A window is being created and has not asked for its toasts yet.
    creating: bool,
    /// An event went out since the page last reported its height.
    dirty: bool,
    /// Toasts that arrived before the page was ready; the page takes them on mount.
    pending: Vec<Toast>,
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue {
    ready: false,
    creating: false,
    dirty: false,
    pending: Vec::new(),
});

pub fn show(app: &AppHandle, toast: Toast) {
    let create = {
        let mut q = lock(&QUEUE);
        if q.ready {
            q.dirty = true;
            let _ = app.emit_to(LABEL, "toast-show", toast);
            return;
        }
        q.pending.push(toast);
        drop_oldest(&mut q.pending);
        !std::mem::replace(&mut q.creating, true)
    };
    // Built outside the lock: the window's own events take it on the main thread.
    if create && let Err(e) = builder(app, LABEL).and_then(|b| b.build().map_err(|e| e.to_string()))
    {
        log::warn!("toast window: {e}");
        reset(app);
    }
}

/// The page shows only three, and each can hold an image. The countdown keeps its Cancel button.
fn drop_oldest(pending: &mut Vec<Toast>) {
    if pending.len() > MAX_PENDING
        && let Some(i) = (pending.iter()).position(|t| t.tag() != Some(COUNTDOWN_TAG))
    {
        pending.remove(i);
    }
}

pub fn clear(app: &AppHandle, tag: &str) {
    let mut q = lock(&QUEUE);
    q.pending.retain(|t| t.tag() != Some(tag));
    if q.ready {
        q.dirty = true;
        let _ = app.emit_to(LABEL, "toast-clear", tag);
    }
}

/// Destroys the window and forgets what it showed. A shutdown must not go on without its Cancel button.
pub fn reset(app: &AppHandle) {
    super::commands::cancel_pending(app);
    *lock(&QUEUE) = Queue::default();
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.destroy();
    }
}

/// The toast page calls this once its listeners are set up.
#[tauri::command]
pub fn toast_take_pending(window: WebviewWindow) -> Vec<Toast> {
    if window.label() != LABEL {
        return Vec::new();
    }
    let mut q = lock(&QUEUE);
    q.ready = true;
    q.creating = false;
    std::mem::take(&mut q.pending)
}

/// Keeps the window on screen; the page scrolls when its content is taller.
fn capped_height(height: f64, screen_height: f64) -> f64 {
    height.min((screen_height - MARGIN * 5.0).max(120.0))
}

/// The toast page reports its content height; 0 means it is empty and the window goes away.
#[tauri::command]
pub fn toast_layout(app: AppHandle, height: f64) -> Result<(), String> {
    let window = app.get_webview_window(LABEL).ok_or("no toast window")?;
    if height <= 0.0 {
        // A toast sent since the page measured will make it report again.
        if !std::mem::take(&mut lock(&QUEUE).dirty) {
            reset(&app);
        }
        return Ok(());
    }
    lock(&QUEUE).dirty = false;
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
    fn a_flood_drops_the_oldest_toasts_but_not_the_countdown() {
        let mut pending = vec![Toast::test(0, Some(COUNTDOWN_TAG))];
        for id in 1..=20 {
            pending.push(Toast::test(id, None));
            drop_oldest(&mut pending);
        }
        assert_eq!(pending.len(), MAX_PENDING);
        assert_eq!(pending[0].tag(), Some(COUNTDOWN_TAG));
        assert_eq!(pending[1].id(), 12);
    }

    #[test]
    fn toast_height_stays_on_screen() {
        assert_eq!(capped_height(200.0, 1080.0), 200.0);
        assert_eq!(capped_height(5000.0, 1080.0), 1080.0 - MARGIN * 5.0);
        assert_eq!(capped_height(5000.0, 100.0), 120.0);
    }
}
