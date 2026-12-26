//! PC commands from HA: validate (`actions`), rate limit, countdown for shutdown/restart,
//! run (`os::command`) and report the outcome to HA. Thin glue, the rules live in `actions`.

use super::AppState;
use super::notifications::{clear_countdown, conn_parts, show_countdown, show_notice};
use super::util::{lock, require_main, send_webhook};
use crate::actions::{self, Action, CustomAction, EnabledCommands, Rejection};
use crate::ha::tts;
use crate::ha::webhook::command_result_body;
use crate::os;
use crate::os::audio_devices::Direction;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, State};
use tokio::sync::oneshot;

const COUNTDOWN: Duration = Duration::from_secs(30);

#[derive(Serialize, Deserialize)]
pub struct CommandsConfig {
    enabled: EnabledCommands,
    custom: Vec<CustomAction>,
}

#[tauri::command]
pub fn get_commands_config(state: State<'_, AppState>) -> CommandsConfig {
    let s = lock(&state.settings);
    CommandsConfig {
        enabled: s.commands,
        custom: s.custom_commands.clone(),
    }
}

#[tauri::command]
pub fn set_commands_config(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    config: CommandsConfig,
) -> Result<(), String> {
    require_main(&window)?;
    let custom = actions::trimmed(config.custom);
    actions::validate_allowlist(&custom)?;
    lock(&state.settings).change(&state.settings_path, |s| {
        s.commands = config.enabled;
        s.custom_commands = custom;
    })
}

/// The built-in checkboxes save on their own, so an unfinished custom row cannot block them.
#[tauri::command]
pub fn set_enabled_commands(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    enabled: EnabledCommands,
) -> Result<(), String> {
    require_main(&window)?;
    lock(&state.settings).change(&state.settings_path, |s| s.commands = enabled)
}

/// Stop button in the settings: ends a sound started by `command_play_sound` or a test.
#[tauri::command]
pub fn stop_sound(window: tauri::WebviewWindow) -> Result<(), String> {
    require_main(&window)?;
    os::sound::stop();
    Ok(())
}

/// Tells the user once per command and run that HA asked for something that is switched off.
fn warn_disabled(app: &AppHandle, name: &str) {
    static WARNED: Mutex<Vec<String>> = Mutex::new(Vec::new());
    {
        let mut warned = lock(&WARNED);
        if warned.iter().any(|w| w == name) {
            return;
        }
        warned.push(name.into());
    }
    show_notice(
        app,
        format!(
            "Home Assistant sent \"{name}\", but it is switched off. Turn it on under PC commands."
        ),
    );
}

/// Cancel button of the countdown toast.
#[tauri::command]
pub fn cancel_pending_command(app: AppHandle) {
    cancel_pending(&app);
}

pub(super) fn cancel_pending(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Some(cancel) = lock(&state.pending).take() {
        let _ = cancel.send(());
    }
}

/// Handles one `command_*` push from start to the result event.
pub async fn handle(app: AppHandle, name: String, data: Value) {
    let result = run(&app, &name, &data).await;
    match &result {
        Ok(()) => log::info!("command {name}: done"),
        Err(e) => log::warn!("command {name}: {e}"),
    }
    report(&app, &name, result).await;
}

