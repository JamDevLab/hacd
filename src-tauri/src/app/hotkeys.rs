//! Global hotkeys: a key press calls one fixed service on an HA entity (see
//! `ha::entities::toggle_service`) or fires the event `hacd_hotkey`. Both come from the local settings only.
//!
//! shortcut: Linux global hotkeys work on X11 only, not on Wayland (the compositor does not
//! allow them); upgrade via the xdg-desktop-portal GlobalShortcuts API if Wayland matters.

use super::overlay::Mode;
use super::settings::Hotkey;
use super::util::{lock, require_main, send_webhook};
use super::{AppState, notifications, overlay, tray_values, voice, windows};
use crate::ha::entities::{Entity, toggle_service};
use crate::ha::link::HaLink;
use crate::ha::push::Notification;
use crate::ha::webhook::hotkey_event_body;
use crate::os::break_key::{self, BreakHotkey};
use crate::os::key_layout::registered_as;
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

/// X11 repeats the press while a key is held. Repeats come faster than this, separate presses do not.
const REPEAT_GAP: Duration = Duration::from_millis(100);

const MAX_EVENT_NAME: usize = 64;

/// Ctrl+Pause hotkeys on Windows; the plugin holds all others.
static BREAK_KEYS: Mutex<Vec<BreakHotkey>> = Mutex::new(Vec::new());

/// True while the Hotkeys page records a key.
static SUSPENDED: AtomicBool = AtomicBool::new(false);

/// Modifiers besides Ctrl if this is Ctrl+Pause, which Windows reports as a key of its own.
fn ctrl_pause(s: &Shortcut) -> Option<break_key::Extra> {
    (s.key == Code::Pause && s.mods.contains(Modifiers::CONTROL)).then(|| break_key::Extra {
        alt: s.mods.contains(Modifiers::ALT),
        shift: s.mods.contains(Modifiers::SHIFT),
        win: s.mods.contains(Modifiers::SUPER),
    })
}

/// Every `keys` must parse, be unique (also against the window keys, see `Settings::popup_keys`) and point at a
/// supported entity domain. An empty window key means off.
pub(super) fn validate(hotkeys: &[Hotkey], popups: [&str; 3]) -> Result<(), String> {
    let mut seen = HashSet::new();
    for (name, keys) in ["Overlay", "Assist", "Voice"].into_iter().zip(popups) {
        if keys.is_empty() {
            continue;
        }
        let shortcut: Shortcut = keys
            .parse()
            .map_err(|_| format!("{name} hotkey (\"{keys}\"): this key is not supported."))?;
        if !seen.insert(shortcut.id()) {
            return Err("The overlay, Assist and voice hotkeys must differ.".into());
        }
    }
    for (i, h) in hotkeys.iter().enumerate() {
        let n = i + 1;
        let shortcut: Shortcut = h
            .keys
            .parse()
            .map_err(|_| format!("Hotkey {n} (\"{}\"): this key is not supported.", h.keys))?;
        if !seen.insert(shortcut.id()) {
            return Err(format!(
                "Hotkey {n} (\"{}\") is used twice (or equals the overlay, Assist or voice hotkey).",
                h.keys
            ));
        }
        if let Some(name) = &h.event {
            if !(1..=MAX_EVENT_NAME).contains(&name.trim().chars().count())
                || name.chars().any(char::is_control)
            {
                return Err(format!(
                    "Hotkey {n}: the event name needs 1 to {MAX_EVENT_NAME} characters."
                ));
            }
        } else if toggle_service(&h.entity_id).is_none() {
            return Err(format!(
                "Hotkey {n}: \"{}\" is not a supported entity (light, switch, fan, input_boolean, automation, cover, media_player, scene, script, button, input_button).",
                h.entity_id
            ));
        }
    }
    Ok(())
}

/// Registers `on_press` for `keys`, ignoring OS key repeat. Ctrl+Pause on Windows has no `on_release`.
fn bind(
    app: &AppHandle,
    keys: &str,
    on_press: impl Fn(&AppHandle) + Send + Sync + 'static,
    on_release: fn(),
) -> Result<(), String> {
    let shortcut: Shortcut = keys.parse().map_err(|_| "invalid keys".to_string())?;
    let last = Mutex::new(None::<Instant>);
    let press = move |app: &AppHandle| {
        let previous = lock(&last).replace(Instant::now());
        if previous.is_none_or(|t| t.elapsed() >= REPEAT_GAP) {
            on_press(app);
        }
    };
    if let Some(extra) = ctrl_pause(&shortcut).filter(|_| break_key::NEEDED) {
        let app = app.clone();
        let key = BreakHotkey::register(extra, move || press(&app)).map_err(|e| e.to_string())?;
        lock(&BREAK_KEYS).push(key);
        return Ok(());
    }
    let key = registered_as(shortcut.key).ok_or("not available on this keyboard layout")?;
    app.global_shortcut()
        .on_shortcut(
            Shortcut::new(Some(shortcut.mods), key),
            move |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    press(app);
                } else {
                    on_release();
                }
            },
        )
        .map_err(|e| e.to_string())
}

