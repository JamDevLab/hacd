//! "Reset all settings": defaults for everything except the connection identity.

use super::AppState;
use super::settings::Settings;
use super::util::{lock, require_main};
use tauri::{AppHandle, State};

/// Defaults, but the URL, device name and device id stay: losing the id would make HA create a
/// second device. The home Wi-Fi names stay with the URL: they keep the token out of foreign
/// networks (`ha::guard`). The token and webhook id live in the keyring and are not touched.
fn reset(old: &Settings) -> Settings {
    Settings {
        ha_url: old.ha_url.clone(),
        ha_url_second: old.ha_url_second.clone(),
        home_wifi: old.home_wifi.clone(),
        device_name: old.device_name.clone(),
        device_id: old.device_id.clone(),
        setup_again: true,
        ..Settings::fresh()
    }
}

#[tauri::command]
pub fn reset_settings(
    window: tauri::WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    require_main(&window)?;
    {
        let mut s = lock(&state.settings);
        let fresh = reset(&s);
        fresh
            .save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
        *s = fresh;
    }
    app.request_restart();
    Ok(())
}

/// The user finished or skipped the setup steps.
#[tauri::command]
pub fn finish_setup(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
) -> Result<(), String> {
    require_main(&window)?;
    let mut s = lock(&state.settings);
    s.setup_again = false;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_connection_and_resets_the_rest() {
        let old = Settings {
            ha_url: "http://ha.local:8123".into(),
            ha_url_second: "https://ha.example.org".into(),
            home_wifi: vec!["Home".into()],
            device_name: "PC".into(),
            device_id: "abc".into(),
            dashboard_enabled: true,
            dashboard_keep_loaded: true,
            overlay_hotkey: String::new(),
            ..Settings::default()
        };
        let fresh = reset(&old);
        assert_eq!(fresh.ha_url, old.ha_url);
        assert_eq!(fresh.ha_url_second, old.ha_url_second);
        assert_eq!(fresh.home_wifi, old.home_wifi, "still guards the token");
        assert_eq!(fresh.device_name, "PC");
        assert_eq!(fresh.device_id, "abc");
        assert!(fresh.setup_again, "the setup steps show again");
        assert!(!fresh.dashboard_enabled && !fresh.dashboard_keep_loaded);
        assert_eq!(fresh.overlay_hotkey, Settings::default().overlay_hotkey);
    }
}
