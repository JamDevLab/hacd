//! What a light panel card can do: its click, its slider or stepper and its small buttons.
//! All names are actions of `panel::request`, which checks them again when they come back.

use super::light::{LightButton, LightControl, num};
use super::{Card, CardType};
use crate::ha::entities::{Entity, toggle_service};

/// Off, standby or unreachable: play/pause would do nothing (same rule as `media.ts`).
pub const MEDIA_OFF: [&str; 4] = ["off", "standby", "unavailable", "unknown"];

/// Action of a click on the card and, when it needs a second click, the question for it.
pub fn tap(card: &Card, state: &str, de: bool) -> Option<(&'static str, Option<&'static str>)> {
    use CardType::*;
    let action = match card.kind {
        Custom | Command => "run",
        Assist => "open",
        MediaPlayer if MEDIA_OFF.contains(&state) => "on",
        MediaPlayer => "play_pause",
        Entity | Button | Switch | Light | Cover => {
            toggle_service(&card.entity)?;
            "toggle"
        }
        _ if state == "unavailable" => return None,
        Climate | Humidifier if state == "off" => "on",
        Climate | Humidifier => "off",
        Lock if state == "locked" => {
            let ask = if de {
                "Nochmal klicken: entriegeln"
            } else {
                "Click again to unlock"
            };
            return Some(("unlock", Some(ask)));
        }
        Lock => "lock",
        Vacuum if state == "cleaning" => "pause",
        Vacuum => "start",
        Person | Camera | Alarm | Weather | Sensor | Printer | Spacer => return None,
    };
    Some((action, None))
}

/// More than one cell: room for a slider or buttons.
fn roomy(card: &Card) -> bool {
    card.w > 1 || card.h > 1
}

fn slider(action: &'static str, value: f64, min: f64, max: f64) -> LightControl {
    LightControl {
        stepper: false,
        action,
        value,
        min,
        max,
        step: 1.0,
    }
}

/// The control on the tile itself, if there is room for it.
pub fn control(card: &Card, entity: &Entity, on: bool) -> Option<LightControl> {
    let fits = match card.kind {
        CardType::Climate => true,
        // One row high there is only room for the buttons, which matter more than the volume.
        CardType::MediaPlayer => card.h > 1,
        _ => roomy(card),
    };
    fits.then(|| main_control(card, entity, on)).flatten()
}

pub fn main_control(card: &Card, entity: &Entity, on: bool) -> Option<LightControl> {
    let num = |key| num(entity, key);
    match card.kind {
        CardType::Climate => Some(LightControl {
            stepper: true,
            action: "temperature",
            value: num("temperature")?,
            min: num("min_temp").unwrap_or(5.0),
            max: num("max_temp").unwrap_or(35.0),
            // `panel::request` rounds to half degrees, so a smaller step would do nothing.
            step: num("target_temp_step").unwrap_or(0.5).max(0.5),
        }),
        CardType::Light => {
            let dimmable = entity
                .attrs
                .get("supported_color_modes")
                .is_none_or(|modes| {
                    modes
                        .as_array()
                        .is_none_or(|m| m.iter().any(|m| m.as_str() != Some("onoff")))
                });
            let pct = num("brightness").map_or(1.0, |b| (b * 100.0 / 255.0).round().max(1.0));
            dimmable.then(|| slider("brightness", if on { pct } else { 1.0 }, 1.0, 100.0))
        }
        CardType::Cover => Some(slider("position", num("current_position")?, 0.0, 100.0)),
        CardType::Humidifier => Some(slider(
            "humidity",
            num("humidity")?,
            num("min_humidity").unwrap_or(0.0),
            num("max_humidity").unwrap_or(100.0),
        )),
        CardType::MediaPlayer => {
            let volume = (num("volume_level")? * 100.0).round();
            Some(slider("volume", volume, 0.0, 100.0))
        }
        _ => None,
    }
}

pub fn buttons(card: &Card, state: &str, has_control: bool, de: bool) -> Vec<LightButton> {
    if !roomy(card) || state == "unavailable" || (card.h == 1 && has_control) {
        return Vec::new();
    }
    all_buttons(card, state, de)
}

pub fn all_buttons(card: &Card, state: &str, de: bool) -> Vec<LightButton> {
    let button = |action, icon, en: &'static str, german: &'static str| LightButton {
        action,
        icon,
        label: if de { german } else { en },
    };
    match card.kind {
        CardType::Cover => vec![
            button("open", "arrow-up", "Open", "Öffnen"),
            button("stop", "stop", "Stop", "Stopp"),
            button("close", "arrow-down", "Close", "Schließen"),
        ],
        CardType::MediaPlayer if !MEDIA_OFF.contains(&state) => {
            let icon = if state == "playing" { "pause" } else { "play" };
            vec![
                button("previous", "skip-previous", "Previous", "Zurück"),
                button("play_pause", icon, "Play/pause", "Wiedergabe/Pause"),
                button("next", "skip-next", "Next", "Weiter"),
            ]
        }
        // One row is too low for them; the detail view has them all.
        CardType::Printer if card.h == 1 => Vec::new(),
        CardType::Printer => super::printer::buttons(card, state, de),
        CardType::Vacuum => vec![
            button("start", "play", "Start", "Starten"),
            button("stop", "stop", "Stop", "Stopp"),
            button("home", "home", "Back to base", "Zur Station"),
        ],
        CardType::Alarm => vec![
            button(
                "arm_home",
                "shield-home-outline",
                "Arm home",
                "Scharf (zuhause)",
            ),
            button(
                "arm_away",
                "shield-lock-outline",
                "Arm away",
                "Scharf (abwesend)",
            ),
            button("disarm", "shield-off-outline", "Disarm", "Unscharf"),
        ],
        _ => Vec::new(),
    }
}
