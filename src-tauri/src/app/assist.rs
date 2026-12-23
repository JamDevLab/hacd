//! IPC for the Assist box in the overlay window.

use super::windows::OVERLAY_WINDOW;
use crate::ha::assist::{Answer, MAX_TEXT, body, parse};
use std::time::Duration;
use tauri::{AppHandle, WebviewWindow};

/// Generous: a sentence can start a script that HA waits for.
const TIMEOUT: Duration = Duration::from_secs(60);

#[tauri::command]
pub async fn ask_assist(
    window: WebviewWindow,
    app: AppHandle,
    text: String,
    conversation_id: Option<String>,
) -> Result<Answer, String> {
    if window.label() != OVERLAY_WINDOW {
        return Err("not allowed from this window".into());
    }
    let text = text.trim();
    if text.is_empty() || text.chars().count() > MAX_TEXT {
        return Err(format!("1 to {MAX_TEXT} characters"));
    }
    let (client, _, webhook_id) = super::notifications::conn_parts(&app).ok_or("not connected")?;
    let language = if crate::os::locale::is_german() {
        "de"
    } else {
        "en"
    };
    let body = body(text, language, conversation_id.as_deref());
    let result = client.webhook_within(&webhook_id, &body, TIMEOUT).await;
    let answer = parse(&result.map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    if super::voice::speaks(&app) && !answer.text.is_empty() {
        let (app, text) = (app.clone(), answer.text.clone());
        super::voice::read_aloud(&app.clone(), async move {
            super::commands::speak(&app, &text, None, None).await
        });
    }
    Ok(answer)
}
