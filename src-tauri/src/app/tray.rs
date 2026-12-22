//! Tray icon: status line, left click opens the quick panel or the dashboard (a second click on the open panel opens the dashboard), menu as fallback
//! (some Linux trays never send click events).

use super::AppState;
use super::overlay::Mode;
use super::settings::{TrayClick, TrayIconStyle};
use super::util::lock;
use super::{dashboard, flyout, overlay, windows};
use crate::os::locale::is_german;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, PhysicalPosition, Rect, Wry};

/// The "Dashboard" entry: greyed out while the dashboard is off.
pub struct DashboardEntry(MenuItem<Wry>);

impl DashboardEntry {
    pub fn show(&self, on: bool) {
        let _ = self.0.set_enabled(on);
    }
}

/// Builds the tray; returns the status menu item that `status` keeps up to date.
pub fn setup(
    app: &App,
    dashboard_enabled: bool,
    style: TrayIconStyle,
) -> tauri::Result<(MenuItem<Wry>, DashboardEntry)> {
    let de = is_german();
    let tr = |en: &'static str, de_text: &'static str| if de { de_text } else { en };
    let dashboard = MenuItem::with_id(
        app,
        "dashboard",
        "Dashboard",
        dashboard_enabled,
        None::<&str>,
    )?;
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    let status_item = MenuItem::with_id(
        app,
        "status",
        tr("Not connected", "Nicht verbunden"),
        false,
        None::<&str>,
    )?;
    let menu = Menu::with_items(
        app,
        &[
            &status_item,
            &PredefinedMenuItem::separator(app)?,
            &item("open", tr("Settings", "Einstellungen"))?,
            &item("panel", tr("Quick panel", "Schnellzugriff"))?,
            &dashboard,
            &item("search", tr("Search entities", "Entitäten suchen"))?,
            &item("assist", tr("Ask Assist", "Assist fragen"))?,
            &PredefinedMenuItem::separator(app)?,
            &item("restart", tr("Restart", "Neu starten"))?,
            &item("quit", tr("Quit", "Beenden"))?,
        ],
    )?;
    let entry = DashboardEntry(dashboard.clone());
    let tray = TrayIconBuilder::with_id("main")
        .tooltip("HA Companion Desktop")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "panel" => flyout::toggle_async(app, None),
            "dashboard" => dashboard::toggle_async(app, None),
            "open" => windows::show_main(app),
            "search" => overlay::open_async(app, Mode::Search),
            "assist" => overlay::open_async(app, Mode::Assist),
            "restart" => app.request_restart(),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                position,
                rect,
                ..
            } = event
            {
                left_click(tray.app_handle(), (position, rect));
            }
        });
    tray.icon(icon(app.handle(), style)).build(app)?;
    Ok((status_item, entry))
}

/// The blue app icon, or the white glyph (source: docs/tray-icon.svg) for dark taskbars.
pub fn icon(app: &AppHandle, style: TrayIconStyle) -> Image<'static> {
    match (style, app.default_window_icon()) {
        (TrayIconStyle::Color, Some(icon)) => icon.clone().to_owned(),
        _ => tauri::include_image!("icons/tray-white.png"),
    }
}

/// Opens the dashboard if the user chose it and it is enabled, else the quick panel.
fn left_click(app: &AppHandle, click: (PhysicalPosition<f64>, Rect)) {
    let state = app.state::<AppState>();
    let (dashboard, dashboard_on) = {
        let s = lock(&state.settings);
        log::info!(
            "tray left click: setting {:?}, dashboard enabled {}",
            s.tray_click,
            s.dashboard_enabled
        );
        (
            s.tray_click == TrayClick::Dashboard && s.dashboard_enabled,
            s.dashboard_enabled,
        )
    };
    // Second click while the first-choice popup is up: swap it for the other one.
    if dashboard_on && !dashboard && flyout::was_open(app) {
        flyout::close(app);
        dashboard::toggle_async(app, Some(click));
    } else if dashboard && dashboard::was_open(app) {
        dashboard::close(app);
        flyout::toggle_async(app, Some(click));
    } else if dashboard {
        dashboard::toggle_async(app, Some(click));
    } else {
        flyout::toggle_async(app, Some(click));
    }
}
