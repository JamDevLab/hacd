//! Favorite entities (overview, quick panel, overlay) and the shared "switch this entity" command.

use super::AppState;
use super::util::lock;
use crate::ha::entities::toggle_service;
use std::collections::HashSet;
use tauri::State;

const MAX_FAVORITES: usize = 12;

fn validate(ids: &[String]) -> Result<(), String> {
    if ids.len() > MAX_FAVORITES {
        return Err(format!("At most {MAX_FAVORITES} favorites."));
    }
    let mut seen = HashSet::new();
    for id in ids {
        if toggle_service(id).is_none() {
            return Err(format!("\"{id}\" is not a supported entity."));
        }
        if !seen.insert(id) {
            return Err(format!("\"{id}\" is listed twice."));
        }
    }
    Ok(())
}

#[tauri::command]
pub fn get_favorites(state: State<'_, AppState>) -> Vec<String> {
    lock(&state.settings).favorites.clone()
}

#[tauri::command]
pub fn set_favorites(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    favorites: Vec<String>,
) -> Result<(), String> {
    super::util::require_main(&window)?;
    validate(&favorites)?;
    let mut s = lock(&state.settings);
    s.favorites = favorites;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

/// Same service as a hotkey press; only supported domains are accepted.
#[tauri::command]
pub async fn toggle_entity(state: State<'_, AppState>, entity_id: String) -> Result<(), String> {
    let link = state.link.clone();
    link.toggle(&entity_id).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn accepts_supported_domains_and_empty_list() {
        assert!(validate(&[]).is_ok());
        assert!(validate(&ids(&["light.desk", "scene.movie", "button.bell"])).is_ok());
    }

    #[test]
    fn rejects_unsupported_domain_and_duplicates() {
        assert!(
            validate(&ids(&["sun.sun"]))
                .unwrap_err()
                .contains("not a supported")
        );
        assert!(
            validate(&ids(&["light.a", "light.a"]))
                .unwrap_err()
                .contains("twice")
        );
    }

    #[test]
    fn rejects_more_than_twelve() {
        let many: Vec<String> = (0..13).map(|i| format!("light.l{i}")).collect();
        assert!(validate(&many).unwrap_err().contains("At most 12"));
        assert!(validate(&many[..12]).is_ok());
    }
}
