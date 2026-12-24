//! Card state for the light native panel (`light-panel/`): ready-made texts and actions per card.

use super::labels::state_label;
use super::light_controls::{buttons, control, tap};
use super::light_detail::{DetailRow, detail};
use super::light_picture::{LightPicture, LightPosition, picture, position};
use super::{Card, CardType, PanelLayout, printer};
use crate::ha::entities::Entity;
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq)]
pub struct LightState {
    pub columns: u8,
    pub cards: Vec<LightCard>,
    /// Shown instead of the grid when there are no cards.
    pub empty: &'static str,
    pub settings_label: &'static str,
    pub back_label: &'static str,
    pub fullscreen_label: &'static str,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct LightCard {
    pub id: String,
    pub title: String,
    pub state: String,
    /// Replaces `state` in one cell; the panel adds the target of a stepper.
    pub short: String,
    pub on: bool,
    /// Needs attention (alarm triggered, lock jammed).
    pub warn: bool,
    pub spacer: bool,
    pub w: u8,
    pub h: u8,
    pub color: String,
    pub icon: String,
    pub tap: Option<&'static str>,
    /// Question shown after the first click; only the second one sends `tap`.
    pub confirm: Option<&'static str>,
    pub control: Option<LightControl>,
    pub buttons: Vec<LightButton>,
    /// Everything else the card can do, shown after a click on its corner; empty = no corner.
    pub detail: Vec<DetailRow>,
    pub picture: Option<LightPicture>,
    /// History graph under the value; a click opens it with a scale.
    pub graph: bool,
    /// Changes with what the graph shows, so the panel loads it again.
    pub graph_key: String,
    /// For the scale of the graph.
    pub unit: String,
    /// A click opens the map.
    pub map: Option<LightPosition>,
    /// Why a click opens no map; shown instead of doing nothing.
    pub hint: &'static str,
    /// Small text in the upper right corner.
    pub corner: String,
    /// A click opens the detail view.
    pub popup: bool,
    /// 0 to 1, drawn as a bar.
    pub progress: Option<f64>,
    /// Part of a cropped picture, 0 (top or left) to 1.
    pub crop: f32,
}

/// A slider or a -/+ stepper under the title; the panel sends `action` with the new value back.
#[derive(Debug, Serialize, PartialEq)]
pub struct LightControl {
    pub stepper: bool,
    pub action: &'static str,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct LightButton {
    pub action: &'static str,
    pub icon: &'static str,
    pub label: &'static str,
}

pub fn num(entity: &Entity, key: &str) -> Option<f64> {
    entity.attrs.get(key)?.as_f64()
}

fn text<'a>(entity: &'a Entity, key: &str) -> Option<&'a str> {
    entity.attrs.get(key)?.as_str().filter(|s| !s.is_empty())
}

pub fn state(layout: &PanelLayout, entities: &[Entity], de: bool) -> LightState {
    let cards = layout.cards.iter();
    LightState {
        columns: layout.columns,
        cards: cards.map(|c| light_card(c, entities, de)).collect(),
        empty: if de {
            "Noch keine Kacheln. Wähle sie in den Einstellungen unter „Schnellzugriff“."
        } else {
            "No tiles yet. Choose them in the settings under \"Quick panel\"."
        },
        settings_label: if de { "Einstellungen" } else { "Settings" },
        back_label: if de { "Zurück" } else { "Back" },
        fullscreen_label: if de { "Vollbild" } else { "Full screen" },
    }
}

fn is_on(card: &Card, state: &str) -> bool {
    match card.kind {
        CardType::Climate => !["off", "unavailable", "unknown"].contains(&state),
        CardType::Alarm => state.starts_with("armed"),
        _ => [
            "on", "open", "unlocked", "home", "playing", "cleaning", "printing",
        ]
        .contains(&state),
    }
}

