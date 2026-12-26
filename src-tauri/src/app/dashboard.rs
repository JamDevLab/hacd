//! Dashboard window: the HA web UI in a tray popup. Created on first open, afterwards only
//! hidden (keeps the login, reopens fast) and paused; destroyed after `HIDDEN_LIFETIME`
//! unless `dashboard_keep_loaded` is on.
//! It loads a remote page, so it has no capabilities (no IPC) and may only navigate on the
//! HA origin; every other web link opens in the system browser.

use super::util::lock;
use super::{AppState, flyout, popup_geometry};
use crate::actions::Action;
use crate::ha::dashboard::{self as rules, DEFAULT_SIZE, Nav, clamp_size};
use crate::ha::guard;
use crate::os;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tauri::webview::NewWindowResponse;
use tauri::{
    AppHandle, Manager, PhysicalPosition, Rect, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, Window, WindowEvent,
};
use url::Url;

pub const LABEL: &str = "dashboard";
/// Hidden this long: destroy the window to free all of its RAM.
const HIDDEN_LIFETIME: Duration = Duration::from_secs(30 * 60);
/// Same idea as the popups in `windows`: ignore short blurs while the window opens.
const BLUR_GRACE: Duration = Duration::from_millis(200);
/// The tray click that blurred (and hid) the window must not reopen it.
const REOPEN_GUARD: Duration = Duration::from_millis(400);
const SAVE_DELAY: Duration = Duration::from_secs(1);

/// Has had focus since it was shown; only then does a blur hide it.
static ARMED: AtomicBool = AtomicBool::new(false);
static HIDE_GEN: AtomicU64 = AtomicU64::new(0);
static RESIZE_GEN: AtomicU64 = AtomicU64::new(0);
static LAST_BLUR: Mutex<Option<Instant>> = Mutex::new(None);
/// Serializes `toggle`, so a double click cannot build the window twice.
static TOGGLE: Mutex<()> = Mutex::new(());

type Click = Option<(PhysicalPosition<f64>, Rect)>;

#[derive(Serialize, Deserialize)]
pub struct DashboardConfig {
    enabled: bool,
    url: String,
    hide_on_blur: bool,
    width: u32,
    height: u32,
}

#[tauri::command]
pub fn get_dashboard_config(state: State<'_, AppState>) -> DashboardConfig {
    let s = lock(&state.settings);
    let size = clamp_size(s.dashboard_size.unwrap_or(DEFAULT_SIZE));
    DashboardConfig {
        enabled: s.dashboard_enabled,
        url: s.dashboard_url.clone(),
        hide_on_blur: s.dashboard_hide_on_blur,
        width: size.0,
        height: size.1,
    }
}

/// The error is a code from `ha::dashboard::DashboardError`, translated by the UI.
#[tauri::command]
pub fn set_dashboard_config(
    window: tauri::WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    config: DashboardConfig,
) -> Result<(), String> {
    super::util::require_main(&window)?;
    let url = config.url.trim().to_string();
    let size = clamp_size((config.width, config.height));
    let url_changed = {
        let mut s = lock(&state.settings);
        if config.enabled || !url.is_empty() {
            rules::resolve(&s.ha_url, &url).map_err(|e| e.code().to_string())?;
        }
        let changed = s.dashboard_url != url;
        s.dashboard_enabled = config.enabled;
        s.dashboard_url = url;
        s.dashboard_hide_on_blur = config.hide_on_blur;
        s.dashboard_size = Some(size);
        s.save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
        changed
    };
    state.tray.enable_dashboard(config.enabled);
    if (!config.enabled || url_changed)
        && let Some(w) = app.get_webview_window(LABEL)
    {
        let _ = w.destroy();
    } else if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.set_size(tauri::LogicalSize::new(size.0, size.1));
    }
    Ok(())
}

/// Flyout button: show the dashboard, then close the calling flyout.
#[tauri::command]
pub fn open_dashboard(app: AppHandle, window: WebviewWindow) {
    toggle_async(&app, None);
    super::windows::close_popup(window);
}

