//! Entity store fed by the `subscribe_entities` events (compressed shape, see
//! docs/research/ha-protocol.md section 3). Keeps only what the hotkey picker needs.

use super::geo;
use serde::Serialize;
use serde_json::{Map, Value};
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
    /// Only the attributes in `KEPT_ATTRS`, as sent by HA.
    pub attrs: Map<String, Value>,
    /// `last_updated` as epoch seconds (the newer of `lu` and `lc`), when HA sent one.
    pub updated: Option<f64>,
}

/// Attributes the quick panel cards read (names from HA core: light, cover, climate, person).
const KEPT_ATTRS: [&str; 41] = [
    "brightness",
    "hs_color",
    "rgb_color",
    "supported_color_modes",
    "current_position",
    "temperature",
    "current_temperature",
    "hvac_modes",
    "min_temp",
    "max_temp",
    "target_temp_step",
    "hvac_action",
    "latitude",
    "longitude",
    "fan_mode",
    "fan_modes",
    "swing_mode",
    "swing_modes",
    "preset_mode",
    "preset_modes",
    "current_humidity",
    "entity_picture",
    "entity_picture_local",
    "gps_accuracy",
    "target_temp_low",
    "target_temp_high",
    "media_title",
    "media_artist",
    "media_position",
    "media_duration",
    "media_position_updated_at",
    "volume_level",
    "is_volume_muted",
    "supported_features",
    "battery_level",
    "humidity",
    "min_humidity",
    "max_humidity",
    "wind_speed",
    "temperature_unit",
    "unit_of_measurement",
];

#[derive(Debug, Default)]
pub struct Entities(BTreeMap<String, Entity>);

impl Entity {
    /// Path of the picture on HA itself. For covers from the internet `entity_picture` is the
    /// external address, which we do not load, and HA adds its own copy as `entity_picture_local`.
    pub fn picture(&self) -> Option<&str> {
        ["entity_picture_local", "entity_picture"]
            .iter()
            .find_map(|k| self.attrs.get(*k)?.as_str())
    }
}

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
            entity.attrs.extend(kept_attrs(&diff["+"]["a"]));
            entity.updated = updated(&diff["+"]).or(entity.updated);
            for removed in diff["-"]["a"].as_array().into_iter().flatten() {
                match removed.as_str() {
                    Some("friendly_name") => entity.name = id.clone(),
                    Some("icon") => entity.icon = None,
                    Some(k) => {
                        entity.attrs.remove(k);
                    }
                    None => {}
                }
            }
        }
        for id in event["r"].as_array().into_iter().flatten() {
            if let Some(id) = id.as_str() {
                self.0.remove(id);
            }
        }
    }

    /// A router or the app itself reports "home" without coordinates, and HA prefers such a
    /// tracker over the phone's GPS. The person is at home, so the map can show that place.
    fn place_at_home(&self, all: &mut [Entity]) {
        let Some((lat, lon)) = self.0.get("zone.home").and_then(coords) else {
            return;
        };
        for e in all.iter_mut() {
            if e.domain == "person" && e.state == "home" && coords(e).is_none() {
                e.attrs.insert("latitude".into(), lat.into());
                e.attrs.insert("longitude".into(), lon.into());
            }
        }
    }

    /// Persons with coordinates get `distance_home_m` (metres to `zone.home`), computed here so the UI stays display-only.
    fn add_home_distance(&self, all: &mut [Entity]) {
        let Some(home) = self.0.get("zone.home").and_then(coords) else {
            return;
        };
        for e in all.iter_mut().filter(|e| e.domain == "person") {
            if let Some(p) = coords(e) {
                e.attrs.insert(
                    "distance_home_m".into(),
                    geo::distance_m(home, p).round().into(),
                );
            }
        }
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn state(&self, entity_id: &str) -> Option<String> {
        self.0.get(entity_id).map(|e| e.state.clone())
    }

    pub fn get(&self, entity_id: &str) -> Option<Entity> {
        self.0.get(entity_id).cloned()
    }

    /// All entities, sorted by name (case-insensitive).
    pub fn list(&self) -> Vec<Entity> {
        let mut all: Vec<Entity> = self.0.values().cloned().collect();
        // In this order: the home zone is no measured position, so it gives no distance.
        self.add_home_distance(&mut all);
        self.place_at_home(&mut all);
        all.sort_by_cached_key(|e| (e.name.to_lowercase(), e.entity_id.clone()));
        all
    }
}

