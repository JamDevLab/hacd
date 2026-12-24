//! Tauri glue: tray, windows, IPC commands, sensor loop and push channel. Logic lives in
//! `ha`, `sensors` and `os`; this file only wires them together.

mod assist;
mod backup;
mod commands;
mod connect;
mod dashboard;
mod favorites;
mod flyout;
mod history;
mod hotkeys;
mod light_fetch;
mod light_panel;
mod main_size;
mod map;
mod migrate;
mod notifications;
mod overlay;
mod panel;
mod popup_geometry;
mod reset;
mod script_sensors;
mod search;
mod second_address;
mod sensor_config;
mod sensor_loop;
mod settings;
mod sign_off;
mod status;
mod toast;
mod tray;
mod tray_menu;
mod tray_values;
mod ui_commands;
mod updater;
mod util;
mod voice;
mod windows;

use crate::ha::client::HaClient;
use crate::ha::link::HaLink;
use crate::ha::registration::valid_webhook_id;
use crate::ha::webhook::Sensor;
use crate::os::{KeyringStore, SecretStore};
use connect::start_services;
use serde::Serialize;
use settings::Settings;
use status::{Part, Status, set_sensor_status};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{Manager, RunEvent};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};
use windows::{MAIN_WINDOW, show_main};

const SECRET_TOKEN: &str = "token";
const SECRET_WEBHOOK_ID: &str = "webhook_id";
const EVENT_STATUS: &str = "status-changed";
const EVENT_SENSORS: &str = "sensors-updated";
const EVENT_ENTITIES: &str = "entities-changed";

/// What the background tasks need to talk to HA. The token stays in memory only.
struct Conn {
    client: HaClient,
    webhook_id: String,
    token: String,
}

struct AppState {
    settings_path: PathBuf,
    settings: Mutex<Settings>,
    secrets: Box<dyn SecretStore>,
    status: Mutex<Status>,
    tray: tray_menu::TrayMenu,
    conn: Mutex<Option<Conn>>,
    /// Entities and service calls of the running WebSocket session.
    link: HaLink,
    tasks: Mutex<Vec<tauri::async_runtime::JoinHandle<()>>>,
    rate_limit: Mutex<crate::actions::RateLimiter>,
    /// Cancels the running shutdown/restart countdown, if any.
    pending: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
    /// Last values HA accepted. Not persisted.
    sensors: Mutex<Option<SensorsView>>,
    /// The registered sensors as `unavailable`, sent when the app ends.
    sign_off: Mutex<Vec<Sensor>>,
    /// Wakes the sensor loop when a switch changed.
    sensor_wake: tokio::sync::Notify,
    /// Set by `command_resend_sensors`: the next round sends every value, changed or not.
    resend_sensors: AtomicBool,
    /// shortcut: notification history lives in memory only; persist it if users ask for it.
    notifications: Mutex<history::Ring<notifications::NotificationEntry>>,
}

impl AppState {
    fn device_id(&self) -> String {
        util::lock(&self.settings).device_id.clone()
    }
}