/// Tray click (`Some`) or menu entry (`None`). Off the main thread: creating a window from
/// there can deadlock on Windows.
pub fn toggle_async(app: &AppHandle, click: Click) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || toggle(&app, click));
}

fn toggle(app: &AppHandle, click: Click) {
    let _serialized = lock(&TOGGLE);
    let enabled = lock(&app.state::<AppState>().settings).dashboard_enabled;
    if !enabled {
        return;
    }
    let existing = app.get_webview_window(LABEL);
    if existing
        .as_ref()
        .is_some_and(|w| w.is_visible().unwrap_or(false))
    {
        return hide(&existing.unwrap());
    }
    let just_blurred = lock(&LAST_BLUR).is_some_and(|t| t.elapsed() < REOPEN_GUARD);
    if click.is_some() && just_blurred {
        return;
    }
    // The Wi-Fi name read last can be from before standby, so it is read again before a page loads.
    let url = page_url(app).and_then(|url| {
        tauri::async_runtime::block_on(guard::check(&url)).map_err(|e| e.to_string())?;
        Ok(url)
    });
    let url = match url {
        Ok(url) => url,
        Err(e) => {
            discard(app);
            log::warn!("could not open dashboard: {e}");
            return super::notifications::show_notice(app, format!("Dashboard: {e}"));
        }
    };
    match existing {
        Some(w) => {
            // Loaded from the other address of HA: load it from the one in use.
            if let Ok(now) = w.url()
                && now.origin() != url.origin()
            {
                let _ = w.navigate(url);
            }
            show(&w);
        }
        None => {
            if let Err(e) = create(app, url, click) {
                log::error!("could not open dashboard: {e}");
            }
        }
    }
}

fn discard(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.destroy();
    }
}

/// Closes a page that must not be used on this Wi-Fi: it signs in again by itself, even while the
/// app already uses the other address.
pub async fn leave_foreign_wifi(app: &AppHandle) {
    let loaded = app.get_webview_window(LABEL).and_then(|w| w.url().ok());
    if let Some(url) = loaded
        && guard::check(&url).await.is_err()
    {
        discard(app);
    }
}

/// The page to show, on the address of HA that is in use.
fn page_url(app: &AppHandle) -> Result<Url, String> {
    let state = app.state::<AppState>();
    let active = super::second_address::active_url(&state);
    let s = lock(&state.settings);
    let active = active.as_ref().unwrap_or(&s.ha_url);
    let url = rules::resolve(active, &s.dashboard_url).map_err(|e| e.to_string())?;
    let url = rules::on_active(url, &s.ha_url, active);
    drop(s);
    if guard::was_foreign(&url) {
        return Err(crate::ha::HaError::ForeignWifi.to_string());
    }
    Ok(url)
}

fn create(app: &AppHandle, url: Url, click: Click) -> Result<(), String> {
    let size = lock(&app.state::<AppState>().settings).dashboard_size;
    let size = clamp_size(size.unwrap_or(DEFAULT_SIZE));
    let style = popup_geometry::style_of(app, LABEL);
    let handle = app.clone();
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::External(url))
        .title("HA Companion Desktop – Dashboard")
        .inner_size(f64::from(size.0), f64::from(size.1))
        .min_inner_size(320.0, 240.0)
        .decorations(style.movable)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(style.resizable)
        .shadow(true)
        .devtools(false)
        .visible(false)
        .on_navigation(move |url| {
            // Asked every time: the address in use can change while the window lives.
            let Ok(page) = page_url(&handle) else {
                return false;
            };
            match rules::classify(&page.origin(), url) {
                Nav::Allow => true,
                Nav::External => {
                    open_in_browser(url);
                    false
                }
                Nav::Block => false,
            }
        })
        .on_new_window(|url, _| {
            if rules::is_web(&url) {
                open_in_browser(&url);
            }
            NewWindowResponse::Deny
        })
        .build()
        .map_err(|e| e.to_string())?;
    flyout::position(app, &window, click)?;
    show(&window);
    Ok(())
}

