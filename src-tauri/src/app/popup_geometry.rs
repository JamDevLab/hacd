//! Optional move and resize of the quick panel and dashboard: placement rules, remembering
//! position and size, and the settings commands for them.

use super::settings::{PopupStyle, Settings};
use super::util::lock;
use super::windows::{Area, FLYOUT_WINDOW};
use super::{AppState, dashboard};
use serde::Serialize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, State, Window, WindowEvent};

const SAVE_DELAY: Duration = Duration::from_millis(600);
/// Window systems report moves and resizes while a popup opens; those are not the user's.
const SETTLE: Duration = Duration::from_millis(1000);
/// How far below the top edge a saved window must still be on a monitor (grab area of the title).
const GRAB: f64 = 20.0;
const MIN_SIZE: (u32, u32) = (280, 240);
const MAX_SIZE: u32 = 4000;

static GEN: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static OPENED: Mutex<[Option<Instant>; 2]> = Mutex::new([None; 2]);

#[derive(Clone, Copy, PartialEq)]
enum Popup {
    Flyout,
    Dashboard,
}

impl Popup {
    fn from_label(label: &str) -> Option<Self> {
        match label {
            FLYOUT_WINDOW => Some(Self::Flyout),
            dashboard::LABEL => Some(Self::Dashboard),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Flyout => FLYOUT_WINDOW,
            Self::Dashboard => dashboard::LABEL,
        }
    }

    fn style(self, s: &mut Settings) -> &mut PopupStyle {
        match self {
            Self::Flyout => &mut s.flyout_style,
            Self::Dashboard => &mut s.dashboard_style,
        }
    }
}

/// Where to put a window of `size`: the saved top-left if its title area is on a monitor
/// (then clamped fully into that monitor's `areas` entry), else `anchored`.
pub fn pick_position(
    saved: Option<(f64, f64)>,
    size: (f64, f64),
    areas: &[Area],
    anchored: (f64, f64),
) -> (f64, f64) {
    let Some((x, y)) = saved else { return anchored };
    let probe = (x + size.0 / 2.0, y + GRAB.min(size.1));
    let Some(a) = areas
        .iter()
        .find(|a| probe.0 >= a.x && probe.0 < a.x + a.w && probe.1 >= a.y && probe.1 < a.y + a.h)
    else {
        return anchored;
    };
    (
        x.min(a.x + a.w - size.0).max(a.x),
        y.min(a.y + a.h - size.1).max(a.y),
    )
}

/// The remembered position of the popup `label`, only while it is movable.
pub fn saved_position(app: &AppHandle, label: &str) -> Option<(f64, f64)> {
    let popup = Popup::from_label(label)?;
    let state = app.state::<AppState>();
    let mut s = lock(&state.settings);
    let st = popup.style(&mut s);
    st.pos
        .filter(|_| st.movable)
        .map(|(x, y)| (f64::from(x), f64::from(y)))
}

pub fn style_of(app: &AppHandle, label: &str) -> PopupStyle {
    let state = app.state::<AppState>();
    let mut s = lock(&state.settings);
    Popup::from_label(label).map_or_else(PopupStyle::default, |p| p.style(&mut s).clone())
}

pub fn note_opened(label: &str) {
    if let Some(p) = Popup::from_label(label) {
        lock(&OPENED)[p as usize] = Some(Instant::now());
    }
}

/// Moves and resizes of a movable or resizable popup are saved shortly after the last one.
pub fn on_event(window: &Window, event: &WindowEvent) {
    let Some(popup) = Popup::from_label(window.label()) else {
        return;
    };
    if !matches!(event, WindowEvent::Moved(_) | WindowEvent::Resized(_))
        || lock(&OPENED)[popup as usize].is_none_or(|t| t.elapsed() < SETTLE)
    {
        return;
    }
    let app = window.app_handle().clone();
    let generation = GEN[popup as usize].fetch_add(1, Ordering::SeqCst) + 1;
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(SAVE_DELAY).await;
        if GEN[popup as usize].load(Ordering::SeqCst) == generation {
            save(&app, popup);
        }
    });
}

fn clamped(w: u32, h: u32) -> (u32, u32) {
    (w.clamp(MIN_SIZE.0, MAX_SIZE), h.clamp(MIN_SIZE.1, MAX_SIZE))
}

/// The light panel reports its size itself (logical pixels).
pub fn save_light_size(app: &AppHandle, w: u32, h: u32) {
    let state = app.state::<AppState>();
    let mut s = lock(&state.settings);
    if !s.flyout_style.resizable {
        return;
    }
    s.flyout_style.size = Some(clamped(w, h));
    if let Err(e) = s.save(&state.settings_path) {
        log::warn!("could not save popup geometry: {e}");
    }
}

