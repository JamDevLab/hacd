//! Quick panel layout: typed cards on a grid. Pure data, validation and migration.

mod actions;
mod card;
pub mod icons;
mod labels;
pub mod light;
mod light_controls;
mod light_detail;
mod light_media;
mod light_picture;
pub mod printer;

pub use actions::request;
pub use card::{Card, CardType};

use crate::ha::entities::{SUPPORTED_DOMAINS, domain, is_entity_id, toggle_service};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::HashSet;

pub const MAX_CARDS: usize = 24;
const COLUMNS: std::ops::RangeInclusive<u8> = 2..=6;

/// Domains the panel can show: everything toggleable plus the display-only ones.
pub fn panel_domain(d: &str) -> bool {
    SUPPORTED_DOMAINS.contains(&d)
        || [
            "person",
            "climate",
            "camera",
            "lock",
            "vacuum",
            "humidifier",
            "alarm_control_panel",
            "weather",
            "sensor",
            "input_number",
        ]
        .contains(&d)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PanelLayout {
    #[serde(default = "default_columns")]
    pub columns: u8,
    /// Order is the placement order of the grid. Cards of an unknown type are dropped on load.
    #[serde(default, deserialize_with = "known_cards")]
    pub cards: Vec<Card>,
}

fn default_columns() -> u8 {
    3
}

/// Skips cards a newer version wrote (unknown `type`) instead of failing the whole settings file.
fn known_cards<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Card>, D::Error> {
    let raw = Vec::<Value>::deserialize(d)?;
    Ok(raw
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect())
}

impl Default for PanelLayout {
    fn default() -> Self {
        Self {
            columns: default_columns(),
            cards: Vec::new(),
        }
    }
}

impl PanelLayout {
    /// The old favorites list as plain 1x1 entity cards, so the panel looks the same.
    pub fn from_favorites(favorites: &[String]) -> Self {
        let cards = favorites
            .iter()
            .enumerate()
            .map(|(i, e)| Card::basic(format!("c{}", i + 1), CardType::Entity, e))
            .collect();
        Self {
            cards,
            ..Self::default()
        }
        .sanitized()
    }

    /// Entities of the cards that can be toggled, in order and without repeats. This is the
    /// `favorites` list the overview and the search overlay still read.
    pub fn favorites(&self) -> Vec<String> {
        let mut seen = HashSet::new();
        self.cards
            .iter()
            .filter(|c| toggle_service(&c.entity).is_some() && seen.insert(&c.entity))
            .map(|c| c.entity.clone())
            .collect()
    }

    /// Strict check for saving: the first problem is returned. Spans are clamped to the columns.
    pub fn validated(mut self) -> Result<Self, String> {
        if !COLUMNS.contains(&self.columns) {
            return Err("Columns must be between 2 and 6.".into());
        }
        if self.cards.len() > MAX_CARDS {
            return Err(format!("At most {MAX_CARDS} cards."));
        }
        let mut ids = HashSet::new();
        for c in &self.cards {
            c.check()?;
            if !ids.insert(&c.id) {
                return Err(format!("Card id \"{}\" is used twice.", c.id));
            }
        }
        self.clamp_spans();
        Ok(self)
    }

    /// Lenient cleanup for loading: drops broken cards instead of refusing the settings file.
    pub fn sanitized(mut self) -> Self {
        if !COLUMNS.contains(&self.columns) {
            self.columns = default_columns();
        }
        let mut ids = HashSet::new();
        self.cards
            .retain(|c| c.check().is_ok() && ids.insert(c.id.clone()));
        self.cards.truncate(MAX_CARDS);
        self.clamp_spans();
        self
    }

    fn clamp_spans(&mut self) {
        for c in &mut self.cards {
            c.w = c.w.min(self.columns);
        }
    }

    pub fn card(&self, id: &str) -> Option<&Card> {
        self.cards.iter().find(|c| c.id == id)
    }
}

/// HA's still-image endpoint for a camera. Built from the entity id only (never from an
/// HA-supplied URL), so the fetch always stays on the HA origin.
pub fn camera_path(entity_id: &str) -> Option<String> {
    (domain(entity_id) == "camera" && is_entity_id(entity_id))
        .then(|| format!("/api/camera_proxy/{entity_id}"))
}

/// The card type a new card of this domain gets.
pub fn default_type(d: &str) -> CardType {
    match d {
        "light" => CardType::Light,
        "cover" => CardType::Cover,
        "climate" => CardType::Climate,
        "person" => CardType::Person,
        "camera" => CardType::Camera,
        "lock" => CardType::Lock,
        "vacuum" => CardType::Vacuum,
        "humidifier" => CardType::Humidifier,
        "alarm_control_panel" => CardType::Alarm,
        "weather" => CardType::Weather,
        "sensor" | "input_number" => CardType::Sensor,
        "media_player" => CardType::MediaPlayer,
        "button" | "input_button" | "script" | "scene" => CardType::Button,
        "switch" | "input_boolean" | "fan" | "automation" => CardType::Switch,
        _ => CardType::Entity,
    }
}

/// A new card for `entity_id` with the default type (or `kind`), size and a free id.
pub fn new_card(entity_id: &str, kind: Option<CardType>, taken: &[String]) -> Result<Card, String> {
    let kind = kind.unwrap_or_else(|| default_type(domain(entity_id)));
    let id = (1..)
        .map(|n| format!("c{n}"))
        .find(|id| !taken.contains(id))
        .expect("endless range");
    let mut card = Card::basic(id, kind, entity_id);
    card.apply_defaults();
    card.check()?;
    Ok(card)
}

#[cfg(test)]
mod action_tests;
#[cfg(test)]
mod tests;
