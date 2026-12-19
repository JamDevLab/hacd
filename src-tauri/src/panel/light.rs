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
    LightCard {
        id: card.id.clone(),
        title: title.into(),
        state: format!("{raw} {unit}").trim().into(),
        on: ON_STATES.contains(&raw),
        spacer: card.kind == CardType::Spacer,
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
    fn missing_entity_is_unavailable() {
        let s = state(&layout(""), &[]);
        assert_eq!(s.cards[0].title, "light.desk");
        assert_eq!(s.cards[0].state, "unavailable");
    }
}
