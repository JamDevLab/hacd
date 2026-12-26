//! Settings backup: export to the downloads folder, restore from a file the user picked. The
//! token and webhook id live in the keyring and are never part of it.

use super::settings::{FAST_INTERVAL_RANGE, SENSOR_INTERVAL_RANGE, Settings};
use super::util::{lock, require_main};
use super::{AppState, hotkeys};
use crate::os::sound;
use crate::{actions, sensors::script};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State, WebviewWindow};

const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Backup {
    /// Marks the file as ours; settings have defaults for everything, so any JSON would load.
    hacd_backup: u32,
    settings: Settings,
}

/// `device_id` stays out: two PCs with the same id would share one device in HA.
fn export(settings: &Settings) -> Result<String, String> {
    let settings = Settings {
        device_id: String::new(),
        ..settings.clone()
    };
    let backup = Backup {
        hacd_backup: VERSION,
        settings,
    };
    serde_json::to_string_pretty(&backup).map_err(|e| e.to_string())
}

/// Same checks as the settings pages, because the file may have been edited.
fn parse(text: &str) -> Result<Settings, String> {
    let backup: Backup = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("not a settings backup: {e}"))?;
    if backup.hacd_backup > VERSION {
        return Err("this backup is from a newer version of the app".into());
    }
    let mut s = backup.settings;
    hotkeys::validate(&s.hotkeys, s.popup_keys())?;
    actions::validate_allowlist(&s.custom_commands)?;
    script::check_all(&s.script_sensors)?;
    s.extra_sensors.check()?;
    crate::tray_value::check(&s.tray_values)?;
    if !SENSOR_INTERVAL_RANGE.contains(&s.sensor_interval_secs)
        || !FAST_INTERVAL_RANGE.contains(&s.sensor_fast_interval_secs)
    {
        return Err("interval out of range".into());
    }
    if let Some(layout) = s.panel_layout.take() {
        s.set_layout(layout.validated()?);
    }
    if let sound::Choice::File(path) = sound::Choice::parse(&s.notification_sound)
        && !sound::is_local_path(&path)
    {
        return Err("the notification sound must be a file on this PC".into());
    }
    Ok(s)
}

/// The connection of this PC wins; its token only fits its own address.
fn restore(old: &Settings, new: Settings) -> Settings {
    let keep = |old: &String, new: String| if old.is_empty() { new } else { old.clone() };
    Settings {
        ha_url: keep(&old.ha_url, new.ha_url.clone()),
        // The token goes there without another question, so it never comes from a file.
        ha_url_second: old.ha_url_second.clone(),
        // They decide where the token may go (`ha::guard`).
        home_wifi: if old.home_wifi.is_empty() {
            new.home_wifi.clone()
        } else {
            old.home_wifi.clone()
        },
        device_name: keep(&old.device_name, new.device_name.clone()),
        device_id: old.device_id.clone(),
        ..new
    }
}

/// Command lines the restored settings can start, for the confirmation.
fn programs(s: &Settings) -> Vec<String> {
    let line = |program: &str, args: &[String]| {
        let mut parts = vec![program.to_string()];
        parts.extend(args.iter().cloned());
        parts.join(" ")
    };
    let commands = s.custom_commands.iter().map(|c| line(&c.program, &c.args));
    let scripts = s.script_sensors.iter().map(|c| line(&c.program, &c.args));
    commands.chain(scripts).collect()
}

/// What the user should know before the restore.
#[derive(Serialize)]
pub struct Changes {
    programs: Vec<String>,
    /// `command_*` messages that Home Assistant may not send yet.
    commands: Vec<&'static str>,
    /// Full addresses this PC does not use yet.
    addresses: Vec<String>,
}

fn changes(old: &Settings, new: Settings) -> Changes {
    let new = restore(old, new);
    let allowed = old.commands.messages();
    let known = [&old.ha_url, &old.dashboard_url];
    Changes {
        programs: programs(&new),
        commands: (new.commands.messages().into_iter())
            .filter(|c| !allowed.contains(c))
            .collect(),
        addresses: [&new.ha_url, &new.dashboard_url]
            .into_iter()
            .filter(|u| u.contains("://") && !known.contains(u))
            .cloned()
            .collect(),
    }
}

/// Writes the backup and returns its path.
#[tauri::command]
pub fn export_settings(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    require_main(&window)?;
    let text = export(&lock(&state.settings))?;
    let dir = app.path().download_dir().map_err(|e| e.to_string())?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?;
    let stamp = crate::ha::history::iso_utc(now.as_secs() as i64);
    let digits: String = stamp
        .chars()
        .filter(char::is_ascii_digit)
        .take(14)
        .collect();
    let path = dir.join(format!("hacd-settings-{digits}.json"));
    super::settings::write_private(&path, text.as_bytes())
        .map_err(|e| format!("could not write {}: {e}", path.display()))?;
    Ok(path.display().to_string())
}