/// Second line of a card: the state plus the one value that matters for its type.
fn state_text(card: &Card, entity: &Entity, on: bool, de: bool) -> String {
    let label = state_label(&entity.state, de);
    let with = |extra: Option<String>| match extra {
        Some(e) => format!("{label} · {e}"),
        None => label.clone(),
    };
    let percent = |key| num(entity, key).map(|n| format!("{n:.0} %"));
    let degrees = |key| num(entity, key).map(|n| format!("{n} °"));
    match card.kind {
        // Their state is the time of the last press.
        CardType::Button | CardType::Custom => String::new(),
        CardType::Light if on => {
            with(num(entity, "brightness").map(|b| format!("{:.0} %", b * 100.0 / 255.0)))
        }
        CardType::Cover => with(percent("current_position")),
        CardType::Climate => with(degrees("current_temperature")),
        CardType::Person if entity.state != "home" && !card.distance => {
            with(num(entity, "distance_home_m").map(distance))
        }
        CardType::Humidifier => with(percent("humidity")),
        CardType::Weather => with(degrees("temperature")),
        CardType::Vacuum => with(percent("battery_level")),
        CardType::MediaPlayer if ["playing", "paused"].contains(&entity.state.as_str()) => {
            let parts = [text(entity, "media_title"), text(entity, "media_artist")];
            let playing: Vec<_> = parts.into_iter().flatten().collect();
            if playing.is_empty() {
                label
            } else {
                playing.join(" · ")
            }
        }
        _ => {
            let unit = text(entity, "unit_of_measurement").unwrap_or("");
            format!("{label} {unit}").trim().into()
        }
    }
}

pub fn map_off_hint(de: bool) -> &'static str {
    if de { "Karte ist aus" } else { "Map is off" }
}

fn no_location_hint(de: bool) -> &'static str {
    if de { "Kein Standort" } else { "No location" }
}

fn distance(metres: f64) -> String {
    if metres < 1000.0 {
        format!("{metres:.0} m")
    } else {
        format!("{:.1} km", metres / 1000.0)
    }
}

/// What still fits one cell; empty = the whole state.
fn short(card: &Card, entity: &Entity, stepper: bool, de: bool) -> String {
    match card.kind {
        CardType::Climate if stepper => {
            num(entity, "current_temperature").map_or_else(String::new, |n| format!("{n}°"))
        }
        CardType::Person => state_label(&entity.state, de),
        _ => String::new(),
    }
}

/// The card's own colour, else warm or cold for a thermostat that heats or cools.
fn color(card: &Card, entity: Option<&Entity>) -> String {
    let Some(e) = entity.filter(|_| card.kind == CardType::Climate && card.color.is_empty()) else {
        return card.color.clone();
    };
    // The action wins over the mode: "auto" alone is neither.
    match (text(e, "hvac_action"), e.state.as_str()) {
        (Some("heating"), _) => "orange",
        (Some("cooling"), _) => "blue",
        (_, "heat") => "orange",
        (_, "cool") => "blue",
        _ => "",
    }
    .into()
}