/// An embedded page can ask for this without a click, so it gets one tab per second.
fn open_in_browser(url: &Url) {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let now = Instant::now();
    let last = lock(&LAST).replace(now);
    if last.is_some_and(|t| now.duration_since(t) < Duration::from_secs(1)) {
        return;
    }
    // Same validated path as the `command_open_url` command: fixed program, no shell.
    if let Err(e) = os::command::execute(&Action::OpenUrl(url.to_string())) {
        log::warn!("could not open link in the browser: {e}");
    }
}

fn show(window: &WebviewWindow) {
    HIDE_GEN.fetch_add(1, Ordering::SeqCst); // cancels the pending destroy timer
    os::webview::set_paused(window, false);
    let _ = window.show();
    let _ = window.set_focus();
    popup_geometry::note_opened(LABEL);
}

/// True while the dashboard is shown, or a blur hid it an instant ago (the tray click that
/// reached us is what blurred it).
pub fn was_open(app: &AppHandle) -> bool {
    app.get_webview_window(LABEL)
        .is_some_and(|w| w.is_visible().unwrap_or(false))
        || lock(&LAST_BLUR).is_some_and(|t| t.elapsed() < REOPEN_GUARD)
}

pub fn close(app: &AppHandle) {
    if let Some(w) = app
        .get_webview_window(LABEL)
        .filter(|w| w.is_visible().unwrap_or(false))
    {
        hide(&w);
    }
}

fn hide(window: &WebviewWindow) {
    ARMED.store(false, Ordering::SeqCst);
    let _ = window.hide();
    os::webview::set_paused(window, true);
    if lock(&window.app_handle().state::<AppState>().settings).dashboard_keep_loaded {
        return;
    }
    let generation = HIDE_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let window = window.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(HIDDEN_LIFETIME).await;
        if HIDE_GEN.load(Ordering::SeqCst) == generation {
            let _ = window.destroy();
        }
    });
}

pub fn on_event(window: &Window, event: &WindowEvent) {
    if window.label() != LABEL {
        return;
    }
    let app = window.app_handle().clone();
    match event {
        WindowEvent::Focused(true) => ARMED.store(true, Ordering::SeqCst),
        WindowEvent::Focused(false) if ARMED.load(Ordering::SeqCst) => {
            let hide_on_blur = lock(&app.state::<AppState>().settings).dashboard_hide_on_blur;
            if !hide_on_blur {
                return;
            }
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(BLUR_GRACE).await;
                let Some(w) = app.get_webview_window(LABEL) else {
                    return;
                };
                if w.is_visible().unwrap_or(false) && !w.is_focused().unwrap_or(false) {
                    *lock(&LAST_BLUR) = Some(Instant::now());
                    hide(&w);
                }
            });
        }
        WindowEvent::Resized(_) => {
            let generation = RESIZE_GEN.fetch_add(1, Ordering::SeqCst) + 1;
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(SAVE_DELAY).await;
                if RESIZE_GEN.load(Ordering::SeqCst) == generation {
                    save_size(&app);
                }
            });
        }
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            if let Some(w) = app.get_webview_window(LABEL) {
                hide(&w);
            }
        }
        WindowEvent::Destroyed => ARMED.store(false, Ordering::SeqCst),
        _ => {}
    }
}

fn save_size(app: &AppHandle) {
    let Some(w) = app.get_webview_window(LABEL) else {
        return;
    };
    // Hidden or minimized windows report no useful size.
    if !w.is_visible().unwrap_or(false) || w.is_minimized().unwrap_or(false) {
        return;
    }
    let (Ok(size), Ok(scale)) = (w.inner_size(), w.scale_factor()) else {
        return;
    };
    let logical = size.to_logical::<f64>(scale);
    let size = clamp_size((logical.width.round() as u32, logical.height.round() as u32));
    let state = app.state::<AppState>();
    let mut s = lock(&state.settings);
    if s.dashboard_size != Some(size) {
        s.dashboard_size = Some(size);
        if let Err(e) = s.save(&state.settings_path) {
            log::warn!("could not save dashboard size: {e}");
        }
    }
}
