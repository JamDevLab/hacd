//! Detail view of a light panel card: the rows behind the corner button of a tile.

use super::labels::state_label;
use super::light::{LightControl, num};
use super::light_controls::{all_buttons, main_control};
use super::{Card, CardType};
use crate::ha::entities::Entity;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DetailRow {
    Control {
        label: &'static str,
        control: LightControl,
    },
    /// Hue and saturation; sent back as `[hue, saturation]` with the action "color".
    Color {
        label: &'static str,
        value: [f64; 2],
    },
    /// Two targets of a thermostat; sent back as `[low, high]` with the action "range".
    Range {
        labels: [&'static str; 2],
        value: [f64; 2],
        min: f64,
        max: f64,
        step: f64,
    },
    /// Seconds in a title; `since` (Unix seconds) is set while it plays, so the panel can move it on.
    Seek {
        label: &'static str,
        position: f64,
        duration: f64,
        since: Option<f64>,
    },
    /// Display only.
    Info { label: &'static str, value: String },
    Choice {
        label: &'static str,
        options: Vec<DetailOption>,
    },
}

#[derive(Debug, Serialize, PartialEq)]
pub struct DetailOption {
    pub action: &'static str,
    pub value: Value,
    pub label: String,
    /// Shown in place of the label when set.
    pub icon: &'static str,
    pub on: bool,
    /// Question after the first click; only the second one sends the action. Empty = none.
    #[serde(skip_serializing_if = "str::is_empty")]
    pub confirm: &'static str,
}

const COLOR_MODES: [&str; 5] = ["hs", "xy", "rgb", "rgbw", "rgbww"];
/// Same default as the web panel (`cover.ts`).
const COVER_PRESETS: [u8; 3] = [20, 50, 100];

fn list<'a>(entity: &'a Entity, key: &str) -> Vec<&'a str> {
    let values = entity.attrs.get(key).and_then(Value::as_array);
    values.map_or_else(Vec::new, |v| v.iter().filter_map(Value::as_str).collect())
}

/// `fan_only` style names as a readable label.
fn pretty(name: &str) -> String {
    let mut chars = name.chars();
    let first = chars.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + &chars.as_str().replace('_', " ")
}

pub fn detail(card: &Card, entity: &Entity, on: bool, de: bool) -> Vec<DetailRow> {
    if entity.state == "unavailable" {
        return Vec::new();
    }
    let tr = |en: &'static str, german: &'static str| if de { german } else { en };
    let control =
        |label| main_control(card, entity, on).map(|c| DetailRow::Control { label, control: c });
    let mut rows = Vec::new();
    match card.kind {
        CardType::Light => {
            rows.extend(control(tr("Brightness", "Helligkeit")));
            let modes = list(entity, "supported_color_modes");
            if modes.iter().any(|m| COLOR_MODES.contains(m)) {
                let hs = entity.attrs.get("hs_color").and_then(Value::as_array);
                let part = |i: usize| hs.and_then(|a| a.get(i)?.as_f64());
                rows.push(DetailRow::Color {
                    label: tr("Colour", "Farbe"),
                    value: [part(0).unwrap_or(0.0), part(1).unwrap_or(100.0)],
                });
            }
        }
        CardType::Cover => {
            let buttons = all_buttons(card, &entity.state, de).into_iter();
            rows.push(DetailRow::Choice {
                label: "",
                options: buttons
                    .map(|b| DetailOption {
                        action: b.action,
                        value: Value::Null,
                        label: b.label.into(),
                        icon: b.icon,
                        on: false,
                        confirm: "",
                    })
                    .collect(),
            });
            if let Some(position) = control("Position") {
                rows.push(position);
                let now = num(entity, "current_position");
                let own = &card.presets[..];
                let presets = if own.is_empty() { &COVER_PRESETS } else { own };
                rows.push(DetailRow::Choice {
                    label: "",
                    options: presets
                        .iter()
                        .map(|p| DetailOption {
                            action: "position",
                            value: json!(p),
                            label: format!("{p} %"),
                            icon: "",
                            on: now == Some(f64::from(*p)),
                            confirm: "",
                        })
                        .collect(),
                });
            }
        }
        CardType::Climate => climate(entity, control(tr("Target", "Ziel")), de, &mut rows),
        CardType::MediaPlayer => rows = super::light_media::rows(card, entity, de),
        _ => {}
    }
    rows
}

