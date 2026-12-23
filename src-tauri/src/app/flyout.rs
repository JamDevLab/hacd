//! Quick panel at the tray icon: created on tray click, destroyed on focus loss (see `windows`),
//! or only hidden when `flyout_keep_loaded` is on (opens at once; the web view stays in memory, but
//! is paused after a while).

use super::AppState;
use super::popup_geometry::{note_opened, pick_position, saved_position, style_of};
use super::util::{lock, require_main};
use super::windows::{Area, FLYOUT_WINDOW, builder, dismiss, monitor_at};
use crate::os;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, Rect, State, WebviewWindow};

pub const GAP: f64 = 8.0;
/// A tray click first blurs (and so closes) the flyout; that same click must not reopen it.
const REOPEN_GUARD: Duration = Duration::from_millis(400);

/// Hidden this long, the kept panel is paused. Leaves time for the first load and for the action
/// that closed it.
const PAUSE_AFTER: Duration = Duration::from_secs(10);

/// The kept panel is suspended and gets no events; it loads everything again when shown.
static PAUSED: AtomicBool = AtomicBool::new(false);
static LAST_BLUR: Mutex<Option<Instant>> = Mutex::new(None);
/// Serializes `toggle`, so a double click cannot build the window twice.
static TOGGLE: Mutex<()> = Mutex::new(());

pub fn note_blur(label: &str) {
    if label == FLYOUT_WINDOW {
        *lock(&LAST_BLUR) = Some(Instant::now());
    }
}

/// True while the panel is open, or a blur closed it an instant ago (the tray click that
/// reached us is what blurred it).
pub fn was_open(app: &AppHandle) -> bool {
    if light(app) && super::light_panel::was_open() {
        return true;
    }
    app.get_webview_window(FLYOUT_WINDOW)
        .is_some_and(|w| w.is_visible().unwrap_or(false))
        || lock(&LAST_BLUR).is_some_and(|t| t.elapsed() < REOPEN_GUARD)
}

pub fn close(app: &AppHandle) {
    super::light_panel::close();
    dismiss(app, FLYOUT_WINDOW);
}

pub fn paused() -> bool {
    PAUSED.load(Ordering::SeqCst)
}

/// Pauses the panel if it is still hidden after `PAUSE_AFTER`.
pub fn pause_later(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(PAUSE_AFTER).await;
        let _ = tauri::async_runtime::spawn_blocking(move || {
            let _serialized = lock(&TOGGLE);
            if let Some(w) = app.get_webview_window(FLYOUT_WINDOW)
                && !w.is_visible().unwrap_or(true)
                && !PAUSED.swap(true, Ordering::SeqCst)
            {
                os::webview::set_paused(&w, true);
            }
        })
        .await;
    });
}

pub fn keep_loaded(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    let s = lock(&state.settings);
    s.flyout_keep_loaded && s.flyout_enabled && !s.flyout_light
}

fn light(app: &AppHandle) -> bool {
    lock(&app.state::<AppState>().settings).flyout_light
}

fn enabled(app: &AppHandle) -> bool {
    lock(&app.state::<AppState>().settings).flyout_enabled
}

/// Builds the hidden panel in the background when it is kept loaded.
pub fn prewarm(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _serialized = lock(&TOGGLE);
        if keep_loaded(&app) && app.get_webview_window(FLYOUT_WINDOW).is_none() {
            match build(&app) {
                Ok(_) => pause_later(&app),
                Err(e) => log::warn!("could not preload quick panel: {e}"),
            }
        }
    });
}

/// Drops a hidden panel so the next one is built fresh (new language, new size).
pub fn reload(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(FLYOUT_WINDOW)
        && !w.is_visible().unwrap_or(false)
    {
        let _ = w.destroy();
    }
    prewarm(app);
}

