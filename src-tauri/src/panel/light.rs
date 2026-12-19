//! Card state for the light native panel (`light-panel/`): plain text per card, no icons or popups.

use super::{Card, CardType, PanelLayout};
use crate::ha::entities::Entity;
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq)]
pub struct LightState {
    pub columns: u8,
    pub cards: Vec<LightCard>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct LightCard {
    pub id: String,
    pub title: String,
    pub state: String,
    pub on: bool,
    pub spacer: bool,
    pub w: u8,
    pub h: u8,
    pub color: String,
    pub icon: String,
    pub control: Option<Control>,
}

/// A slider or a -/+ stepper under the title; the panel sends `action` with the new value back.
#[derive(Debug, Serialize, PartialEq)]
pub struct Control {
    pub stepper: bool,
    pub action: &'static str,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

fn num(entity: Option<&Entity>, key: &str) -> Option<f64> {
    entity?.attrs.get(key)?.as_f64()
}

fn control(card: &Card, entity: Option<&Entity>, on: bool) -> Option<Control> {
    let slider = |action, value, min, max| Control {
        stepper: false,
        action,
        value,
        min,
        max,
        step: 1.0,
    };
    match card.kind {
        CardType::Light if card.w >= 2 => {
            let pct = num(entity, "brightness").map_or(0.0, |b| (b * 100.0 / 255.0).round());
            Some(slider(
                "brightness",
                if on { pct.max(1.0) } else { 0.0 },
                1.0,
                100.0,
            ))
        }
        CardType::Cover if card.w >= 2 => {
            let pos = num(entity, "current_position")?;
            Some(slider("position", pos, 0.0, 100.0))
        }
        CardType::Climate => Some(Control {
            stepper: true,
            action: "temperature",
            value: num(entity, "temperature")?,
            min: num(entity, "min_temp").unwrap_or(5.0),
            max: num(entity, "max_temp").unwrap_or(35.0),
            step: num(entity, "target_temp_step").unwrap_or(0.5),
        }),
        _ => None,
    }
}

const ON_STATES: [&str; 5] = ["on", "open", "unlocked", "home", "playing"];

pub fn state(layout: &PanelLayout, entities: &[Entity]) -> LightState {
    let cards = layout
        .cards
        .iter()
        .map(|c| light_card(c, entities))
        .collect();
    LightState {
        columns: layout.columns,
        cards,
    }
}

fn light_card(card: &Card, entities: &[Entity]) -> LightCard {
    let entity = entities.iter().find(|e| e.entity_id == card.entity);
    let title = if card.label.is_empty() {
        entity.map_or(card.entity.as_str(), |e| e.name.as_str())
    } else {
        card.label.as_str()
    };
    let raw = entity.map_or("unavailable", |e| e.state.as_str());
    let unit = entity
        .and_then(|e| e.attrs.get("unit_of_measurement")?.as_str())
        .unwrap_or("");
    let on = ON_STATES.contains(&raw);
    LightCard {
        id: card.id.clone(),
        title: title.into(),
        state: format!("{raw} {unit}").trim().into(),
        on,
        spacer: card.kind == CardType::Spacer,
        w: card.w,
        h: card.h,
        color: card.color.clone(),
        icon: super::icons::name(card, entity.and_then(|e| e.icon.as_deref())),
        control: control(card, entity, on),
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
        let s = state(&layout(""), &[entity("light.desk", "on", Map::new())]);
        assert_eq!(s.cards[0].title, "Desk lamp");
        assert!(s.cards[0].on);
    }

    #[test]
    fn own_label_wins_and_unit_is_appended() {
        let attrs = json!({"unit_of_measurement": "°C"})
            .as_object()
            .unwrap()
            .clone();
        let s = state(&layout("Mine"), &[entity("light.desk", "21.5", attrs)]);
        assert_eq!(s.cards[0].title, "Mine");
        assert_eq!(s.cards[0].state, "21.5 °C");
        assert!(!s.cards[0].on);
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
        let s = state(&climate, &e);
        let c = s.cards[0].control.as_ref().unwrap();
        assert!(c.stepper && c.value == 21.0 && c.step == 0.5);
        assert_eq!(s.cards[1].control.as_ref().unwrap().value, 50.0);
    }

    #[test]
    fn missing_entity_is_unavailable() {
        let s = state(&layout(""), &[]);
        assert_eq!(s.cards[0].title, "light.desk");
        assert_eq!(s.cards[0].state, "unavailable");
    }
}