fn coords(e: &Entity) -> Option<(f64, f64)> {
    Some((
        e.attrs.get("latitude")?.as_f64()?,
        e.attrs.get("longitude")?.as_f64()?,
    ))
}

fn entity_from(id: &str, e: &Value) -> Entity {
    Entity {
        entity_id: id.into(),
        domain: domain(id).into(),
        state: e["s"].as_str().unwrap_or_default().into(),
        name: e["a"]["friendly_name"].as_str().unwrap_or(id).into(),
        icon: e["a"]["icon"].as_str().map(Into::into),
        attrs: kept_attrs(&e["a"]).collect(),
        updated: updated(e),
    }
}

/// HA omits `lu` when it equals `lc`, so the newer of the two present values is the update time.
fn updated(e: &Value) -> Option<f64> {
    [e["lu"].as_f64(), e["lc"].as_f64()]
        .into_iter()
        .flatten()
        .reduce(f64::max)
}

fn kept_attrs(attrs: &Value) -> impl Iterator<Item = (String, Value)> + '_ {
    KEPT_ATTRS
        .into_iter()
        .filter_map(|k| Some((k.to_string(), attrs.get(k)?.clone())))
}

/// HA's entity id shape: `domain.object_id`, lowercase letters, digits and `_` only.
pub fn is_entity_id(id: &str) -> bool {
    let part = |p: &str| {
        !p.is_empty()
            && !p.starts_with('_')
            && !p.ends_with('_')
            && p.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    };
    id.split_once('.').is_some_and(|(d, o)| part(d) && part(o)) && !id.contains("__")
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
    fn person_gets_distance_to_home() {
        let s = store(json!({"a": {
            "zone.home": {"s": "0", "a": {"latitude": 52.52, "longitude": 13.405}},
            "person.a": {"s": "not_home", "a": {"latitude": 53.551, "longitude": 9.994}},
            "person.b": {"s": "unknown", "a": {}},
            "person.c": {"s": "home", "a": {}}
        }}));
        let list = s.list();
        let dist = |id: &str| {
            list.iter()
                .find(|e| e.entity_id == id)
                .unwrap()
                .attrs
                .get("distance_home_m")
                .cloned()
        };
        assert!(dist("person.a").unwrap().as_f64().unwrap() > 250_000.0);
        assert_eq!(dist("person.b"), None);
        let person = |id: &str| list.iter().find(|e| e.entity_id == id).unwrap();
        assert_eq!(coords(person("person.b")), None);
        assert_eq!(coords(person("person.c")), Some((52.52, 13.405)));
        assert_eq!(dist("person.c"), None, "not a measured position");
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
    fn update_time_is_the_newer_of_lu_and_lc() {
        let mut s = store(initial());
        assert_eq!(s.list()[0].updated, Some(1.0));
        s.apply(&json!({"c": {"light.desk": {"+": {"s": "on", "lu": 5.5}}}}));
        assert_eq!(s.list()[0].updated, Some(5.5));
        s.apply(&json!({"c": {"light.desk": {"+": {"a": {"brightness": 3}}}}}));
        assert_eq!(
            s.list()[0].updated,
            Some(5.5),
            "no timestamp keeps the old one"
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
    fn keeps_only_panel_attributes_and_applies_diffs() {
        let mut s = store(json!({"a": {
            "light.desk": {"s": "on", "a": {"brightness": 128, "effect_list": [1, 2, 3], "friendly_name": "Desk"}}
        }}));
        let attrs = |s: &Entities| s.list()[0].attrs.clone();
        assert_eq!(attrs(&s).len(), 1);
        assert_eq!(attrs(&s)["brightness"], 128);
        s.apply(
            &json!({"c": {"light.desk": {"+": {"a": {"brightness": 10, "xy_color": [0, 0]}}}}}),
        );
        assert_eq!(attrs(&s)["brightness"], 10);
        assert_eq!(attrs(&s).len(), 1);
        s.apply(&json!({"c": {"light.desk": {"-": {"a": ["brightness"]}}}}));
        assert!(attrs(&s).is_empty());
    }

    #[test]
    fn entity_id_shape() {
        for ok in ["light.desk", "input_boolean.a1", "sensor.x_2"] {
            assert!(is_entity_id(ok), "{ok}");
        }
        for bad in [
            "",
            "light",
            "light.",
            ".x",
            "Light.x",
            "light.a b",
            "light.a.b",
            "light._x",
            "li__ght.x",
            "light.x_",
        ] {
            assert!(!is_entity_id(bad), "{bad}");
        }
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