async fn run(app: &AppHandle, name: &str, data: &Value) -> Result<(), String> {
    let state = app.state::<AppState>();
    let resolve = || {
        let s = lock(&state.settings);
        actions::resolve(name, data, &s.commands, &s.custom_commands)
    };
    let action = match resolve() {
        Ok(action) => action,
        Err(Rejection::Disabled) => {
            warn_disabled(app, name);
            return Err(Rejection::Disabled.to_string());
        }
        Err(e) => return Err(e.to_string()),
    };
    let key = actions::rate_key(name, &action, data);
    if action.is_rate_limited() && !lock(&state.rate_limit).allow(&key, Instant::now()) {
        return Err(Rejection::RateLimited.to_string());
    }
    if action == Action::ResendSensors {
        state.resend_sensors.store(true, Ordering::Relaxed);
        state.sensor_wake.notify_one();
        return Ok(());
    }
    match &action {
        Action::PlaySound(url) => {
            let _turn = sound_turn().await?;
            return play_sound(app, url).await;
        }
        Action::Speak {
            text,
            engine,
            language,
        } => {
            let _turn = sound_turn().await?;
            return speak(app, text, engine.clone(), language.as_deref()).await;
        }
        Action::StopSound => {
            os::sound::stop();
            return Ok(());
        }
        Action::KeepAwake | Action::AllowSleep => {
            let on = action == Action::KeepAwake;
            return os::awake::set(on).map_err(|e| e.to_string());
        }
        Action::AudioOutput(_)
        | Action::AudioInput(_)
        | Action::AppVolume { .. }
        | Action::Brightness(_) => {
            return tauri::async_runtime::spawn_blocking(move || match &action {
                Action::AudioInput(name) => os::audio_devices::set_default(Direction::Input, name),
                Action::AppVolume { name, level } => os::app_volume::set(name, *level),
                Action::AudioOutput(name) => {
                    os::audio_devices::set_default(Direction::Output, name)
                }
                Action::Brightness(level) => os::brightness::set(*level),
                _ => Ok(()),
            })
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string());
        }
        _ => {}
    }
    if action.is_destructive() {
        if !countdown(app, &action).await? {
            return Err("cancelled".into());
        }
        // Disconnected or switched off during the countdown.
        if lock(&state.conn).is_none() || resolve().is_err() {
            return Err("no longer allowed".into());
        }
    }
    tauri::async_runtime::spawn_blocking(move || os::command::execute(&action))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

/// Pushed sounds load one after the other. A flood of them ends here instead of filling the memory.
async fn sound_turn() -> Result<tokio::sync::MutexGuard<'static, ()>, String> {
    static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    tokio::time::timeout(Duration::from_secs(15), TURN.lock())
        .await
        .map_err(|_| Rejection::RateLimited.to_string())
}

/// Fetches the audio file from HA (same host only, size and type checked) and plays it.
pub(super) async fn play_sound(app: &AppHandle, url: &str) -> Result<(), String> {
    let (client, token, _) = conn_parts(app).ok_or("not connected")?;
    let audio = client
        .fetch_audio(&token, url)
        .await
        .map_err(|e| e.to_string())?;
    let dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join("sound");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(format!("play.{}", audio.extension()));
    super::settings::write_private(&file, &audio.bytes).map_err(|e| e.to_string())?;
    os::sound::play(&file).map_err(|e| e.to_string())
}

/// Lets HA turn the text into speech and plays the result.
pub(super) async fn speak(
    app: &AppHandle,
    text: &str,
    engine: Option<String>,
    language: Option<&str>,
) -> Result<(), String> {
    let (client, token, _) = conn_parts(app).ok_or("not connected")?;
    let engine = engine
        .or_else(|| tts::default_engine(&app.state::<AppState>().link.entities()))
        .ok_or("no text-to-speech engine found in Home Assistant")?;
    let path = tts::speech_path(&client, &token, &engine, text, language)
        .await
        .map_err(|e| e.to_string())?;
    play_sound(app, &path).await
}

/// True if the countdown ran out, false if the user cancelled.
async fn countdown(app: &AppHandle, action: &Action) -> Result<bool, String> {
    let (tx, rx) = oneshot::channel();
    let state = app.state::<AppState>();
    {
        let mut pending = lock(&state.pending);
        if pending.is_some() {
            return Err("another command is already waiting".into());
        }
        *pending = Some(tx);
    }
    let what = match action {
        Action::Restart => "Restarting",
        Action::Logoff => "Logging off",
        _ => "Shutting down",
    };
    show_countdown(app, format!("{what} in {} s", COUNTDOWN.as_secs()));
    // A dropped sender also counts as cancelled: the safe direction.
    let ran_out = tokio::select! {
        _ = tokio::time::sleep(COUNTDOWN) => true,
        _ = rx => false,
    };
    lock(&state.pending).take();
    clear_countdown(app);
    Ok(ran_out)
}

async fn report(app: &AppHandle, name: &str, result: Result<(), String>) {
    let error = result.as_ref().err().map(String::as_str);
    let sent = send_webhook(app, |id| {
        command_result_body(name, result.is_ok(), error, id)
    })
    .await;
    if let Err(e) = sent {
        log::warn!("could not report command result: {e}");
    }
}
