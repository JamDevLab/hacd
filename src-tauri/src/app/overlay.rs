//! Overlay window (entity search or Assist): created on its global hotkey, destroyed on Escape, focus loss or an action.

use super::util::lock;
use super::windows::{Area, OVERLAY_WINDOW, builder, monitor_at};
use std::sync::Mutex;
use tauri::{AppHandle, Manager, PhysicalPosition};

/// Serializes `toggle`, so a double press cannot build the window twice.
static TOGGLE: Mutex<()> = Mutex::new(());

/// What the overlay window shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Search,
    Assist,
    /// Assist, listening from the start.
    Voice,
}

/// Hotkey handler: runs off the main thread (creating a window there can deadlock on Windows).
pub fn open_async(app: &AppHandle, mode: Mode) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(e) = toggle(&app, mode) {
            log::error!("could not open overlay: {e}");
        }
    });
}

/// Not on the main thread, see `open_async`.
pub fn toggle(app: &AppHandle, mode: Mode) -> Result<(), String> {
    let _serialized = lock(&TOGGLE);
    if let Some(w) = app.get_webview_window(OVERLAY_WINDOW) {
        let _ = w.destroy();
        return Ok(());
    }
    let window = builder(app, OVERLAY_WINDOW)?
        .initialization_script(format!(
            "window.__HACD_ASSIST = {}; window.__HACD_VOICE = {};",
            mode != Mode::Search,
            mode == Mode::Voice
        ))
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;
    let cursor = app.cursor_position().ok();
    if let Some(monitor) = monitor_at(app, cursor) {
        let size = window.outer_size().map_err(|e| e.to_string())?;
        let (x, y) = center(
            (f64::from(size.width), f64::from(size.height)),
            Area::work_area(&monitor),
        );
        let _ = window.set_position(PhysicalPosition::new(x, y));
    }
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}

fn center(size: (f64, f64), work: Area) -> (f64, f64) {
    (
        work.x + (work.w - size.0) / 2.0,
        work.y + (work.h - size.1) / 2.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centers_on_monitor_with_offset_origin() {
        let work = Area {
            x: 1920.0,
            y: 0.0,
            w: 1920.0,
            h: 1040.0,
        };
        assert_eq!(center((640.0, 420.0), work), (1920.0 + 640.0, 310.0));
    }
}
