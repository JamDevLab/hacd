//! Which entity domains the search overlay lists (setting `search_domains`).

use super::AppState;
use crate::ha::entities::{Entity, SUPPORTED_DOMAINS, toggle_service};
use tauri::State;

/// Keeps entities whose domain is selected; favorites always stay. Empty `domains` keeps all.
fn filter(all: Vec<Entity>, domains: &[String], favorites: &[String]) -> Vec<Entity> {
    if domains.is_empty() {
        return all;
    }
    all.into_iter()
        .filter(|e| domains.contains(&e.domain) || favorites.contains(&e.entity_id))
        .collect()
}

#[tauri::command]
pub fn get_search_domains(state: State<'_, AppState>) -> Vec<String> {
    state.settings.lock().unwrap().search_domains.clone()
}

#[tauri::command]
pub fn set_search_domains(state: State<'_, AppState>, domains: Vec<String>) -> Result<(), String> {
    if let Some(d) = domains
        .iter()
        .find(|d| !SUPPORTED_DOMAINS.contains(&d.as_str()))
    {
        return Err(format!("\"{d}\" is not a supported domain."));
    }
    let mut s = state.settings.lock().unwrap();
    s.search_domains = domains;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

/// Entities for the overlay: supported ones, narrowed by the search domains.
#[tauri::command]
pub fn get_search_entities(state: State<'_, AppState>) -> Vec<Entity> {
    let (domains, favorites) = {
        let s = state.settings.lock().unwrap();
        (s.search_domains.clone(), s.favorites.clone())
    };
    let all = state
        .link
        .entities()
        .into_iter()
        .filter(|e| toggle_service(&e.entity_id).is_some())
        .collect();
    filter(all, &domains, &favorites)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(id: &str) -> Entity {
        Entity {
            entity_id: id.into(),
            domain: crate::ha::entities::domain(id).into(),
            state: String::new(),
            name: id.into(),
            icon: None,
        }
    }

    fn ids(v: Vec<Entity>) -> Vec<String> {
        v.into_iter().map(|e| e.entity_id).collect()
    }

    #[test]
    fn empty_domains_keep_everything() {
        let all = vec![e("light.a"), e("switch.b")];
        assert_eq!(ids(filter(all, &[], &[])), ["light.a", "switch.b"]);
    }

    #[test]
    fn selected_domains_and_favorites_stay() {
        let all = vec![e("light.a"), e("switch.b"), e("fan.c")];
        let out = filter(all, &["light".into()], &["fan.c".into()]);
        assert_eq!(ids(out), ["light.a", "fan.c"]);
    }
}