fn unregister_all(app: &AppHandle) -> Result<(), String> {
    lock(&BREAK_KEYS).clear();
    app.global_shortcut()
        .unregister_all()
        .map_err(|e| e.to_string())
}

/// Turns the saved hotkeys back on after recording; does nothing if they are on.
pub fn resume(app: &AppHandle) {
    if !SUSPENDED.swap(false, Ordering::SeqCst) {
        return;
    }
    let s = lock(&app.state::<AppState>().settings).clone();
    if let Err(e) = apply(app, &s.hotkeys, s.popup_keys()) {
        log::warn!("hotkeys: {e}");
    }
}

/// Replaces all registered hotkeys with the configured ones. Unparseable entries are skipped.
pub fn apply(app: &AppHandle, hotkeys: &[Hotkey], popups: [&str; 3]) -> Result<(), String> {
    unregister_all(app)?;
    let mut failed = Vec::new();
    for (keys, mode) in popups
        .into_iter()
        .zip([Mode::Search, Mode::Assist, Mode::Voice])
        .filter(|(keys, _)| !keys.is_empty())
    {
        let result = if mode == Mode::Voice {
            bind(app, keys, voice::key_down, voice::key_up)
        } else {
            bind(app, keys, move |app| overlay::open_async(app, mode), || {})
        };
        if let Err(e) = result {
            failed.push(format!("{keys}: {e}"));
        }
    }
    for h in hotkeys {
        let hotkey = h.clone();
        let result = bind(
            app,
            &h.keys,
            move |app| {
                tauri::async_runtime::spawn(press(app.clone(), hotkey.clone()));
            },
            || {},
        );
        if let Err(e) = result {
            failed.push(format!("{}: {e}", h.keys));
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("could not register {}", failed.join("; ")))
    }
}

async fn press(app: AppHandle, hotkey: Hotkey) {
    let keys = &hotkey.keys;
    let target = hotkey.event.as_ref().unwrap_or(&hotkey.entity_id);
    let result = if let Some(name) = &hotkey.event {
        send_webhook(&app, |device| hotkey_event_body(name, keys, device)).await
    } else {
        let link = app.state::<AppState>().link.clone();
        link.toggle(target).await.map_err(|e| e.to_string())
    };
    match result {
        Ok(()) => log::info!("hotkey {keys}: {target} done"),
        Err(e) => {
            log::warn!("hotkey {keys}: {target}: {e}");
            let failure = Notification {
                title: "HA Companion Desktop".into(),
                message: format!("Hotkey {keys} ({target}): {e}"),
                tag: Some("hotkey-error".into()),
                image: None,
                actions: Vec::new(),
            };
            notifications::show(&app, failure).await;
        }
    }
}