fn climate(entity: &Entity, target: Option<DetailRow>, de: bool, rows: &mut Vec<DetailRow>) {
    let num = |key| num(entity, key);
    if target.is_some() {
        rows.extend(target);
    } else if let (Some(low), Some(high)) = (num("target_temp_low"), num("target_temp_high")) {
        rows.push(DetailRow::Range {
            labels: ["Min", "Max"],
            value: [low, high],
            min: num("min_temp").unwrap_or(5.0),
            max: num("max_temp").unwrap_or(35.0),
            step: num("target_temp_step").unwrap_or(0.5).max(0.5),
        });
    }
    let now = |key| entity.attrs.get(key).and_then(Value::as_str);
    let state = Some(entity.state.as_str());
    let tr = |en: &'static str, german: &'static str| if de { german } else { en };
    for (action, options, label, current) in [
        ("mode", "hvac_modes", tr("Mode", "Modus"), state),
        (
            "fan_mode",
            "fan_modes",
            tr("Fan", "Lüfter"),
            now("fan_mode"),
        ),
        (
            "swing_mode",
            "swing_modes",
            tr("Swing", "Lamellen"),
            now("swing_mode"),
        ),
        (
            "preset_mode",
            "preset_modes",
            tr("Preset", "Voreinstellung"),
            now("preset_mode"),
        ),
    ] {
        let options: Vec<_> = list(entity, options)
            .into_iter()
            .map(|name| DetailOption {
                action,
                value: json!(name),
                label: if action == "mode" {
                    pretty(&state_label(name, de))
                } else {
                    pretty(name)
                },
                icon: "",
                on: current == Some(name),
                confirm: "",
            })
            .collect();
        if !options.is_empty() {
            rows.push(DetailRow::Choice { label, options });
        }
    }
}

#[cfg(test)]
impl DetailRow {
    /// What the panel can send for this row.
    pub fn actions(&self) -> Vec<(&'static str, Option<Value>)> {
        match self {
            Self::Control { control, .. } => vec![(control.action, Some(json!(control.value)))],
            Self::Color { value, .. } => vec![("color", Some(json!(value)))],
            Self::Seek { position, .. } => vec![("seek", Some(json!(position)))],
            Self::Range { value, .. } => vec![("range", Some(json!(value)))],
            Self::Info { .. } => Vec::new(),
            Self::Choice { options, .. } => options
                .iter()
                .map(|o| (o.action, Some(o.value.clone())))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(kind: &str, state: &str, attrs: Value) -> Vec<DetailRow> {
        let id = format!("{kind}.a");
        let card = serde_json::from_value(json!({"id": "c1", "type": kind, "entity": id})).unwrap();
        let entity = Entity {
            entity_id: id,
            domain: kind.into(),
            state: state.into(),
            name: "A".into(),
            icon: None,
            attrs: attrs.as_object().unwrap().clone(),
            updated: None,
        };
        detail(&card, &entity, true, true)
    }

    #[test]
    fn colour_only_for_colour_lights_and_nothing_for_switched_ones() {
        let colour =
            json!({"supported_color_modes": ["color_temp", "hs"], "hs_color": [30.0, 80.0]});
        let colour = rows("light", "on", colour);
        assert!(matches!(
            colour[1],
            DetailRow::Color {
                value: [30.0, 80.0],
                ..
            }
        ));
        let white = json!({"supported_color_modes": ["brightness"], "brightness": 255});
        assert_eq!(rows("light", "on", white).len(), 1);
        assert!(rows("light", "on", json!({"supported_color_modes": ["onoff"]})).is_empty());
        assert!(rows("light", "unavailable", json!({})).is_empty());
    }

    #[test]
    fn thermostat_shows_a_range_without_a_single_target_and_marks_the_mode() {
        let attrs = json!({"temperature": null, "target_temp_low": 19, "target_temp_high": 24,
            "hvac_modes": ["off", "heat_cool"], "fan_modes": []});
        let rows = rows("climate", "heat_cool", attrs);
        assert!(matches!(
            rows[0],
            DetailRow::Range {
                value: [19.0, 24.0],
                ..
            }
        ));
        let DetailRow::Choice { options, .. } = &rows[1] else {
            panic!("modes expected")
        };
        assert_eq!((options[0].on, options[1].on), (false, true));
        assert_eq!(options[0].label, "Aus");
        assert_eq!(rows.len(), 2);
    }
}
