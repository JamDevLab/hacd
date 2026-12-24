//! Window helpers: on-demand creation from tauri.conf.json, popup closing, events to open windows.

use super::util::lock;
use crate::os::window::set_cloaked;
use serde::Serialize;
use std::sync::Mutex;
use tauri::webview::PageLoadEvent;
use tauri::{
    AppHandle, Emitter, Manager, Monitor, PhysicalPosition, WebviewWindow, WebviewWindowBuilder,
    Window, WindowEvent, Wry,
};

pub const MAIN_WINDOW: &str = "main";
pub const FLYOUT_WINDOW: &str = "flyout";
pub const OVERLAY_WINDOW: &str = "overlay";
const UI_WINDOWS: [&str; 3] = [MAIN_WINDOW, FLYOUT_WINDOW, OVERLAY_WINDOW];

/// Popups that have had focus once; only those close on focus loss (some window systems report
/// a blur while the window is still opening).
static ARMED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Windows reports short blurs while a popup opens (e.g. when the webview takes focus), so a
/// popup closes only if it is still unfocused after this.
const BLUR_GRACE: std::time::Duration = std::time::Duration::from_millis(200);

const CLOAK_LIMIT: std::time::Duration = std::time::Duration::from_secs(3);

/// A rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Area {
    pub fn work_area(m: &Monitor) -> Area {
        let r = m.work_area();
        Area {
            x: f64::from(r.position.x),
            y: f64::from(r.position.y),
            w: f64::from(r.size.width),
            h: f64::from(r.size.height),
        }
    }
}

/// The monitor under `point`, else the primary one, else any.
pub fn monitor_at(app: &AppHandle, point: Option<PhysicalPosition<f64>>) -> Option<Monitor> {
    point
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten())
        .or_else(|| app.available_monitors().ok()?.into_iter().next())
}

/// Builder for a window declared in tauri.conf.json with `"create": false`.
pub fn builder<'a>(
    app: &'a AppHandle,
    label: &str,
) -> Result<WebviewWindowBuilder<'a, Wry, AppHandle>, String> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == label)
        .ok_or_else(|| format!("no window \"{label}\" in tauri.conf.json"))?;
    WebviewWindowBuilder::from_config(app, config).map_err(|e| e.to_string())
}

/// Focuses the main window, creating it first if needed (it is destroyed on close to free the webview).
pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(MAIN_WINDOW) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let size = super::main_size::opening(app);
    let built = builder(app, MAIN_WINDOW).and_then(|b| {
        b.inner_size(size.width, size.height)
            .maximized(size.maximized)
            .visible(false)
            .on_page_load(|w, load| {
                if load.event() == PageLoadEvent::Finished {
                    set_cloaked(&w, false);
                }
            })
            .build()
            .map_err(|e| e.to_string())
    });
    let window = match built {
        Ok(w) => w,
        Err(e) => return log::error!("could not open main window: {e}"),
    };
    // Shown right away, a maximized window appears small and empty first and then jumps.
    set_cloaked(&window, true);
    let _ = window.show();
    let _ = window.set_focus();
    // If the page never reports that it has loaded, the window must still appear.
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(CLOAK_LIMIT).await;
        set_cloaked(&window, false);
    });
}

/// Sends an event to every UI window that currently exists (not to a paused quick panel: that could
/// wake its webview).
pub fn emit_ui<S: Serialize + Clone>(app: &AppHandle, event: &str, payload: S) {
    for label in UI_WINDOWS {
        if label == FLYOUT_WINDOW && super::flyout::paused() {
            continue;
        }
        let _ = app.emit_to(label, event, payload.clone());
    }
}

/// Flyout and overlay are destroyed on focus loss.
pub fn on_popup_event(window: &Window, event: &WindowEvent) {
    let label = window.label();
    if label != FLYOUT_WINDOW && label != OVERLAY_WINDOW {
        return;
    }
    let mut armed = lock(&ARMED);
    match event {
        WindowEvent::Focused(true) if !armed.iter().any(|l| l == label) => {
            armed.push(label.to_string());
        }
        WindowEvent::Focused(false) if armed.iter().any(|l| l == label) => {
            let window = window.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(BLUR_GRACE).await;
                if window.is_focused().unwrap_or(false) {
                    return;
                }
                super::flyout::note_blur(window.label());
                dismiss(window.app_handle(), window.label());
            });
        }
        WindowEvent::Destroyed => armed.retain(|l| l != label),
        _ => {}
    }
}

/// Closes a popup: the quick panel is only hidden when it is kept loaded, anything else is
/// destroyed (frees its webview).
pub fn dismiss(app: &AppHandle, label: &str) {
    lock(&ARMED).retain(|l| l != label);
    let Some(w) = app.get_webview_window(label) else {
        return;
    };
    if label == FLYOUT_WINDOW && super::flyout::keep_loaded(app) {
        let _ = w.hide();
        super::flyout::pause_later(app);
    } else {
        let _ = w.destroy();
    }
}

/// Escape or an action in a popup: close the calling window.
#[tauri::command]
pub fn close_popup(window: WebviewWindow) {
    if window.label() == MAIN_WINDOW {
        return;
    }
    // Destroying a webview inside its own IPC call crashes WebView2: hide now, destroy after the call returned.
    let _ = window.hide();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        dismiss(window.app_handle(), window.label());
    });
}

/// "Open window" in the flyout: main window up, flyout gone.
#[tauri::command]
pub fn open_main_window(app: AppHandle, window: WebviewWindow) {
    // Creating a window inside a sync IPC call leaves it blank and frozen on Windows.
    tauri::async_runtime::spawn_blocking(move || show_main(&app));
    close_popup(window);
}