/// Tells the open windows that entities changed, at most once per second (resource principle).
pub async fn entities_feed(app: AppHandle, link: HaLink) {
    loop {
        link.changed.notified().await;
        windows::emit_ui(&app, super::EVENT_ENTITIES, ());
        tray_values::refresh(&app);
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// Entities a hotkey can control, for the picker. Empty while HA is not connected.
#[tauri::command]
pub fn get_entities(state: State<'_, AppState>) -> Vec<Entity> {
    state
        .link
        .entities()
        .into_iter()
        .filter(|e| toggle_service(&e.entity_id).is_some())
        .collect()
}

/// The recorder asks before taking a key: some (e.g. `IntlBackslash`, the <> key) cannot be global hotkeys.
#[tauri::command]
pub fn hotkey_supported(keys: String) -> bool {
    keys.parse::<Shortcut>()
        .is_ok_and(|s| registered_as(s.key).is_some())
}

/// Off while the page records a key: the OS would swallow a key that is already a hotkey.
#[tauri::command]
pub fn suspend_hotkeys(
    app: AppHandle,
    window: tauri::WebviewWindow,
    suspended: bool,
) -> Result<(), String> {
    require_main(&window)?;
    if !suspended {
        resume(&app);
        return Ok(());
    }
    SUSPENDED.store(true, Ordering::SeqCst);
    unregister_all(&app)
}

#[tauri::command]
pub fn get_hotkeys(state: State<'_, AppState>) -> Vec<Hotkey> {
    lock(&state.settings).hotkeys.clone()
}

/// See `Settings::popup_keys`.
#[tauri::command]
pub fn get_overlay_hotkeys(state: State<'_, AppState>) -> [String; 3] {
    lock(&state.settings).popup_keys().map(String::from)
}

#[tauri::command]
pub fn set_hotkeys(
    app: AppHandle,
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    hotkeys: Vec<Hotkey>,
    popup_keys: [String; 3],
) -> Result<(), String> {
    require_main(&window)?;
    let popup_keys = popup_keys.map(|k| k.trim().to_string());
    let popups = popup_keys.each_ref().map(String::as_str);
    let hotkeys: Vec<Hotkey> = hotkeys
        .into_iter()
        .map(|h| Hotkey {
            keys: h.keys.trim().into(),
            entity_id: h.entity_id.trim().into(),
            event: h.event.map(|e| e.trim().into()),
        })
        .collect();
    validate(&hotkeys, popups)?;
    {
        let mut s = lock(&state.settings);
        s.hotkeys = hotkeys.clone();
        [s.overlay_hotkey, s.assist_hotkey, s.voice_hotkey] = popup_keys.clone();
        s.save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
    }
    apply(&app, &hotkeys, popups).map_err(|e| format!("Saved, but {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hk(keys: &str, entity_id: &str) -> Hotkey {
        Hotkey {
            keys: keys.into(),
            entity_id: entity_id.into(),
            event: None,
        }
    }

    #[test]
    fn single_keys_and_combinations_parse() {
        for keys in [
            "Pause",
            "F13",
            "F24",
            "Ctrl+Alt+KeyL",
            "Ctrl+Shift+Super+Digit1",
            "MediaPlayPause",
        ] {
            assert!(keys.parse::<Shortcut>().is_ok(), "{keys}");
        }
        // Modifiers must come first, and a key is required.
        for keys in ["", "Ctrl+", "KeyL+Ctrl", "Ctrl+Alt", "Banana"] {
            assert!(keys.parse::<Shortcut>().is_err(), "{keys:?}");
        }
        let pause: Shortcut = "Pause".parse().unwrap();
        assert_eq!(pause.mods, Default::default(), "Pause needs no modifier");
    }

    #[test]
    fn only_ctrl_with_pause_is_the_break_key() {
        let extra = |keys: &str| ctrl_pause(&keys.parse().unwrap());
        assert!(extra("Ctrl+Pause").is_some_and(|e| !e.alt && !e.shift && !e.win));
        assert!(extra("Ctrl+Shift+Super+Pause").is_some_and(|e| !e.alt && e.shift && e.win));
        for keys in ["Pause", "Shift+Pause", "Alt+Pause", "Ctrl+KeyL"] {
            assert!(extra(keys).is_none(), "{keys}");
        }
    }

    #[test]
    fn validate_accepts_good_list() {
        assert!(
            validate(
                &[
                    hk("Pause", "light.desk"),
                    hk("Ctrl+Alt+KeyL", "scene.movie")
                ],
                ["Ctrl+Shift+KeyH", "Ctrl+Shift+KeyA", "Ctrl+Shift+KeyV"]
            )
            .is_ok()
        );
    }

    #[test]
    fn validate_rejects_duplicates_even_if_spelled_differently() {
        let err = validate(
            &[hk("Ctrl+KeyL", "light.a"), hk("ctrl+l", "light.b")],
            [""; 3],
        )
        .unwrap_err();
        assert!(err.contains("used twice"), "{err}");
    }

    #[test]
    fn validate_rejects_bad_keys_and_unsupported_entities() {
        assert!(
            validate(&[hk("Ctrl+", "light.a")], ["", "", ""])
                .unwrap_err()
                .contains("Hotkey 1")
        );
        assert!(
            validate(&[hk("Pause", "sun.sun")], ["", "", ""])
                .unwrap_err()
                .contains("not a supported entity")
        );
    }

    #[test]
    fn an_event_hotkey_needs_a_name_but_no_entity() {
        let event = |name: &str| Hotkey {
            event: Some(name.into()),
            ..hk("Pause", "")
        };
        assert!(validate(&[event("Movie night")], [""; 3]).is_ok());
        for bad in ["", "  ", "a\nb", &"x".repeat(65)] {
            assert!(validate(&[event(bad)], [""; 3]).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn overlay_hotkey_must_parse_and_not_collide() {
        let keys = [hk("Ctrl+Shift+KeyH", "light.a")];
        assert!(
            validate(&keys, ["ctrl+shift+h", "", ""])
                .unwrap_err()
                .contains("overlay")
        );
        assert!(
            validate(&keys, ["Ctrl+", "", ""])
                .unwrap_err()
                .contains("Overlay hotkey")
        );
        assert!(validate(&keys, ["", "", ""]).is_ok(), "empty means off");
        assert!(validate(&keys, ["Ctrl+Alt+KeyH", "", ""]).is_ok());
        assert!(validate(&keys, ["", "ctrl+shift+h", ""]).is_err());
        assert!(validate(&[], ["Ctrl+KeyJ", "ctrl+j", ""]).is_err());
        assert!(validate(&[], ["", "Ctrl+KeyJ", "ctrl+j"]).is_err());
    }
}
