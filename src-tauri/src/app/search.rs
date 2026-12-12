//! Which entities the search overlay lists (`search_domains` and the entity filter).

use super::AppState;
use super::util::lock;
use crate::ha::entities::{Entity, SUPPORTED_DOMAINS, toggle_service};
use crate::ha::entity_filter::{FilterMode, allows};
use serde::{Deserialize, Serialize};
use tauri::State;

/// Keeps entities whose domain is selected and that pass the entity filter; favorites always
/// stay. Empty `domains` keeps all domains.
fn filter(
    all: Vec<Entity>,
    domains: &[String],
    favorites: &[String],
    (mode, patterns): (FilterMode, &[String]),
) -> Vec<Entity> {
    all.into_iter()
        .filter(|e| {
            favorites.contains(&e.entity_id)
                || ((domains.is_empty() || domains.contains(&e.domain))
                    && allows(mode, patterns, &e.entity_id))
        })
        .collect()
}

#[derive(Serialize, Deserialize)]
pub struct SearchFilter {
    mode: FilterMode,
    entities: Vec<String>,
}

#[tauri::command]
pub fn get_search_filter(state: State<'_, AppState>) -> SearchFilter {
    let s = lock(&state.settings);
    SearchFilter {
        mode: s.search_filter_mode,
        entities: s.search_filter_entities.clone(),
    }
}

#[tauri::command]
pub fn set_search_filter(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    filter: SearchFilter,
) -> Result<(), String> {
    super::util::require_main(&window)?;
    let mut s = lock(&state.settings);
    s.search_filter_mode = filter.mode;
    s.search_filter_entities = filter
        .entities
        .into_iter()
        .map(|e| e.trim().to_string())
        .filter(|e| !e.is_empty())
        .collect();
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

#[tauri::command]
pub fn get_search_domains(state: State<'_, AppState>) -> Vec<String> {
    lock(&state.settings).search_domains.clone()
}

#[tauri::command]
pub fn set_search_domains(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    domains: Vec<String>,
) -> Result<(), String> {
    super::util::require_main(&window)?;
    if let Some(d) = domains
        .iter()
        .find(|d| !SUPPORTED_DOMAINS.contains(&d.as_str()))
    {
        return Err(format!("\"{d}\" is not a supported domain."));
    }
    let mut s = lock(&state.settings);
    s.search_domains = domains;
    s.save(&state.settings_path)
        .map_err(|e| format!("could not save settings: {e}"))
}

/// Entities for the overlay: supported ones, narrowed by the search domains.
#[tauri::command]
pub fn get_search_entities(state: State<'_, AppState>) -> Vec<Entity> {
    let (domains, favorites, mode, patterns) = {
        let s = lock(&state.settings);
        (
            s.search_domains.clone(),
            s.favorites.clone(),
            s.search_filter_mode,
            s.search_filter_entities.clone(),
        )
    };
    let all = state
        .link
        .entities()
        .into_iter()
        .filter(|e| toggle_service(&e.entity_id).is_some())
        .collect();
    filter(all, &domains, &favorites, (mode, &patterns))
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
            attrs: Default::default(),
            updated: None,
        }
    }

    const OFF: (FilterMode, &[String]) = (FilterMode::Off, &[]);

    fn ids(v: Vec<Entity>) -> Vec<String> {
        v.into_iter().map(|e| e.entity_id).collect()
    }

    #[test]
    fn empty_domains_keep_everything() {
        let all = vec![e("light.a"), e("switch.b")];
        assert_eq!(ids(filter(all, &[], &[], OFF)), ["light.a", "switch.b"]);
    }

    #[test]
    fn selected_domains_and_favorites_stay() {
        let all = vec![e("light.a"), e("switch.b"), e("fan.c")];
        let out = filter(all, &["light".into()], &["fan.c".into()], OFF);
        assert_eq!(ids(out), ["light.a", "fan.c"]);
    }

    #[test]
    fn entity_filter_applies_but_favorites_stay() {
        let all = vec![e("light.a"), e("light.b"), e("switch.c")];
        let list = ["light.*".to_string()];
        let hide = filter(
            all.clone(),
            &[],
            &["light.b".into()],
            (FilterMode::Hide, &list),
        );
        assert_eq!(ids(hide), ["light.b", "switch.c"]);
        let only = filter(all, &[], &[], (FilterMode::Only, &list));
        assert_eq!(ids(only), ["light.a", "light.b"]);
    }
}
