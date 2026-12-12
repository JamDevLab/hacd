//! Person card map: the UI asks for the person's position and for the tiles it currently shows;
//! Rust fetches them (cache, fixed OSM host) and returns data URLs, so the webview loads nothing itself.

use super::AppState;
use super::notifications::conn_parts;
use super::util::lock;
use crate::ha::entities::Entity;
use crate::ha::tile_fetch::TileFetcher;
use crate::ha::tiles;
use crate::panel::CardType;
use base64::Engine;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

/// A viewport needs at most a handful of tiles; this bounds what one call may fetch.
const MAX_TILES: usize = 25;

#[derive(Serialize)]
pub struct Position {
    /// Fractions of the world map, see `tiles::world`.
    x: f64,
    y: f64,
    /// GPS accuracy radius in metres, when HA reports one.
    accuracy_m: Option<f64>,
}

fn require_on(state: &AppState) -> Result<(), String> {
    lock(&state.settings)
        .person_map
        .then_some(())
        .ok_or_else(|| "the map is switched off".into())
}

/// The live entity of a person card.
fn person(state: &AppState, card_id: &str) -> Result<Entity, String> {
    let id = lock(&state.settings)
        .panel_layout
        .as_ref()
        .and_then(|l| l.card(card_id))
        .filter(|c| c.kind == CardType::Person)
        .map(|c| c.entity.clone())
        .ok_or("not a person card")?;
    state
        .link
        .entities()
        .into_iter()
        .find(|e| e.entity_id == id)
        .ok_or_else(|| "unknown person".into())
}

#[tauri::command]
pub fn get_person_position(
    state: State<'_, AppState>,
    card_id: String,
) -> Result<Position, String> {
    require_on(&state)?;
    let e = person(&state, &card_id)?;
    let num = |k: &str| e.attrs.get(k).and_then(|v| v.as_f64());
    let (x, y) = tiles::world(
        num("latitude").ok_or("no location")?,
        num("longitude").ok_or("no location")?,
    )
    .ok_or("invalid position")?;
    Ok(Position {
        x,
        y,
        accuracy_m: num("gps_accuracy").filter(|a| *a > 0.0),
    })
}

/// The person's HA picture as a data URL (same rules as notification images: HA origin only).
#[tauri::command]
pub async fn get_person_avatar(
    app: AppHandle,
    state: State<'_, AppState>,
    card_id: String,
) -> Result<Option<String>, String> {
    require_on(&state)?;
    let e = person(&state, &card_id)?;
    let Some(path) = e.attrs.get("entity_picture").and_then(|v| v.as_str()) else {
        return Ok(None);
    };
    let (client, token, _) = conn_parts(&app).ok_or("not connected to Home Assistant")?;
    let image = client
        .fetch_image(&token, path, false)
        .await
        .map_err(|e| e.to_string())?;
    Ok(Some(image.data_url()))
}

/// PNG data URLs for the given `(x, y)` tiles at one zoom; `None` where a tile does not exist or failed.
#[tauri::command]
pub async fn get_map_tiles(
    app: AppHandle,
    state: State<'_, AppState>,
    zoom: u8,
    tiles: Vec<(u32, u32)>,
) -> Result<Vec<Option<String>>, String> {
    require_on(&state)?;
    if tiles.len() > MAX_TILES {
        return Err("too many tiles".into());
    }
    let dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join("map-tiles");
    let fetcher = &TileFetcher::new(dir)?;
    Ok(
        futures_util::future::join_all(tiles.iter().map(|&(x, y)| async move {
            let bytes = fetcher.tile(tiles::tile(zoom, x, y)?).await.ok()?;
            Some(format!(
                "data:image/png;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(bytes)
            ))
        }))
        .await,
    )
}
