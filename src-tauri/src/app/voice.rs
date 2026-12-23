//! Speaking to Assist: one recording at a time, started by the hotkey or the microphone button, shown in the overlay.
//! Closing the overlay ends the recording and the question.

use super::AppState;
use super::overlay::{self, Mode};
use super::util::lock;
use super::windows::OVERLAY_WINDOW;
use crate::ha::assist::Answer;
use crate::ha::voice::{Question, ask};
use crate::os::mic::{self, Recording, Stop};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use tokio::sync::oneshot;

/// A key held longer than this is push-to-talk; after a short press HA notices the end of the sentence.
const HOLD: Duration = Duration::from_millis(500);
/// Tells the open overlay to pick up the recording the hotkey started.
const EVENT_VOICE: &str = "voice-start";
/// The answer is on screen, but could not be read aloud.
const EVENT_SPEECH_FAILED: &str = "speech-failed";

struct Current {
    stop: Stop,
    started: Instant,
    /// Recorded since the key press, because the window needs a moment to load.
    waiting: Option<Recording>,
    /// Dropped with `Current`, which ends a running question.
    cancel: Option<oneshot::Sender<()>>,
}

static CURRENT: Mutex<Option<Current>> = Mutex::new(None);

/// Starts recording, unless a question is running already.
fn start() -> Result<bool, String> {
    let mut current = lock(&CURRENT);
    if current.is_some() {
        return Ok(false);
    }
    let recording = mic::record().map_err(|e| e.to_string())?;
    *current = Some(Current {
        stop: recording.stopper(),
        started: Instant::now(),
        waiting: Some(recording),
        cancel: None,
    });
    Ok(true)
}

fn stop() {
    if let Some(c) = lock(&CURRENT).as_ref() {
        c.stop.stop();
    }
}

/// Ends everything, also a question that HA is still working on.
pub fn cancel() {
    if let Some(c) = lock(&CURRENT).take() {
        c.stop.stop();
    }
}

/// Hotkey down: talk, or end the sentence that is being recorded. Runs off the main thread like every overlay.
pub fn key_down(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        match start() {
            Ok(true) => {}
            Ok(false) => return stop(),
            // The window asks again and shows the error.
            Err(e) => log::warn!("voice: {e}"),
        }
        if app.get_webview_window(OVERLAY_WINDOW).is_some() {
            let _ = app.emit_to(OVERLAY_WINDOW, EVENT_VOICE, ());
        } else {
            if let Err(e) = overlay::toggle(&app, Mode::Voice) {
                log::error!("could not open overlay: {e}");
                // Nobody would pick up the recording, and the key would only try to end it.
                cancel();
            }
        }
    });
}

/// Hotkey up: ends the sentence if the key was held.
pub fn key_up() {
    if let Some(c) = lock(&CURRENT).as_ref()
        && c.started.elapsed() >= HOLD
    {
        c.stop.stop();
    }
}

fn require_overlay(window: &WebviewWindow) -> Result<(), String> {
    if window.label() == OVERLAY_WINDOW {
        Ok(())
    } else {
        Err("not allowed from this window".into())
    }
}

pub fn speaks(app: &AppHandle) -> bool {
    lock(&app.state::<AppState>().settings).assist_speak
}

/// Runs beside the answer, so the text is on screen before the sound is loaded.
pub fn read_aloud(
    app: &AppHandle,
    speech: impl Future<Output = Result<(), String>> + Send + 'static,
) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = speech.await {
            log::warn!("assist answer: {e}");
            let _ = app.emit_to(OVERLAY_WINDOW, EVENT_SPEECH_FAILED, e);
        }
    });
}

/// Records (or takes over what the hotkey recorded), asks HA and plays the answer if wanted.
#[tauri::command]
pub async fn ask_by_voice(
    window: WebviewWindow,
    app: AppHandle,
    conversation_id: Option<String>,
    on_heard: Channel<String>,
) -> Result<Answer, String> {
    require_overlay(&window)?;
    let started = tauri::async_runtime::spawn_blocking(start).await;
    started.map_err(|e| e.to_string())??;
    let (cancel, cancelled) = oneshot::channel();
    let recording = {
        let mut current = lock(&CURRENT);
        let c = current.as_mut().ok_or("cancelled")?;
        let recording = c.waiting.take().ok_or("already listening")?;
        c.cancel = Some(cancel);
        recording
    };
    let speak = speaks(&app);
    let result = tokio::select! {
        result = run(&app, recording, conversation_id, speak, on_heard) => result,
        _ = cancelled => return Err("cancelled".into()),
    };
    // Not `cancel()`: a new question may only start once this one is gone.
    lock(&CURRENT).take();
    result
}

async fn run(
    app: &AppHandle,
    recording: Recording,
    conversation_id: Option<String>,
    speak: bool,
    on_heard: Channel<String>,
) -> Result<Answer, String> {
    let (client, token, _) = super::notifications::conn_parts(app).ok_or("not connected")?;
    let question = Question {
        sample_rate: recording.sample_rate,
        audio: recording.audio,
        conversation_id,
        speak,
    };
    let heard = move |text| {
        let _ = on_heard.send(text);
    };
    let reply = ask(client.base_url(), &token, question, heard).await?;
    let player = app.clone();
    read_aloud(app, async move {
        match reply.speech? {
            Some(url) => super::commands::play_sound(&player, &url).await,
            None => Ok(()),
        }
    });
    Ok(reply.answer)
}

/// The microphone button while listening: the sentence is complete.
#[tauri::command]
pub fn stop_listening(window: WebviewWindow) -> Result<(), String> {
    require_overlay(&window)?;
    stop();
    Ok(())
}

#[tauri::command]
pub fn get_assist_speak(state: State<'_, AppState>) -> bool {
    lock(&state.settings).assist_speak
}

#[tauri::command]
pub fn set_assist_speak(
    window: WebviewWindow,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), String> {
    require_overlay(&window)?;
    if !enabled {
        crate::os::sound::stop();
    }
    let mut s = lock(&state.settings);
    s.assist_speak = enabled;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}
