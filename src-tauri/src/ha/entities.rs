//! Entity store fed by the `subscribe_entities` events (compressed shape, see
//! docs/research/ha-protocol.md section 3). Keeps only what the hotkey picker needs.

use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Entity {
    pub entity_id: String,
    pub domain: String,
    pub state: String,
    /// `friendly_name`, or the entity id if HA has none.
    pub name: String,
    /// `mdi:...` as sent by HA; absent when the entity has no custom icon.
    pub icon: Option<String>,
}

#[derive(Debug, Default)]
pub struct Entities(BTreeMap<String, Entity>);

impl Entities {
    /// Applies one event: `a` adds, `c` changes (`+` merges, `-` removes attributes), `r` removes.
    pub fn apply(&mut self, event: &Value) {
        for (id, e) in event["a"].as_object().into_iter().flatten() {
            self.0.insert(id.clone(), entity_from(id, e));
        }
        for (id, diff) in event["c"].as_object().into_iter().flatten() {
            let Some(entity) = self.0.get_mut(id) else {
                continue;
            };
            if let Some(s) = diff["+"]["s"].as_str() {
                entity.state = s.into();
            }
            if let Some(n) = diff["+"]["a"]["friendly_name"].as_str() {
                entity.name = n.into();
            }
            if let Some(i) = diff["+"]["a"]["icon"].as_str() {
                entity.icon = Some(i.into());
            }
            for removed in diff["-"]["a"].as_array().into_iter().flatten() {
                match removed.as_str() {
                    Some("friendly_name") => entity.name = id.clone(),
                    Some("icon") => entity.icon = None,
                    _ => {}
                }
            }
        }
        for id in event["r"].as_array().into_iter().flatten() {
            if let Some(id) = id.as_str() {
                self.0.remove(id);
            }
        }
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// All entities, sorted by name (case-insensitive).
    pub fn list(&self) -> Vec<Entity> {
        let mut all: Vec<Entity> = self.0.values().cloned().collect();
        all.sort_by_cached_key(|e| (e.name.to_lowercase(), e.entity_id.clone()));
        all
    }
}

fn entity_from(id: &str, e: &Value) -> Entity {
    Entity {
        entity_id: id.into(),
        domain: domain(id).into(),
        state: e["s"].as_str().unwrap_or_default().into(),
        name: e["a"]["friendly_name"].as_str().unwrap_or(id).into(),
        icon: e["a"]["icon"].as_str().map(Into::into),
    }
}

pub fn domain(entity_id: &str) -> &str {
    entity_id.split_once('.').map_or("", |(d, _)| d)
}

/// Every domain `toggle_service` supports, in the order the search settings list them.
pub const SUPPORTED_DOMAINS: [&str; 11] = [
    "light",
    "switch",
    "fan",
    "input_boolean",
    "automation",
    "cover",
    "media_player",
    "scene",
    "script",
    "button",
    "input_button",
];

/// The one service a hotkey calls for this entity: `(domain, service)`. Fixed table, HA never
/// chooses what runs; `None` means the domain is not supported.
pub fn toggle_service(entity_id: &str) -> Option<(&'static str, &'static str)> {
    Some(match domain(entity_id) {
        "light" => ("light", "toggle"),
        "switch" => ("switch", "toggle"),
        "fan" => ("fan", "toggle"),
        "input_boolean" => ("input_boolean", "toggle"),
        "automation" => ("automation", "toggle"),
        "cover" => ("cover", "toggle"),
        "media_player" => ("media_player", "media_play_pause"),
        "scene" => ("scene", "turn_on"),
        "script" => ("script", "turn_on"),
        "button" => ("button", "press"),
        "input_button" => ("input_button", "press"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn store(event: Value) -> Entities {
        let mut s = Entities::default();
        s.apply(&event);
        s
    }

    fn initial() -> Value {
        json!({"a": {
            "light.desk": {"s": "off", "a": {"friendly_name": "Desk", "icon": "mdi:lamp"}, "c": "01", "lc": 1.0},
            "sun.sun": {"s": "above_horizon", "a": {}, "c": "02", "lc": 1.0}
        }})
    }

    #[test]
    fn add_reads_state_name_icon_and_falls_back_to_id() {
        let list = store(initial()).list();
        assert_eq!(list[0].entity_id, "light.desk");
        assert_eq!(list[0].name, "Desk");
        assert_eq!(list[0].icon.as_deref(), Some("mdi:lamp"));
        assert_eq!(list[0].domain, "light");
        assert_eq!(list[1].name, "sun.sun");
        assert_eq!(list[1].icon, None);
    }

    #[test]
    fn change_updates_state_and_merges_attributes() {
        let mut s = store(initial());
        s.apply(&json!({"c": {"light.desk": {"+": {"s": "on", "a": {"friendly_name": "Desk lamp"}, "lu": 2.0}}}}));
        let e = &s.list()[0];
        assert_eq!((e.state.as_str(), e.name.as_str()), ("on", "Desk lamp"));
        assert_eq!(
            e.icon.as_deref(),
            Some("mdi:lamp"),
            "untouched attribute stays"
        );
    }

    #[test]
    fn change_removes_attributes() {
        let mut s = store(initial());
        s.apply(
            &json!({"c": {"light.desk": {"-": {"a": ["icon", "friendly_name", "brightness"]}}}}),
        );
        let e = &s.list()[0];
        assert_eq!(e.icon, None);
        assert_eq!(e.name, "light.desk");
    }

    #[test]
    fn remove_deletes_and_unknown_change_is_ignored() {
        let mut s = store(initial());
        s.apply(&json!({"c": {"light.ghost": {"+": {"s": "on"}}}, "r": ["light.desk"]}));
        let list = s.list();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].entity_id, "sun.sun");
    }

    #[test]
    fn list_is_sorted_by_name_ignoring_case() {
        let s = store(json!({"a": {
            "light.b": {"s": "on", "a": {"friendly_name": "bravo"}},
            "light.a": {"s": "on", "a": {"friendly_name": "Charlie"}},
            "light.c": {"s": "on", "a": {"friendly_name": "Alpha"}}
        }}));
        let names: Vec<_> = s.list().into_iter().map(|e| e.name).collect();
        assert_eq!(names, ["Alpha", "bravo", "Charlie"]);
    }

    #[test]
    fn toggle_service_maps_supported_domains_only() {
        let cases = [
            ("light.desk", ("light", "toggle")),
            ("switch.x", ("switch", "toggle")),
            ("fan.x", ("fan", "toggle")),
            ("input_boolean.x", ("input_boolean", "toggle")),
            ("automation.x", ("automation", "toggle")),
            ("cover.x", ("cover", "toggle")),
            ("media_player.x", ("media_player", "media_play_pause")),
            ("scene.x", ("scene", "turn_on")),
            ("script.x", ("script", "turn_on")),
            ("button.x", ("button", "press")),
            ("input_button.x", ("input_button", "press")),
        ];
        for (id, expected) in cases {
            assert_eq!(toggle_service(id), Some(expected), "{id}");
        }
        for d in SUPPORTED_DOMAINS {
            assert!(toggle_service(&format!("{d}.x")).is_some(), "{d}");
        }
        for id in ["sun.sun", "lock.door", "light", ""] {
            assert_eq!(toggle_service(id), None, "{id}");
        }
    }
}