fn light_card(card: &Card, entities: &[Entity], de: bool) -> LightCard {
    let entity = entities.iter().find(|e| e.entity_id == card.entity);
    let own_name = match card.kind {
        CardType::Assist => Some("Assist"),
        CardType::Command => Some(card.command.as_str()),
        CardType::Printer if de => Some("3D-Drucker"),
        CardType::Printer => Some("3D printer"),
        _ => None,
    };
    let local = matches!(card.kind, CardType::Assist | CardType::Command);
    let title = if card.label.is_empty() {
        own_name
            .or(entity.map(|e| e.name.as_str()))
            .unwrap_or(&card.entity)
    } else {
        card.label.as_str()
    };
    let missing = if local { "" } else { "unavailable" };
    let raw = entity.map_or(missing, |e| e.state.as_str());
    let on = is_on(card, raw);
    let is_printer = card.kind == CardType::Printer;
    let trouble = printer::trouble(card, entities).is_some_and(|t| t != "startup");
    let control = entity.and_then(|e| control(card, e, on));
    let (tap, confirm) = tap(card, raw, de).unzip();
    let map = entity.and_then(|e| position(card, e));
    let lost = card.kind == CardType::Person && map.is_none();
    LightCard {
        id: card.id.clone(),
        title: title.into(),
        state: match entity {
            Some(e) if is_printer => printer::state_text(card, e, entities, de),
            Some(e) => state_text(card, e, on, de),
            None => state_label(raw, de),
        },
        on,
        warn: ["triggered", "jammed"].contains(&raw) || trouble,
        spacer: card.kind == CardType::Spacer,
        w: card.w,
        h: card.h,
        color: color(card, entity),
        icon: super::icons::name(card, entity.and_then(|e| e.icon.as_deref())),
        tap,
        confirm: confirm.flatten(),
        buttons: buttons(card, raw, control.is_some(), de),
        detail: match entity {
            Some(e) if is_printer => printer::rows(card, e, entities, de),
            Some(e) => detail(card, e, on, de),
            None => Vec::new(),
        },
        short: match entity {
            Some(e) if is_printer => printer::short(card, e, entities),
            Some(e) => short(card, e, control.is_some(), de),
            None => String::new(),
        },
        picture: if is_printer {
            printer::picture(card, entities)
        } else {
            entity.and_then(|e| picture(card, e))
        },
        popup: is_printer,
        progress: entity
            .filter(|_| is_printer)
            .and_then(|e| printer::progress(card, e, entities)),
        graph: card.kind == CardType::Sensor && entity.is_some(),
        graph_key: format!("{} {}", card.entity, card.hours),
        unit: entity
            .filter(|_| card.kind == CardType::Sensor)
            .and_then(|e| text(e, "unit_of_measurement"))
            .unwrap_or("")
            .into(),
        map,
        hint: if lost { no_location_hint(de) } else { "" },
        corner: entity
            .filter(|_| card.kind == CardType::Person && card.distance)
            .and_then(|e| num(e, "distance_home_m"))
            .map_or_else(String::new, distance),
        crop: (f32::from(card.crop) + 50.0) / 100.0,
        control,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Map, json};

    fn entity(id: &str, state: &str, attrs: Map<String, serde_json::Value>) -> Entity {
        Entity {
            entity_id: id.into(),
            domain: id.split('.').next().unwrap().into(),
            state: state.into(),
            name: "Desk lamp".into(),
            icon: None,
            attrs,
            updated: None,
        }
    }

    fn layout(label: &str) -> PanelLayout {
        serde_json::from_value(json!({
            "columns": 3,
            "cards": [{"id": "c1", "type": "light", "entity": "light.desk", "label": label}]
        }))
        .unwrap()
    }

    #[test]
    fn shows_entity_name_and_on_state() {
        let s = state(
            &layout(""),
            &[entity("light.desk", "on", Map::new())],
            false,
        );
        assert_eq!(s.cards[0].title, "Desk lamp");
        assert!(s.cards[0].on);
    }

    #[test]
    fn own_label_wins_and_unit_is_appended() {
        let attrs = json!({"unit_of_measurement": "°C"})
            .as_object()
            .unwrap()
            .clone();
        let s = state(
            &layout("Mine"),
            &[entity("light.desk", "21.5", attrs)],
            false,
        );
        assert_eq!(s.cards[0].title, "Mine");
        assert_eq!(s.cards[0].state, "21.5 °C");
        assert!(!s.cards[0].on);
    }

    #[test]
    fn sensor_cards_have_a_graph_with_its_unit() {
        let mut layout = layout("");
        layout.cards[0].kind = CardType::Sensor;
        layout.cards[0].entity = "sensor.power".into();
        let attrs = json!({"unit_of_measurement": "W"});
        let attrs = attrs.as_object().unwrap().clone();
        let s = state(&layout, &[entity("sensor.power", "412", attrs)], false);
        assert!(s.cards[0].graph && s.cards[0].unit == "W");
        let before = s.cards[0].graph_key.clone();
        layout.cards[0].hours = 48;
        assert_ne!(state(&layout, &[], false).cards[0].graph_key, before);
    }

    #[test]
    fn climate_gets_a_stepper_and_wide_lights_a_slider() {
        let climate: PanelLayout = serde_json::from_value(json!({"columns": 3, "cards": [
            {"id": "c1", "type": "climate", "entity": "climate.a"},
            {"id": "c2", "type": "light", "entity": "light.desk", "w": 2}]}))
        .unwrap();
        let attrs = |v| json!(v).as_object().unwrap().clone();
        let e = [
            entity("climate.a", "heat", attrs(json!({"temperature": 21.0}))),
            entity("light.desk", "on", attrs(json!({"brightness": 128}))),
        ];
        let s = state(&climate, &e, true);
        let c = s.cards[0].control.as_ref().unwrap();
        assert!(c.stepper && c.value == 21.0 && c.step == 0.5);
        assert_eq!(s.cards[1].control.as_ref().unwrap().value, 50.0);
    }

    #[test]
    fn missing_entity_is_unavailable() {
        let s = state(&layout(""), &[], true);
        assert_eq!(s.cards[0].title, "light.desk");
        assert_eq!(s.cards[0].state, "nicht verfügbar");
    }

    fn one(card: serde_json::Value, state_: &str, attrs: serde_json::Value) -> LightCard {
        let id = card["entity"].as_str().unwrap().to_string();
        let l = serde_json::from_value(json!({"columns": 3, "cards": [card]})).unwrap();
        let e = entity(&id, state_, attrs.as_object().unwrap().clone());
        state(&l, &[e], true).cards.remove(0)
    }

    #[test]
    fn thermostat_colour_follows_what_it_does() {
        let card = |c| json!({"id": "c1", "type": "climate", "entity": "climate.a", "color": c});
        let attrs = |a| json!({"temperature": 21, "current_temperature": 20.5, "hvac_action": a});
        let heating = one(card(""), "auto", attrs("heating"));
        assert_eq!((&*heating.color, &*heating.short), ("orange", "20.5°"));
        assert_eq!(one(card(""), "auto", attrs("idle")).color, "");
        assert_eq!(one(card(""), "cool", json!({})).color, "blue");
        assert_eq!(one(card("pink"), "heat", json!({})).color, "pink");
    }

    #[test]
    fn person_shows_the_distance_only_when_away() {
        let card = json!({"id": "c1", "type": "person", "entity": "person.a"});
        let at = |s, m| one(card.clone(), s, json!({"distance_home_m": m})).state;
        assert!(at("not_home", 3240).ends_with(" · 3.2 km"));
        assert!(!at("home", 12).contains('·'));
        let corner = json!({"id": "c1", "type": "person", "entity": "person.a", "distance": true});
        let c = one(corner, "not_home", json!({"distance_home_m": 3240}));
        assert_eq!((&*c.corner, c.state.contains("km")), ("3.2 km", false));
        assert_eq!(c.hint, "Kein Standort");
    }

    #[test]
    fn unlocking_needs_a_second_click_and_locking_does_not() {
        let lock = json!({"id": "c1", "type": "lock", "entity": "lock.door"});
        let locked = one(lock.clone(), "locked", json!({}));
        assert_eq!(
            (locked.tap, locked.confirm.is_some()),
            (Some("unlock"), true)
        );
        let open = one(lock, "unlocked", json!({}));
        assert_eq!((open.tap, open.confirm), (Some("lock"), None));
        assert!(open.on);
    }

    #[test]
    fn media_card_shows_the_title_and_gets_volume_only_with_two_rows() {
        let card = |h| json!({"id": "c1", "type": "media_player", "entity": "media_player.a", "w": 2, "h": h});
        let attrs = json!({"media_title": "Song", "media_artist": "Band", "volume_level": 0.4});
        let flat = one(card(1), "playing", attrs.clone());
        assert_eq!(flat.state, "Song · Band");
        assert!(flat.control.is_none() && flat.buttons.len() == 3);
        let tall = one(card(2), "playing", attrs);
        assert_eq!(tall.control.unwrap().value, 40.0);
        assert_eq!(tall.buttons[1].icon, "pause");
    }

    /// Every offered action must be one that `panel::request` accepts for that card.
    #[test]
    fn all_offered_actions_are_accepted() {
        let kinds = [
            ("light", "light.a", "on"),
            ("cover", "cover.a", "open"),
            ("climate", "climate.a", "heat"),
            ("lock", "lock.a", "locked"),
            ("vacuum", "vacuum.a", "docked"),
            ("humidifier", "humidifier.a", "on"),
            ("alarm", "alarm_control_panel.a", "disarmed"),
            ("media_player", "media_player.a", "playing"),
            ("button", "scene.a", "unknown"),
        ];
        let attrs = json!({"brightness": 128, "current_position": 40, "temperature": 21,
            "humidity": 50, "volume_level": 0.5, "supported_color_modes": ["hs"],
            "hvac_modes": ["off", "heat", "fan_only"], "fan_modes": ["Low 1", "auto"],
            "media_position": 10, "media_duration": 200});
        for (kind, id, st) in kinds {
            let json = json!({"id": "c1", "type": kind, "entity": id, "w": 2, "h": 2});
            let card: Card = serde_json::from_value(json.clone()).unwrap();
            let light = one(json, st, attrs.clone());
            let control = light.control.map(|c| (c.action, Some(json!(c.value))));
            let buttons = light.buttons.iter().map(|b| (b.action, None));
            let detail = light.detail.iter().flat_map(DetailRow::actions);
            for (action, value) in light
                .tap
                .map(|t| (t, None))
                .into_iter()
                .chain(control)
                .chain(buttons)
                .chain(detail)
            {
                assert!(
                    crate::panel::request(&card, action, value.as_ref()).is_ok(),
                    "{kind} {action}"
                );
            }
        }
    }
}
