//! Person card mini map: the UI sends a card id and a zoom, Rust finds the person's position,
//! fetches the 3x3 tiles around it and returns them as data URLs (the webview loads nothing itself).

use super::AppState;
use super::util::lock;
use crate::ha::tile_fetch::TileFetcher;
use crate::ha::tiles;
use crate::panel::CardType;
use base64::Engine;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

#[derive(Serialize)]
pub struct MapView {
    /// 3x3 tiles, row by row; `None` where a tile is missing or failed.
    tiles: Vec<Option<String>>,
    /// The person's position in pixels inside the 768 x 768 grid.
    x: f64,
    y: f64,
}

#[tauri::command]
pub async fn get_person_map(
    app: AppHandle,
    state: State<'_, AppState>,
    card_id: String,
    zoom: u8,
) -> Result<MapView, String> {
    let entity = {
        let s = lock(&state.settings);
        if !s.person_map {
            return Err("the map is switched off".into());
        }
        s.panel_layout
            .as_ref()
            .and_then(|l| l.card(&card_id))
            .filter(|c| c.kind == CardType::Person)
            .map(|c| c.entity.clone())
            .ok_or("not a person card")?
    };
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
    let grid = tiles::grid(lat, lon, zoom).ok_or("invalid position or zoom")?;
    let dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join("map-tiles");
    let fetcher = TileFetcher::new(dir)?;
    let loaded = futures_util::future::join_all(grid.tiles.iter().map(|t| async {
        let bytes = fetcher.tile((*t)?).await.ok()?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
        Some(format!("data:image/png;base64,{b64}"))
    }))
    .await;
    if loaded.iter().all(Option::is_none) {
        return Err("could not load the map".into());
    }
    Ok(MapView {
        tiles: loaded,
        x: grid.px.0,
        y: grid.px.1,
    })
}