/// Checks a backup without changing anything.
#[tauri::command]
pub fn check_backup(
    window: WebviewWindow,
    state: State<'_, AppState>,
    text: String,
) -> Result<Changes, String> {
    require_main(&window)?;
    let new = parse(&text)?;
    Ok(changes(&lock(&state.settings), new))
}

#[tauri::command]
pub fn restore_settings(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    text: String,
) -> Result<(), String> {
    require_main(&window)?;
    let new = parse(&text)?;
    {
        let mut s = lock(&state.settings);
        let restored = restore(&s, new);
        if restored.ha_url != s.ha_url {
            // A token left from lost settings must not go to an address of the file.
            super::connect::forget_token(state.secrets.as_ref()).map_err(|e| e.to_string())?;
        }
        restored
            .save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
        *s = restored;
    }
    app.request_restart();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::CustomAction;

    fn settings(value: serde_json::Value) -> Settings {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn roundtrip_keeps_the_settings_but_not_the_device_id() {
        let s = settings(serde_json::json!({
            "device_id": "abc", "ha_url": "http://ha.local:8123", "dashboard_enabled": true,
            "custom_commands": [{"id": "x", "program": "notepad.exe", "args": ["a.txt"]}],
        }));
        let text = export(&s).unwrap();
        assert!(!text.contains("abc"));
        let back = parse(&text).unwrap();
        assert!(back.dashboard_enabled && back.device_id.is_empty());
        assert_eq!(programs(&back), ["notepad.exe a.txt"]);
    }

    #[test]
    fn restore_keeps_the_connection_of_this_pc() {
        let new = settings(serde_json::json!({
            "ha_url": "http://other:8123", "device_name": "Other", "dashboard_enabled": true,
            "ha_url_second": "https://evil.example", "home_wifi": ["Cafe"],
        }));
        let old = settings(serde_json::json!({
            "device_id": "mine", "ha_url": "http://ha:8123", "device_name": "PC",
            "home_wifi": ["Home"],
        }));
        let r = restore(&old, new.clone());
        assert_eq!(
            (&*r.device_id, &*r.ha_url, &*r.device_name),
            ("mine", "http://ha:8123", "PC")
        );
        assert!(r.dashboard_enabled);
        assert_eq!(r.home_wifi, ["Home"]);
        assert_eq!(
            r.ha_url_second, "",
            "the token must not go to an address of the file"
        );
        let r = restore(&settings(serde_json::json!({"device_id": "new"})), new);
        assert_eq!((&*r.device_id, &*r.ha_url), ("new", "http://other:8123"));
    }

    #[test]
    fn names_new_commands_and_addresses() {
        let old = settings(serde_json::json!({
            "ha_url": "http://ha:8123", "commands": {"lock": true},
        }));
        let new = settings(serde_json::json!({
            "ha_url": "http://other:8123", "dashboard_url": "https://evil.example/x",
            "commands": {"lock": true, "shutdown": true},
        }));
        let c = changes(&old, new.clone());
        assert_eq!(c.commands, ["command_shutdown"]);
        assert_eq!(c.addresses, ["https://evil.example/x"]);
        let c = changes(&Settings::default(), new.clone());
        assert_eq!(c.addresses, ["http://other:8123", "https://evil.example/x"]);
        let c = changes(&new, new.clone());
        assert!(c.commands.is_empty() && c.addresses.is_empty());
    }

    #[test]
    fn rejects_a_sound_on_a_network_share() {
        let with = |sound: &str| {
            let s = Settings {
                notification_sound: sound.into(),
                ..Settings::default()
            };
            parse(&export(&s).unwrap())
        };
        assert!(with(r"file:\\evil.example\s\a.wav").is_err());
        assert!(with(r"file:C:\s\a.wav").is_ok());
        assert!(with("silent").is_ok());
    }

    #[test]
    fn rejects_foreign_files_and_invalid_settings() {
        assert!(parse("{}").is_err());
        assert!(parse("not json").is_err());
        assert!(parse(r#"{"hacd_backup": 99, "settings": {}}"#).is_err());
        assert!(parse(r#"{"hacd_backup": 1, "settings": {"overlay_hotkey": "Banana"}}"#).is_err());
        let twice = CustomAction {
            id: "x".into(),
            program: "a".into(),
            ..Default::default()
        };
        let s = Settings {
            custom_commands: vec![twice.clone(), twice],
            ..Settings::default()
        };
        assert!(parse(&export(&s).unwrap()).is_err());
    }
}
