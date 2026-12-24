//! What a click on a card calls. The UI sends a card id, an action name and at most one number
//! or word; the service, entity and data come from the saved layout, never from the UI.

use super::card::{Card, CardType};
use crate::ha::entities::toggle_service;
use crate::ha::services::ServiceRequest;
use serde_json::{Map, Value, json};

/// A whole number in `lo..=hi` from the UI value.
fn percent(value: Option<&Value>, lo: i64, hi: i64) -> Result<i64, String> {
    let n = value.and_then(Value::as_f64).filter(|n| n.is_finite());
    let n = n.ok_or("a number is required")?.round() as i64;
    if (lo..=hi).contains(&n) {
        Ok(n)
    } else {
        Err(format!("value must be between {lo} and {hi}"))
    }
}

fn call(card: &Card, domain: &str, service: &str, data: Value) -> Result<ServiceRequest, String> {
    let data: Map<String, Value> = data.as_object().cloned().unwrap_or_default();
    ServiceRequest::new(domain, service, &card.entity, data)
}

/// Hue 0-360 and saturation 0-100 from a `[hue, saturation]` pair.
fn hs_color(value: Option<&Value>) -> Result<[f64; 2], String> {
    let pair = value.and_then(Value::as_array).filter(|a| a.len() == 2);
    let num = |i: usize, max: f64| {
        pair.and_then(|a| a[i].as_f64())
            .filter(|n| (0.0..=max).contains(n))
            .map(|n| (n * 10.0).round() / 10.0)
    };
    match (num(0, 360.0), num(1, 100.0)) {
        (Some(h), Some(s)) => Ok([h, s]),
        _ => Err("colour must be [hue 0-360, saturation 0-100]".into()),
    }
}

/// HVACMode values in HA core (`climate/const.py`).
const HVAC_MODES: [&str; 7] = [
    "off",
    "heat",
    "cool",
    "heat_cool",
    "auto",
    "dry",
    "fan_only",
];

/// A temperature in half degrees, within what any HA unit system can show.
fn temperature(value: Option<&Value>) -> Result<f64, String> {
    let n = value
        .and_then(Value::as_f64)
        .filter(|n| (0.0..=100.0).contains(n));
    n.map(|n| (n * 2.0).round() / 2.0)
        .ok_or_else(|| "temperature must be between 0 and 100".into())
}

/// `[low, high]` for the range mode of `heat_cool`, both in half degrees and `low <= high`.
fn temperature_range(value: Option<&Value>) -> Result<(f64, f64), String> {
    let pair = value.and_then(Value::as_array).filter(|a| a.len() == 2);
    let bound = |i: usize| temperature(pair.map(|a| &a[i]));
    match (bound(0), bound(1)) {
        (Ok(low), Ok(high)) if low <= high => Ok((low, high)),
        _ => Err("range must be [low, high] between 0 and 100".into()),
    }
}

/// A fan, swing or preset name from the UI. The entity defines the real names (they vary by
/// device, and may contain spaces or symbols), so only length and control characters are checked.
fn mode_name(value: Option<&Value>) -> Result<&str, String> {
    value
        .and_then(Value::as_str)
        .filter(|m| {
            !m.trim().is_empty() && m.chars().count() <= 40 && !m.chars().any(char::is_control)
        })
        .ok_or_else(|| "mode must be 1 to 40 characters".into())
}

