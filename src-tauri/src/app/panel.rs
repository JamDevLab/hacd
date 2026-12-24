//! Quick panel commands: layout, entities for the cards and card actions.

use super::AppState;
use super::notifications::conn_parts;
use super::util::{lock, require_main};
use crate::actions::{self, CustomAction};
use crate::ha::entities::Entity;
use crate::ha::printer;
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
pub async fn new_panel_card(
    app: AppHandle,
    entity_id: String,
    kind: Option<CardType>,
    taken: Vec<String>,
) -> Result<Card, String> {
    if kind != Some(CardType::Printer) {
        return panel::new_card(&entity_id, kind, &taken);
    }
    let (client, token, _) = conn_parts(&app).ok_or("not connected to Home Assistant")?;
    let (state, parts) = printer::find(client.base_url(), &token, &entity_id).await?;
    let mut card = panel::new_card(&state, kind, &taken)?;
    card.parts = parts;
    card.check()?;
    Ok(card)
}

/// Entities the cards can show. Empty while HA is not connected.
#[tauri::command]
pub fn get_panel_entities(state: State<'_, AppState>) -> Vec<Entity> {
    let layout = lock(&state.settings)
        .panel_layout
        .clone()
        .unwrap_or_default();
    // Targets of a printer are `number` entities, which no card shows on its own.
    let part = |id: &str| {
        layout
            .cards
            .iter()
            .any(|c| c.parts.values().any(|p| p == id))
    };
    let all = state.link.entities().into_iter();
    all.filter(|e| panel::panel_domain(&e.domain) || part(&e.entity_id))
        .collect()
}

/// Latest still of a camera or printer card as a data URL. Same rules as notification images: HA origin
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
        card.and_then(|c| match c.kind {
            CardType::Camera => panel::camera_path(&c.entity),
            CardType::Printer => panel::printer::picture_path(c, &state.link.entities()),
            _ => None,
        })
        .ok_or("no camera")?
    };
    let (client, token, _) = conn_parts(&app).ok_or("not connected to Home Assistant")?;
    let image = client
        .fetch_image(&token, &path, false)
        .await
        .map_err(|e| e.to_string())?;
    Ok(image.data_url())
}

/// `[unix seconds, value]` points of a sensor card's last `hours` from HA's history.
#[tauri::command]
pub async fn get_sensor_history(
    app: AppHandle,
    state: State<'_, AppState>,
    card_id: String,
) -> Result<Vec<[f64; 2]>, String> {
    let (entity, hours) = {
        let s = lock(&state.settings);
        let card = s.panel_layout.as_ref().and_then(|l| l.card(&card_id));
        card.filter(|c| c.kind == CardType::Sensor)
            .map(|c| (c.entity.clone(), c.hours))
            .ok_or("not a sensor card")?
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let path = crate::ha::history::path(&entity, now - i64::from(hours) * 3600, now)
        .ok_or("invalid entity")?;
    let (client, token, _) = conn_parts(&app).ok_or("not connected to Home Assistant")?;
    let body = client
        .get_json(&token, &path)
        .await
        .map_err(|e| e.to_string())?;
    Ok(crate::ha::history::points(&body))
}

/// Cover art of a media player card (see `Entity::picture`) as a data URL; same rules as camera images.
#[tauri::command]
pub async fn get_media_art(
    app: AppHandle,
    state: State<'_, AppState>,
    card_id: String,
) -> Result<Option<String>, String> {
    let entity = {
        let s = lock(&state.settings);
        let card = s.panel_layout.as_ref().and_then(|l| l.card(&card_id));
        card.filter(|c| c.kind == CardType::MediaPlayer)
            .map(|c| c.entity.clone())
            .ok_or("not a media player card")?
    };
    let picture = state
        .link
        .entities()
        .into_iter()
        .find(|e| e.entity_id == entity)
        .and_then(|e| e.picture().map(str::to_owned));
    let Some(path) = picture else {
        return Ok(None);
    };
    let (client, token, _) = conn_parts(&app).ok_or("not connected to Home Assistant")?;
    let image = client
        .fetch_image(&token, &path, false)
        .await
        .map_err(|e| e.to_string())?;
    Ok(Some(image.data_url()))
}

/// Cards that act on this PC and call no HA service. `None`: not such a card.
pub(super) fn run_local(
    app: &AppHandle,
    card: &Card,
    own: &[CustomAction],
) -> Option<Result<(), String>> {
    match card.kind {
        CardType::Assist => {
            super::overlay::open_async(app, super::overlay::Mode::Assist);
            Some(Ok(()))
        }
        CardType::Command => Some(
            actions::own_command(own, &card.command)
                .map_err(|_| format!("There is no own command \"{}\".", card.command))
                .and_then(|a| crate::os::command::execute(&a).map_err(|e| e.to_string())),
        ),
        _ => None,
    }
}

/// One click on a saved card. Only the card id, an action name and one value come from the UI.
#[tauri::command]
pub async fn panel_action(
    app: AppHandle,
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
        if let Some(done) = run_local(&app, card, &s.custom_commands) {
            return done;
        }
        panel::request(card, &action, value.as_ref())?
    };
    let link = state.link.clone();
    link.call_service(request).await
}
