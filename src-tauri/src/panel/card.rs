//! One card: its fields and the rules every card must satisfy.

use super::panel_domain;
use crate::ha::entities::{domain, is_entity_id};
use crate::ha::printer::{Parts, role_domain};
use crate::ha::services::ServiceRequest;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CardType {
    Entity,
    Button,
    Switch,
    Person,
    Light,
    Cover,
    Climate,
    Custom,
    Camera,
    Lock,
    Vacuum,
    Humidifier,
    Alarm,
    Weather,
    MediaPlayer,
    Sensor,
    /// 3D printer of the Moonraker integration; `entity` is its print state.
    Printer,
    /// Empty cell, no entity.
    Spacer,
    /// Opens the Assist box, no entity.
    Assist,
    /// Starts one of the user's own PC commands, no entity.
    Command,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Card {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: CardType,
    pub entity: String,
    #[serde(default = "one")]
    pub w: u8,
    #[serde(default = "one")]
    pub h: u8,
    /// Own card name; empty = the entity's name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Key of one of the UI's fixed icons; empty = the type's default.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    /// Custom: `domain.service`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub service: String,
    /// Custom: service data, scalar values only.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub data: Map<String, Value>,
    /// Command: id of an own PC command. The program itself stays in the command list.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub command: String,
    /// Camera: seconds between reloads.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub interval: u32,
    /// Camera: degrees to turn the picture clockwise.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotate: u32,
    /// Camera: which part a cropped picture shows, from -50 (top or left) over 0 (middle) to 50.
    #[serde(default, skip_serializing_if = "is_middle")]
    pub crop: i8,
    /// Person: small distance to home in the corner.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub distance: bool,
    /// Sensor: hours of history in the graph.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub hours: u32,
    /// Climate and cover: a click opens a popup with all controls instead of switching or showing a small layer.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub detail: bool,
    /// Colour of the card while on (a key of `COLORS`); empty = the theme colour.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
    /// Cover: quick positions in percent; empty = the UI's default 20/50/100.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presets: Vec<u8>,
    /// Printer: its other entities by role (`ha::printer`).
    #[serde(default, skip_serializing_if = "Parts::is_empty")]
    pub parts: Parts,
}

fn one() -> u8 {
    1
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

fn is_middle(crop: &i8) -> bool {
    *crop == 0
}

const MAX_TEXT: usize = 40;
const MAX_DATA_KEYS: usize = 8;
const MAX_DATA_TEXT: usize = 200;
const MAX_PRESETS: usize = 6;
/// Keys of the UI's card colours (`cardColors` in src/lib/cards/cards.ts).
const COLORS: [&str; 8] = [
    "red", "orange", "yellow", "green", "teal", "blue", "purple", "pink",
];
pub const HISTORY_HOURS: std::ops::RangeInclusive<u32> = 1..=168;
pub const CAMERA_INTERVAL: std::ops::RangeInclusive<u32> = 5..=300;

fn slug(s: &str, max: usize) -> bool {
    !s.is_empty()
        && s.len() <= max
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

impl Card {
    pub fn basic(id: String, kind: CardType, entity: &str) -> Self {
        Self {
            id,
            kind,
            entity: entity.into(),
            w: 1,
            h: 1,
            label: String::new(),
            icon: String::new(),
            service: String::new(),
            data: Map::new(),
            command: String::new(),
            interval: 0,
            rotate: 0,
            crop: 0,
            distance: false,
            hours: 0,
            detail: false,
            presets: Vec::new(),
            parts: Parts::new(),
            color: String::new(),
        }
    }

    /// Size and type-specific starting values for a freshly added card.
    pub fn apply_defaults(&mut self) {
        (self.w, self.h) = match self.kind {
            CardType::Light | CardType::Cover | CardType::Switch => (2, 1),
            CardType::Climate => (2, 2),
            CardType::Camera | CardType::Printer => (3, 2),
            CardType::MediaPlayer | CardType::Weather | CardType::Sensor => (2, 1),
            _ => (1, 1),
        };
        match self.kind {
            CardType::Camera | CardType::Printer => self.interval = 10,
            CardType::Sensor => self.hours = 24,
            CardType::Custom => self.service = "homeassistant.toggle".into(),
            _ => {}
        }
    }

    /// Whether `domain` fits this card type.
    fn fits(&self, d: &str) -> bool {
        match self.kind {
            CardType::Entity => panel_domain(d),
            CardType::Button => ["button", "input_button", "script", "scene"].contains(&d),
            CardType::Switch => ["switch", "input_boolean", "fan", "automation"].contains(&d),
            CardType::Person => d == "person",
            CardType::Light => d == "light",
            CardType::Cover => d == "cover",
            CardType::Climate => d == "climate",
            CardType::Camera => d == "camera",
            CardType::Lock => d == "lock",
            CardType::Vacuum => d == "vacuum",
            CardType::Humidifier => d == "humidifier",
            CardType::Alarm => d == "alarm_control_panel",
            CardType::Weather => d == "weather",
            CardType::MediaPlayer => d == "media_player",
            CardType::Printer => d == "sensor",
            CardType::Sensor => d == "sensor" || d == "input_number",
            CardType::Custom => true,
            CardType::Spacer | CardType::Assist | CardType::Command => d.is_empty(),
        }
    }

    /// The service call of a custom card, checked against the allowlist.
    pub fn custom_request(&self) -> Result<ServiceRequest, String> {
        let (d, s) = self
            .service
            .split_once('.')
            .ok_or("service must look like domain.service")?;
        ServiceRequest::new(d, s, &self.entity, self.data.clone())
    }

    pub fn check(&self) -> Result<(), String> {
        let id = &self.id;
        if !slug(id, 32) {
            return Err(format!("\"{id}\" is not a valid card id."));
        }
        if matches!(
            self.kind,
            CardType::Spacer | CardType::Assist | CardType::Command
        ) {
            if !self.entity.is_empty() {
                return Err("This card type has no entity.".into());
            }
        } else if !is_entity_id(&self.entity) {
            return Err(format!("\"{}\" is not an entity id.", self.entity));
        }
        if !(1..=3).contains(&self.w) || !(1..=3).contains(&self.h) {
            return Err("Card size must be 1 to 3.".into());
        }
        if !self.fits(domain(&self.entity)) {
            return Err(format!(
                "\"{}\" does not fit a {:?} card.",
                self.entity, self.kind
            ));
        }
        if self.label.chars().count() > MAX_TEXT {
            return Err(format!("Label: at most {MAX_TEXT} characters."));
        }
        if self.command.len() > crate::actions::MAX_FIELD {
            return Err("Command id is too long.".into());
        }
        if !self.icon.is_empty() && !slug(&self.icon, MAX_TEXT) {
            return Err("Invalid icon.".into());
        }
        if !self.color.is_empty() && !COLORS.contains(&self.color.as_str()) {
            return Err("Unknown card colour.".into());
        }
        if self.presets.len() > MAX_PRESETS || self.presets.iter().any(|p| *p > 100) {
            return Err(format!(
                "Presets: at most {MAX_PRESETS} values from 0 to 100."
            ));
        }
        if ![0, 90, 180, 270].contains(&self.rotate) {
            return Err("Rotation must be 0, 90, 180 or 270 degrees.".into());
        }
        if !(-50..=50).contains(&self.crop) {
            return Err("Picture section must be -50 to 50.".into());
        }
        let fits = |(role, id): (&String, &String)| {
            is_entity_id(id) && role_domain(role) == Some(domain(id))
        };
        if !self.parts.iter().all(fits) {
            return Err("Unknown part of a printer.".into());
        }
        match self.kind {
            CardType::Camera | CardType::Printer if !CAMERA_INTERVAL.contains(&self.interval) => {
                Err(format!(
                    "Camera interval must be {} to {} seconds.",
                    CAMERA_INTERVAL.start(),
                    CAMERA_INTERVAL.end()
                ))
            }
            CardType::Sensor if !HISTORY_HOURS.contains(&self.hours) => Err(format!(
                "History must be {} to {} hours.",
                HISTORY_HOURS.start(),
                HISTORY_HOURS.end()
            )),
            CardType::Custom => self.check_custom(),
            _ => Ok(()),
        }
    }

    fn check_custom(&self) -> Result<(), String> {
        if self.data.len() > MAX_DATA_KEYS {
            return Err(format!("At most {MAX_DATA_KEYS} data fields."));
        }
        for (k, v) in &self.data {
            let ok = match v {
                Value::String(s) => s.len() <= MAX_DATA_TEXT,
                Value::Number(_) | Value::Bool(_) => true,
                _ => false,
            };
            if !slug(k, MAX_TEXT) || !ok {
                return Err(format!("Invalid data field \"{k}\"."));
            }
        }
        self.custom_request().map(|_| ())
    }
}
