//! Tray icon: status line, left click opens the quick panel or the dashboard (a second click on the open panel opens the dashboard), menu as fallback
//! (some Linux trays never send click events).

use super::AppState;
use super::overlay::Mode;
use super::settings::{TrayClick, TrayIconStyle};
use super::tray_menu::TrayMenu;
use super::util::lock;
use super::{dashboard, flyout, overlay, windows};
use tauri::image::Image;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, PhysicalPosition, Rect};

pub fn setup(app: &App, menu: &TrayMenu, style: TrayIconStyle) -> tauri::Result<()> {
    let tray = TrayIconBuilder::with_id("main")
        .tooltip("HA Companion Desktop")
        .menu(&menu.menu)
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
    Ok(())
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