/// For the panel in use, web view or light.
#[tauri::command]
pub fn set_flyout_keep_loaded(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    keep: bool,
) -> Result<(), String> {
    require_main(&window)?;
    {
        let mut s = lock(&state.settings);
        let light = s.flyout_light;
        if light {
            s.flyout_light_keep_loaded = keep;
        } else {
            s.flyout_keep_loaded = keep;
        }
        s.save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
        if light {
            super::light_panel::unload();
            return Ok(());
        }
    }
    if keep {
        prewarm(&app);
    } else if let Some(w) = app.get_webview_window(FLYOUT_WINDOW)
        && !w.is_visible().unwrap_or(false)
    {
        let _ = w.destroy();
    }
    Ok(())
}

/// Uses the light native panel instead of the web view one (only when its program is installed).
#[tauri::command]
pub fn set_flyout_light(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    on: bool,
) -> Result<(), String> {
    require_main(&window)?;
    if on && !super::light_panel::available() {
        return Err("hacd-light-panel was not found next to the app".into());
    }
    {
        let mut s = lock(&state.settings);
        s.flyout_light = on;
        s.save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
    }
    if on {
        if let Some(w) = app.get_webview_window(FLYOUT_WINDOW) {
            let _ = w.destroy();
        }
    } else {
        super::light_panel::unload();
        prewarm(&app);
    }
    Ok(())
}

/// Switches the quick panel off (window destroyed, tray opens the settings) or on again.
#[tauri::command]
pub fn set_flyout_enabled(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    on: bool,
) -> Result<(), String> {
    require_main(&window)?;
    {
        let mut s = lock(&state.settings);
        s.flyout_enabled = on;
        s.save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
    }
    if on {
        prewarm(&app);
        return Ok(());
    }
    super::light_panel::unload();
    if let Some(w) = app.get_webview_window(FLYOUT_WINDOW) {
        let _ = w.destroy();
    }
    Ok(())
}

/// Top-left corner for a window of `size` inside `work`: next to the tray icon `anchor` (above it
/// when the icon sits in the lower half, e.g. a bottom taskbar), always clamped into `work`.
/// Without an anchor: bottom right.
pub fn place(anchor: Option<Area>, size: (f64, f64), work: Area) -> (f64, f64) {
    let (w, h) = size;
    let (x, y) = match anchor {
        None => (work.x + work.w - w - GAP, work.y + work.h - h - GAP),
        Some(a) => {
            let below = a.y + a.h / 2.0 < work.y + work.h / 2.0;
            let y = if below {
                a.y + a.h + GAP
            } else {
                a.y - h - GAP
            };
            (a.x + a.w / 2.0 - w / 2.0, y)
        }
    };
    (
        x.min(work.x + work.w - w).max(work.x),
        y.min(work.y + work.h - h).max(work.y),
    )
}

/// Tray click (`Some`) or menu entry (`None`). Runs off the main thread: creating a window
/// from there can deadlock on Windows.
pub fn toggle_async(app: &AppHandle, click: Option<(PhysicalPosition<f64>, Rect)>) {
    if !enabled(app) {
        return super::windows::show_main(app);
    }
    if light(app) {
        if super::light_panel::toggle(app, click) {
            return;
        }
        log::warn!("light panel not available, using the web panel");
    }
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || toggle(&app, click));
}

pub fn toggle(app: &AppHandle, click: Option<(PhysicalPosition<f64>, Rect)>) {
    let _serialized = lock(&TOGGLE);
    let existing = app.get_webview_window(FLYOUT_WINDOW);
    if existing
        .as_ref()
        .is_some_and(|w| w.is_visible().unwrap_or(false))
    {
        return close(app);
    }
    let just_closed = lock(&LAST_BLUR).is_some_and(|t| t.elapsed() < REOPEN_GUARD);
    if click.is_some() && just_closed {
        return;
    }
    let opened = match existing {
        Some(w) => reveal(app, &w, click),
        None => build(app).and_then(|w| reveal(app, &w, click)),
    };
    if let Err(e) = opened {
        log::error!("could not open quick panel: {e}");
    }
}

