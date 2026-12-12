//! Quick panel commands: layout, entities for the cards and card actions.

use super::AppState;
use super::notifications::conn_parts;
use super::util::{lock, require_main};
use crate::ha::entities::Entity;
use crate::panel::{self, Card, CardType, PanelLayout};
use serde_json::Value;
use tauri::{AppHandle, State, WebviewWindow};

#[tauri::command]
pub fn get_panel_layout(state: State<'_, AppState>) -> PanelLayout {
    lock(&state.settings)
        .panel_layout
        .clone()
        .unwrap_or_default()
}

#[tauri::command]
pub fn set_panel_layout(
    window: WebviewWindow,
    state: State<'_, AppState>,
    layout: PanelLayout,
) -> Result<PanelLayout, String> {
    require_main(&window)?;
    let layout = layout.validated()?;
    let mut s = lock(&state.settings);
    s.set_layout(layout.clone());
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))?;
    Ok(layout)
}

/// A card for the editor with the default type and size for this entity.
#[tauri::command]
pub fn new_panel_card(
    entity_id: String,
    kind: Option<CardType>,
    taken: Vec<String>,
) -> Result<Card, String> {
    panel::new_card(&entity_id, kind, &taken)
}

/// Entities the cards can show. Empty while HA is not connected.
#[tauri::command]
pub fn get_panel_entities(state: State<'_, AppState>) -> Vec<Entity> {
    state
        .link
        .entities()
        .into_iter()
        .filter(|e| panel::panel_domain(&e.domain))
        .collect()
}

/// Latest still of a camera card as a data URL. Same rules as notification images: HA origin
/// only (`fetch_image`), image mime allowlist and size cap; no stream.
#[tauri::command]
pub async fn get_camera_image(
    app: AppHandle,
    state: State<'_, AppState>,
    card_id: String,
) -> Result<String, String> {
    let path = {
        let s = lock(&state.settings);
        let card = s.panel_layout.as_ref().and_then(|l| l.card(&card_id));
        card.filter(|c| c.kind == CardType::Camera)
            .and_then(|c| panel::camera_path(&c.entity))
            .ok_or("not a camera card")?
    };
    let (client, token, _) = conn_parts(&app).ok_or("not connected to Home Assistant")?;
    let image = client
        .fetch_image(&token, &path, false)
        .await
        .map_err(|e| e.to_string())?;
    Ok(image.data_url())
}

/// One click on a saved card. Only the card id, an action name and one value come from the UI.
#[tauri::command]
pub async fn panel_action(
    state: State<'_, AppState>,
    card_id: String,
    action: String,
    value: Option<Value>,
) -> Result<(), String> {
    let request = {
        let s = lock(&state.settings);
        let card = s
            .panel_layout
            .as_ref()
            .and_then(|l| l.card(&card_id))
            .ok_or("unknown card")?;
        panel::request(card, &action, value.as_ref())?
    };
    let link = state.link.clone();
    link.call_service(request).await
}