fn save(app: &AppHandle, popup: Popup) {
    let Some(w) = app.get_webview_window(popup.label()) else {
        return;
    };
    // Hidden or minimized windows report no useful geometry.
    if !w.is_visible().unwrap_or(false) || w.is_minimized().unwrap_or(false) {
        return;
    }
    let state = app.state::<AppState>();
    let mut s = lock(&state.settings);
    let st = popup.style(&mut s);
    let before = st.clone();
    if st.movable
        && let Ok(p) = w.outer_position()
    {
        st.pos = Some((p.x, p.y));
    }
    // The dashboard saves its own size (`dashboard_size`).
    if popup == Popup::Flyout
        && st.resizable
        && let (Ok(size), Ok(scale)) = (w.inner_size(), w.scale_factor())
    {
        let l = size.to_logical::<f64>(scale);
        st.size = Some(clamped(l.width.round() as u32, l.height.round() as u32));
    }
    if *st != before
        && let Err(e) = s.save(&state.settings_path)
    {
        log::warn!("could not save popup geometry: {e}");
    }
}

#[derive(Serialize)]
pub struct PopupStyles {
    flyout: PopupStyle,
    dashboard: PopupStyle,
}

#[tauri::command]
pub fn get_popup_styles(state: State<'_, AppState>) -> PopupStyles {
    let s = lock(&state.settings);
    PopupStyles {
        flyout: s.flyout_style.clone(),
        dashboard: s.dashboard_style.clone(),
    }
}

/// `popup` is the window label (`flyout` or `dashboard`). Applies to an open window right away.
#[tauri::command]
pub fn set_popup_style(
    window: tauri::WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    popup: String,
    movable: bool,
    resizable: bool,
) -> Result<(), String> {
    super::util::require_main(&window)?;
    let p = Popup::from_label(&popup).ok_or("unknown window")?;
    {
        let mut s = lock(&state.settings);
        let st = p.style(&mut s);
        st.movable = movable;
        st.resizable = resizable;
        s.save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
    }
    if let Some(w) = app.get_webview_window(p.label()) {
        let _ = w.set_resizable(resizable);
        if p == Popup::Dashboard {
            let _ = w.set_decorations(movable);
        }
    }
    Ok(())
}

/// Forgets the saved position and size; an open window is closed so it reopens at the default.
#[tauri::command]
pub fn reset_popup_geometry(
    window: tauri::WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    popup: String,
) -> Result<(), String> {
    super::util::require_main(&window)?;
    let p = Popup::from_label(&popup).ok_or("unknown window")?;
    {
        let mut s = lock(&state.settings);
        let st = p.style(&mut s);
        st.pos = None;
        st.size = None;
        if p == Popup::Dashboard {
            s.dashboard_size = None;
        }
        s.save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
    }
    if let Some(w) = app.get_webview_window(p.label()) {
        let _ = w.destroy();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MON: Area = Area {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1040.0,
    };
    const SIZE: (f64, f64) = (400.0, 560.0);
    const ANCHORED: (f64, f64) = (1.0, 2.0);

    #[test]
    fn no_saved_position_uses_the_anchored_one() {
        assert_eq!(pick_position(None, SIZE, &[MON], ANCHORED), ANCHORED);
    }

    #[test]
    fn saved_position_on_a_monitor_is_kept() {
        let got = pick_position(Some((100.0, 50.0)), SIZE, &[MON], ANCHORED);
        assert_eq!(got, (100.0, 50.0));
    }

    #[test]
    fn saved_position_is_clamped_into_its_monitor() {
        let got = pick_position(Some((1600.0, 900.0)), SIZE, &[MON], ANCHORED);
        assert_eq!(got, (1920.0 - 400.0, 1040.0 - 560.0));
        let got = pick_position(Some((-150.0, 10.0)), SIZE, &[MON], ANCHORED);
        assert_eq!(got, (0.0, 10.0));
    }

    #[test]
    fn saved_position_on_a_removed_monitor_falls_back() {
        let got = pick_position(Some((-1500.0, 100.0)), SIZE, &[MON], ANCHORED);
        assert_eq!(got, ANCHORED);
        assert_eq!(
            pick_position(Some((0.0, 0.0)), SIZE, &[], ANCHORED),
            ANCHORED
        );
    }

    #[test]
    fn second_monitor_with_negative_origin_works() {
        let left = Area { x: -1920.0, ..MON };
        let got = pick_position(Some((-1800.0, 100.0)), SIZE, &[left, MON], ANCHORED);
        assert_eq!(got, (-1800.0, 100.0));
    }
}