pub fn request(card: &Card, action: &str, value: Option<&Value>) -> Result<ServiceRequest, String> {
    use CardType::*;
    match (card.kind, action) {
        (Entity | Button | Switch | Light | Cover, "toggle") => {
            let (d, s) = toggle_service(&card.entity).ok_or("this entity cannot be switched")?;
            call(card, d, s, Value::Null)
        }
        (Light, "brightness") => {
            let pct = percent(value, 1, 100)?;
            call(card, "light", "turn_on", json!({ "brightness_pct": pct }))
        }
        (Light, "color") => {
            let hs = hs_color(value)?;
            call(card, "light", "turn_on", json!({ "hs_color": hs }))
        }
        (Cover, "open") => call(card, "cover", "open_cover", Value::Null),
        (Cover, "close") => call(card, "cover", "close_cover", Value::Null),
        (Cover, "stop") => call(card, "cover", "stop_cover", Value::Null),
        (Cover, "position") => {
            let pos = percent(value, 0, 100)?;
            call(
                card,
                "cover",
                "set_cover_position",
                json!({ "position": pos }),
            )
        }
        (Climate, "on") => call(card, "climate", "turn_on", Value::Null),
        (Climate, "off") => call(card, "climate", "turn_off", Value::Null),
        (Climate, "temperature") => {
            let t = temperature(value)?;
            call(
                card,
                "climate",
                "set_temperature",
                json!({ "temperature": t }),
            )
        }
        (Climate, "range") => {
            let (low, high) = temperature_range(value)?;
            call(
                card,
                "climate",
                "set_temperature",
                json!({ "target_temp_low": low, "target_temp_high": high }),
            )
        }
        (Climate, "mode") => {
            let mode = value
                .and_then(Value::as_str)
                .filter(|m| HVAC_MODES.contains(m));
            let mode = mode.ok_or("unknown HVAC mode")?;
            call(
                card,
                "climate",
                "set_hvac_mode",
                json!({ "hvac_mode": mode }),
            )
        }
        (Climate, "fan_mode") => call(
            card,
            "climate",
            "set_fan_mode",
            json!({ "fan_mode": mode_name(value)? }),
        ),
        (Climate, "swing_mode") => call(
            card,
            "climate",
            "set_swing_mode",
            json!({ "swing_mode": mode_name(value)? }),
        ),
        (Climate, "preset_mode") => call(
            card,
            "climate",
            "set_preset_mode",
            json!({ "preset_mode": mode_name(value)? }),
        ),
        (Lock, "lock") => call(card, "lock", "lock", Value::Null),
        (Lock, "unlock") => call(card, "lock", "unlock", Value::Null),
        (Vacuum, "start") => call(card, "vacuum", "start", Value::Null),
        (Vacuum, "pause") => call(card, "vacuum", "pause", Value::Null),
        (Vacuum, "stop") => call(card, "vacuum", "stop", Value::Null),
        (Vacuum, "home") => call(card, "vacuum", "return_to_base", Value::Null),
        (Vacuum, "locate") => call(card, "vacuum", "locate", Value::Null),
        (Humidifier, "on") => call(card, "humidifier", "turn_on", Value::Null),
        (Humidifier, "off") => call(card, "humidifier", "turn_off", Value::Null),
        (Humidifier, "humidity") => {
            let h = percent(value, 0, 100)?;
            call(card, "humidifier", "set_humidity", json!({ "humidity": h }))
        }
        (Alarm, "arm_home") => call(card, "alarm_control_panel", "alarm_arm_home", Value::Null),
        (Alarm, "arm_away") => call(card, "alarm_control_panel", "alarm_arm_away", Value::Null),
        (Alarm, "arm_night") => call(card, "alarm_control_panel", "alarm_arm_night", Value::Null),
        (Alarm, "disarm") => call(card, "alarm_control_panel", "alarm_disarm", Value::Null),
        (MediaPlayer, "play_pause") => call(card, "media_player", "media_play_pause", Value::Null),
        (MediaPlayer, "on") => call(card, "media_player", "turn_on", Value::Null),
        (MediaPlayer, "off") => call(card, "media_player", "turn_off", Value::Null),
        (MediaPlayer, "mute") => {
            let muted = percent(value, 0, 1)? == 1;
            call(
                card,
                "media_player",
                "volume_mute",
                json!({ "is_volume_muted": muted }),
            )
        }
        (MediaPlayer, "previous") => {
            call(card, "media_player", "media_previous_track", Value::Null)
        }
        (MediaPlayer, "next") => call(card, "media_player", "media_next_track", Value::Null),
        (MediaPlayer, "volume") => {
            let v = percent(value, 0, 100)?;
            call(
                card,
                "media_player",
                "volume_set",
                json!({ "volume_level": v as f64 / 100.0 }),
            )
        }
        (MediaPlayer, "seek") => {
            let s = percent(value, 0, 360_000)?;
            call(
                card,
                "media_player",
                "media_seek",
                json!({ "seek_position": s }),
            )
        }
        (Printer, "pause" | "resume" | "cancel") => {
            let part = card.parts.get(action);
            let part = part.ok_or("the printer has no button for this")?;
            ServiceRequest::new("button", "press", part, Map::new())
        }
        (Custom, "run") => card.custom_request(),
        _ => Err(format!("{:?} cards have no action \"{action}\"", card.kind)),
    }
}