/// Sensor values as last sent to HA (no secrets), `sent_at` in unix seconds.
#[derive(Clone, Serialize)]
struct SensorsView {
    sent_at: u64,
    sensors: Vec<Sensor>,
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub fn run() {
    tauri::Builder::default()
        // Must be the first plugin: a second start only brings up the main window.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir { file_name: None }),
                ])
                .max_file_size(1_000_000)
                .rotation_strategy(RotationStrategy::KeepOne)
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            ui_commands::get_status,
            ui_commands::open_project_page,
            ui_commands::get_sensors,
            sensor_config::get_sensor_config,
            sensor_config::set_sensor_enabled,
            sensor_config::get_sensor_targets,
            sensor_config::set_sensor_target,
            sensor_config::get_location_config,
            sensor_config::set_location_config,
            sensor_config::get_sensor_intervals,
            sensor_config::set_sensor_intervals,
            connect::connect,
            connect::disconnect,
            ui_commands::set_notification_style,
            ui_commands::set_allow_external_images,
            ui_commands::set_notification_sound,
            ui_commands::test_notification_sound,
            ui_commands::get_sound_names,
            ui_commands::set_tray_click,
            ui_commands::set_dashboard_keep_loaded,
            flyout::set_flyout_keep_loaded,
            flyout::set_flyout_enabled,
            flyout::set_flyout_light,
            ui_commands::set_person_map,
            ui_commands::set_language,
            ui_commands::open_osm_copyright,
            map::get_person_position,
            map::get_person_avatar,
            map::get_map_tiles,
            reset::reset_settings,
            reset::finish_setup,
            backup::export_settings,
            backup::check_backup,
            backup::restore_settings,
            ui_commands::set_tray_icon,
            tray_menu::get_tray_menu,
            tray_menu::set_tray_menu,
            tray_values::get_tray_values,
            tray_values::get_tray_value_entities,
            tray_values::set_tray_values,
            ui_commands::set_autostart,
            updater::check_for_updates,
            updater::get_pending_update,
            updater::install_update,
            updater::set_check_updates_on_start,
            ui_commands::set_notify_connection_errors,
            commands::get_commands_config,
            commands::set_commands_config,
            commands::set_enabled_commands,
            commands::stop_sound,
            ui_commands::open_log_folder,
            ui_commands::open_issue,
            commands::cancel_pending_command,
            hotkeys::get_entities,
            hotkeys::get_hotkeys,
            hotkeys::hotkey_supported,
            hotkeys::get_overlay_hotkeys,
            assist::ask_assist,
            voice::ask_by_voice,
            voice::stop_listening,
            voice::get_assist_speak,
            voice::set_assist_speak,
            hotkeys::set_hotkeys,
            hotkeys::suspend_hotkeys,
            popup_geometry::get_popup_styles,
            popup_geometry::set_popup_style,
            popup_geometry::reset_popup_geometry,
            search::get_search_domains,
            search::set_search_domains,
            search::get_search_filter,
            search::set_search_filter,
            search::get_search_entities,
            favorites::get_favorites,
            panel::get_panel_layout,
            panel::set_panel_layout,
            panel::new_panel_card,
            panel::get_panel_entities,
            panel::panel_action,
            panel::get_camera_image,
            connect::discover_ha,
            script_sensors::get_script_sensors,
            script_sensors::set_script_sensors,
            script_sensors::test_script_sensor,
            script_sensors::get_extra_sensors,
            script_sensors::set_extra_sensors,
            connect::login_with_browser,
            second_address::set_second_url,
            panel::get_media_art,
            panel::get_sensor_history,
            favorites::toggle_entity,
            dashboard::get_dashboard_config,
            dashboard::set_dashboard_config,
            dashboard::open_dashboard,
            windows::close_popup,
            windows::open_main_window,
            notifications::get_notifications,
            notifications::notification_action,
            toast::toast_layout,
            toast::toast_take_pending
        ])
        .setup(|app| {
            let settings_path = Settings::path(&app.path().app_config_dir()?);
            migrate::from_legacy(app, &settings_path, &[SECRET_TOKEN, SECRET_WEBHOOK_ID]);
            // Rewrites the entry with the current executable path (it changed with the rename).
            let autostart = tauri_plugin_autostart::ManagerExt::autolaunch(app);
            if autostart.is_enabled().unwrap_or(false) {
                let _ = autostart.enable();
            }
            let settings = Settings::load(&settings_path);
            settings.save(&settings_path)?; // persists a newly generated device id

            crate::os::locale::set_german(settings.language.german());
            let menu =
                tray_menu::TrayMenu::new(app, settings.dashboard_enabled, &settings.tray_menu)?;
            tray::setup(app, &menu, settings.tray_icon)?;

            app.manage(updater::Pending::default());
            app.manage(AppState {
                settings_path,
                settings: Mutex::new(settings.clone()),
                secrets: Box::new(KeyringStore::app()),
                status: Mutex::new(Status {
                    sensors: Part::Off,
                    push: Part::Off,
                }),
                tray: menu,
                conn: Mutex::new(None),
                link: HaLink::default(),
                tasks: Mutex::new(Vec::new()),
                rate_limit: Mutex::default(),
                pending: Mutex::new(None),
                sensors: Mutex::new(None),
                sign_off: Mutex::default(),
                sensor_wake: tokio::sync::Notify::new(),
                resend_sensors: AtomicBool::new(false),
                notifications: Mutex::new(history::Ring::new(50)),
            });

            tray_values::refresh(app.handle());
            if let Err(e) = hotkeys::apply(app.handle(), &settings.hotkeys, settings.popup_keys()) {
                log::warn!("hotkeys: {e}");
            }

            second_address::install_guard(app.handle());
            // Resume a previous registration, otherwise ask for setup.
            let handle = app.handle().clone();
            let secrets = &app.state::<AppState>().secrets;
            let stored = secrets
                .get(SECRET_WEBHOOK_ID)
                .and_then(|id| Ok(id.zip(secrets.get(SECRET_TOKEN)?)));
            match (HaClient::new(&settings.ha_url), stored) {
                (Ok(client), Ok(Some((id, token)))) if valid_webhook_id(&id) => {
                    start_services(&handle, client, id, token)
                }
                (_, Err(e)) => {
                    set_sensor_status(&handle, Part::Error(e.to_string()));
                    show_main(&handle);
                }
                _ => show_main(&handle),
            }
            tauri::async_runtime::spawn(second_address::watch(handle.clone()));
            sign_off::watch_shutdown(&handle);
            updater::check_on_start(&handle);
            flyout::prewarm(&handle);
            if settings.setup_again {
                show_main(&handle);
            }
            // Dev builds: some Linux desktops have no tray area, so the window is the only visible sign of life.
            if cfg!(debug_assertions) {
                show_main(&handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            windows::on_popup_event(window, event);
            popup_geometry::on_event(window, event);
            main_size::on_event(window, event);
            dashboard::on_event(window, event);
            if matches!(event, tauri::WindowEvent::Destroyed) && window.label() == MAIN_WINDOW {
                hotkeys::resume(window.app_handle());
            }
            if matches!(event, tauri::WindowEvent::Destroyed)
                && window.label() == windows::OVERLAY_WINDOW
            {
                voice::cancel();
            }
            // Popups are only hidden; the main, toast and dashboard windows really close.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && window.label() != MAIN_WINDOW
                && window.label() != dashboard::LABEL
            {
                api.prevent_close();
                if window.label() == "toast" {
                    toast::reset(window.app_handle());
                } else {
                    let _ = window.hide();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| match event {
            // Tray app: closing the last window must not end the process (Quit calls exit(0)).
            RunEvent::ExitRequested {
                code: None, api, ..
            } => api.prevent_exit(),
            // Quit, restart and (Windows) sign-out or shutdown all end here.
            RunEvent::Exit => sign_off::run(app),
            _ => {}
        });
}
