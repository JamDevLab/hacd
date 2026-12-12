//! Person card map: the UI asks for the person's position and for the tiles it currently shows;
//! Rust fetches them (cache, fixed OSM host) and returns data URLs, so the webview loads nothing itself.

use super::AppState;
use super::util::lock;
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
}

fn require_on(state: &AppState) -> Result<(), String> {
    lock(&state.settings)
        .person_map
        .then_some(())
        .ok_or_else(|| "the map is switched off".into())
}

#[tauri::command]
pub fn get_person_position(
    state: State<'_, AppState>,
    card_id: String,
) -> Result<Position, String> {
    require_on(&state)?;
    let entity = lock(&state.settings)
        .panel_layout
        .as_ref()
        .and_then(|l| l.card(&card_id))
        .filter(|c| c.kind == CardType::Person)
        .map(|c| c.entity.clone())
        .ok_or("not a person card")?;
    let coords = |e: &crate::ha::entities::Entity| {
        Some((
            e.attrs.get("latitude")?.as_f64()?,
            e.attrs.get("longitude")?.as_f64()?,
        ))
    };
    let (lat, lon) = state
        .link
        .entities()
        .iter()
        .find(|e| e.entity_id == entity)
        .and_then(coords)
        .ok_or("no location")?;
    let (x, y) = tiles::world(lat, lon).ok_or("invalid position")?;
    Ok(Position { x, y })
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
