//! Favorites (derived from the quick panel cards, see `Settings::favorites`) and the shared "switch this entity" command.

use super::AppState;
use super::util::lock;
use tauri::State;

#[tauri::command]
pub fn get_favorites(state: State<'_, AppState>) -> Vec<String> {
    lock(&state.settings).favorites.clone()
}

/// Same service as a hotkey press; only supported domains are accepted.
#[tauri::command]
pub async fn toggle_entity(state: State<'_, AppState>, entity_id: String) -> Result<(), String> {
    let link = state.link.clone();
    link.toggle(&entity_id).await
}
