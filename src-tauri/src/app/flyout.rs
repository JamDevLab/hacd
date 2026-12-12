//! Quick panel at the tray icon: created on tray click, destroyed on focus loss (see `windows`).

use super::popup_geometry::{note_opened, pick_position, saved_position, style_of};
use super::util::lock;
use super::windows::{Area, FLYOUT_WINDOW, builder, monitor_at};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, PhysicalPosition, Rect, WebviewWindow};

const GAP: f64 = 8.0;
/// A tray click first blurs (and so closes) the flyout; that same click must not reopen it.
const REOPEN_GUARD: Duration = Duration::from_millis(400);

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
    app.get_webview_window(FLYOUT_WINDOW).is_some()
        || lock(&LAST_BLUR).is_some_and(|t| t.elapsed() < REOPEN_GUARD)
}

pub fn close(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(FLYOUT_WINDOW) {
        let _ = w.destroy();
    }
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
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || toggle(&app, click));
}

fn toggle(app: &AppHandle, click: Option<(PhysicalPosition<f64>, Rect)>) {
    let _serialized = lock(&TOGGLE);
    if let Some(w) = app.get_webview_window(FLYOUT_WINDOW) {
        let _ = w.destroy();
        return;
    }
    let just_closed = lock(&LAST_BLUR).is_some_and(|t| t.elapsed() < REOPEN_GUARD);
    if click.is_some() && just_closed {
        return;
    }
    if let Err(e) = open(app, click) {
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

fn open(app: &AppHandle, click: Option<(PhysicalPosition<f64>, Rect)>) -> Result<(), String> {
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
    let window = b.build().map_err(|e| e.to_string())?;
    position(app, &window, click)?;
    window.show().map_err(|e| e.to_string())?;
    note_opened(FLYOUT_WINDOW);
    let _ = window.set_focus();
    Ok(())
}

/// New top edge and height (physical px) when the panel shrinks or grows to its content: capped
/// to the work area, the edge nearest the screen border stays put (a panel above a bottom taskbar
/// keeps its bottom edge).
fn fit(y: f64, old_h: f64, want_h: f64, work: Area) -> (f64, f64) {
    let h = want_h.clamp(1.0, work.h);
    let lower = y + old_h / 2.0 > work.y + work.h / 2.0;
    let top = if lower { y + old_h - h } else { y };
    (top.clamp(work.y, work.y + work.h - h), h)
}

/// The panel page reports its content height (CSS px); the window follows unless the user
/// made it resizable.
#[tauri::command]
pub fn flyout_fit(app: AppHandle, height: f64) -> Result<(), String> {
    let window = app
        .get_webview_window(FLYOUT_WINDOW)
        .ok_or("no quick panel")?;
    if lock(&app.state::<super::AppState>().settings)
        .flyout_style
        .resizable
        || height < 1.0
    {
        return Ok(());
    }
    let scale = window.scale_factor().map_err(|e| e.to_string())?;
    // `set_size` sets the inner size: work with inner sizes only, or a window frame
    // would be added on every call and the window would creep.
    let inner = window.inner_size().map_err(|e| e.to_string())?;
    let pos = window.outer_position().map_err(|e| e.to_string())?;
    let at = PhysicalPosition::new(f64::from(pos.x), f64::from(pos.y));
    let monitor = monitor_at(&app, Some(at)).ok_or("no monitor")?;
    let want = (height * scale).ceil();
    if (want - f64::from(inner.height)).abs() < 2.0 {
        return Ok(());
    }
    let (top, h) = fit(
        at.y,
        f64::from(inner.height),
        want,
        Area::work_area(&monitor),
    );
    window
        .set_size(tauri::PhysicalSize::new(inner.width, h as u32))
        .map_err(|e| e.to_string())?;
    if top as i32 != pos.y {
        window
            .set_position(PhysicalPosition::new(pos.x, top as i32))
            .map_err(|e| e.to_string())?;
    }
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

    #[test]
    fn fit_keeps_the_edge_next_to_the_screen_border() {
        // Panel above a bottom taskbar: bottom edge (y + h = 1000) stays.
        assert_eq!(fit(440.0, 560.0, 300.0, WORK), (700.0, 300.0));
        // Panel below a top bar: top edge stays.
        assert_eq!(fit(40.0, 560.0, 300.0, WORK), (40.0, 300.0));
        // Never taller than the work area.
        assert_eq!(fit(0.0, 560.0, 5000.0, WORK).1, WORK.h);
    }
}