/// Moves `window` to its remembered position (when movable), else next to the tray icon
/// (`click`), or bottom right without one.
pub fn position(
    app: &AppHandle,
    window: &WebviewWindow,
    click: Option<(PhysicalPosition<f64>, Rect)>,
) -> Result<(), String> {
    if let Some(monitor) = monitor_at(app, click.as_ref().map(|(p, _)| *p)) {
        let scale = monitor.scale_factor();
        let anchor = click.map(|(_, r)| {
            let (p, s) = (
                r.position.to_physical::<f64>(scale),
                r.size.to_physical::<f64>(scale),
            );
            Area {
                x: p.x,
                y: p.y,
                w: s.width,
                h: s.height,
            }
        });
        let size = window.outer_size().map_err(|e| e.to_string())?;
        let size = (f64::from(size.width), f64::from(size.height));
        let anchored = place(anchor, size, Area::work_area(&monitor));
        let areas: Vec<Area> = app
            .available_monitors()
            .unwrap_or_default()
            .iter()
            .map(Area::work_area)
            .collect();
        let saved = saved_position(app, window.label());
        let (x, y) = pick_position(saved, size, &areas, anchored);
        let _ = window.set_position(PhysicalPosition::new(x, y));
    }
    Ok(())
}

/// The hidden window, ready to be shown.
fn build(app: &AppHandle) -> Result<WebviewWindow, String> {
    let style = style_of(app, FLYOUT_WINDOW);
    let mut b = builder(app, FLYOUT_WINDOW)?
        .visible(false)
        .resizable(style.resizable);
    if style.resizable {
        b = b.min_inner_size(280.0, 240.0);
        if let Some((w, h)) = style.size {
            b = b.inner_size(f64::from(w), f64::from(h));
        }
    }
    PAUSED.store(false, Ordering::SeqCst);
    b.build().map_err(|e| e.to_string())
}

fn reveal(
    app: &AppHandle,
    window: &WebviewWindow,
    click: Option<(PhysicalPosition<f64>, Rect)>,
) -> Result<(), String> {
    position(app, window, click)?;
    if PAUSED.swap(false, Ordering::SeqCst) {
        os::webview::set_paused(window, false);
    }
    window.show().map_err(|e| e.to_string())?;
    note_opened(FLYOUT_WINDOW);
    let _ = window.set_focus();
    // A kept panel may show old data: the page loads it again.
    let _ = app.emit_to(FLYOUT_WINDOW, "flyout-shown", ());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Area = Area {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1040.0,
    };
    const SIZE: (f64, f64) = (400.0, 560.0);

    fn icon(x: f64, y: f64) -> Option<Area> {
        Some(Area {
            x,
            y,
            w: 24.0,
            h: 40.0,
        })
    }

    #[test]
    fn bottom_taskbar_puts_panel_above_icon_centered() {
        // Icon in the taskbar below the work area.
        let (x, y) = place(icon(1000.0, 1040.0), SIZE, WORK);
        assert_eq!((x, y), (1012.0 - 200.0, 1040.0 - 560.0 - GAP));
    }

    #[test]
    fn top_taskbar_puts_panel_below_icon() {
        let work = Area {
            y: 40.0,
            h: 1040.0,
            ..WORK
        };
        let (_, y) = place(icon(1000.0, 0.0), SIZE, work);
        assert_eq!(y, 40.0 + GAP);
    }

    #[test]
    fn panel_is_clamped_into_the_work_area() {
        let (x, _) = place(icon(1900.0, 1040.0), SIZE, WORK);
        assert_eq!(x, 1920.0 - 400.0);
        let (x, _) = place(icon(0.0, 1040.0), SIZE, WORK);
        assert_eq!(x, 0.0);
        // Secondary monitor with a negative origin.
        let left = Area { x: -1920.0, ..WORK };
        let (x, y) = place(icon(-1900.0, 1040.0), SIZE, left);
        assert!(x >= -1920.0 && y >= 0.0);
    }

    #[test]
    fn without_anchor_goes_bottom_right() {
        assert_eq!(
            place(None, SIZE, WORK),
            (1920.0 - 400.0 - GAP, 1040.0 - 560.0 - GAP)
        );
    }
}
