//! 3D printer card: what it shows and which picture it has. The other entities of the printer are stored
//! on the card (`Card::parts`), found once by `ha::printer` when the card is added.

use super::labels::state_label;
use super::light::LightButton;
use super::light_detail::{DetailOption, DetailRow};
use super::light_picture::LightPicture;
use super::{Card, camera_path};
use crate::ha::entities::Entity;
use serde_json::Value;

const THUMBNAIL_SECONDS: u32 = 60;

fn part<'a>(card: &Card, entities: &'a [Entity], role: &str) -> Option<&'a Entity> {
    let id = card.parts.get(role)?;
    let found = entities.iter().find(|e| e.entity_id == *id)?;
    (!["unavailable", "unknown", ""].contains(&found.state.as_str())).then_some(found)
}

fn number(card: &Card, entities: &[Entity], role: &str) -> Option<f64> {
    let n: f64 = part(card, entities, role)?.state.parse().ok()?;
    n.is_finite().then_some(n)
}

/// A camera is "idle" or "unavailable"; the webcam wins, the preview of the file is the fallback.
fn camera<'a>(card: &Card, entities: &'a [Entity]) -> Option<(&'a Entity, bool)> {
    let live = part(card, entities, "webcam").map(|e| (e, true));
    live.or_else(|| part(card, entities, "thumbnail").map(|e| (e, false)))
}

pub fn picture_path(card: &Card, entities: &[Entity]) -> Option<String> {
    camera_path(&camera(card, entities)?.0.entity_id)
}

/// Webcam (`true`) or preview of the file.
pub fn is_live(card: &Card, entities: &[Entity]) -> Option<bool> {
    Some(camera(card, entities)?.1)
}

pub fn picture(card: &Card, entities: &[Entity]) -> Option<LightPicture> {
    let live = is_live(card, entities)?;
    Some(LightPicture {
        kind: if live { "webcam" } else { "thumbnail" },
        // Another key loads the picture again at once.
        key: if live { card.rotate.into() } else { 1 },
        seconds: if live {
            card.interval.max(5)
        } else {
            THUMBNAIL_SECONDS
        },
    })
}

pub fn active(state: &str) -> bool {
    ["printing", "paused"].contains(&state)
}

/// Klipper itself has a problem: its state matters more than that of the last print.
pub fn trouble(card: &Card, entities: &[Entity]) -> Option<String> {
    let state = &part(card, entities, "printer")?.state;
    ["error", "shutdown", "startup"]
        .contains(&state.as_str())
        .then(|| state.clone())
}

/// 0 to 1 while a print runs.
pub fn progress(card: &Card, entity: &Entity, entities: &[Entity]) -> Option<f64> {
    let percent = active(&entity.state).then(|| number(card, entities, "progress"))?;
    percent.map(|p| (p / 100.0).clamp(0.0, 1.0))
}

fn minutes(value: f64, unit: Option<&str>) -> f64 {
    value
        * match unit {
            Some("s") => 1.0 / 60.0,
            Some("min") => 1.0,
            Some("d") => 1440.0,
            _ => 60.0,
        }
}

fn duration(minutes: f64) -> String {
    let m = minutes.max(0.0).round() as u64;
    match (m / 60, m % 60) {
        (0, m) => format!("{m} min"),
        (h, m) => format!("{h} h {m} min"),
    }
}

fn time_left(card: &Card, entities: &[Entity]) -> Option<String> {
    let e = part(card, entities, "time_left")?;
    let unit = e.attrs.get("unit_of_measurement").and_then(Value::as_str);
    Some(duration(minutes(
        number(card, entities, "time_left")?,
        unit,
    )))
}

pub fn state_text(card: &Card, entity: &Entity, entities: &[Entity], de: bool) -> String {
    if let Some(state) = trouble(card, entities) {
        return state_label(&state, de);
    }
    let mut parts = vec![state_label(&entity.state, de)];
    if let Some(p) = progress(card, entity, entities) {
        parts.push(format!("{:.0} %", p * 100.0));
        parts.extend(time_left(card, entities));
    }
    parts.join(" · ")
}

/// In one cell the bar shows how far it is, so the text is the time left.
pub fn short(card: &Card, entity: &Entity, entities: &[Entity]) -> String {
    let runs = entity.state == "printing" && trouble(card, entities).is_none();
    let left = runs.then(|| time_left(card, entities)).flatten();
    left.unwrap_or_default()
}

/// Pause or resume, whatever fits the state.
pub fn buttons(card: &Card, state: &str, de: bool) -> Vec<LightButton> {
    let (action, icon, label) = match (state, de) {
        ("printing", false) => ("pause", "pause", "Pause"),
        ("printing", true) => ("pause", "pause", "Pausieren"),
        ("paused", false) => ("resume", "play", "Resume"),
        ("paused", true) => ("resume", "play", "Fortsetzen"),
        _ => return Vec::new(),
    };
    let button = LightButton {
        action,
        icon,
        label,
    };
    let known = card.parts.contains_key(action);
    known.then_some(button).into_iter().collect()
}

/// "210 / 215 °C"; without a target only the current one.
fn heat(card: &Card, entities: &[Entity], role: &str) -> Option<String> {
    let now = number(card, entities, role)?;
    let entity = part(card, entities, role)?;
    let unit = entity.attrs.get("unit_of_measurement");
    let unit = unit.and_then(Value::as_str).unwrap_or("°C");
    let target = part(card, entities, &format!("{role}_target"));
    let target = target.and_then(|e| e.state.parse::<f64>().ok());
    Some(match target.filter(|t| *t > 0.0) {
        Some(t) => format!("{now:.0} / {t:.0} {unit}"),
        None => format!("{now:.0} {unit}"),
    })
}

pub fn rows(card: &Card, entity: &Entity, entities: &[Entity], de: bool) -> Vec<DetailRow> {
    let tr = |en: &'static str, german: &'static str| if de { german } else { en };
    let text = |role| part(card, entities, role).map(|e| e.state.clone());
    let running = active(&entity.state);
    let whole = |role| number(card, entities, role).map(|n| format!("{n:.0}"));
    let layer = whole("layer").map(|l| match whole("layers") {
        Some(all) => format!("{l} / {all}"),
        None => l,
    });
    let mut rows: Vec<_> = [
        (tr("File", "Datei"), text("file")),
        (
            tr("Time left", "Restzeit"),
            time_left(card, entities).filter(|_| running),
        ),
        (tr("Layer", "Schicht"), layer.filter(|_| running)),
        (tr("Nozzle", "Düse"), heat(card, entities, "nozzle")),
        (tr("Bed", "Bett"), heat(card, entities, "bed")),
    ]
    .into_iter()
    .filter_map(|(label, value)| {
        Some(DetailRow::Info {
            label,
            value: value?,
        })
    })
    .collect();
    let option = |action, label: &str, confirm| DetailOption {
        action,
        value: Value::Null,
        label: label.into(),
        icon: "",
        on: false,
        confirm,
    };
    let mut options: Vec<_> = buttons(card, &entity.state, de)
        .iter()
        .map(|b| option(b.action, b.label, ""))
        .collect();
    if running && card.parts.contains_key("cancel") {
        options.push(option(
            "cancel",
            tr("Cancel print", "Druck abbrechen"),
            tr("Click again to cancel", "Nochmal klicken: abbrechen"),
        ));
    }
    if !options.is_empty() {
        rows.push(DetailRow::Choice { label: "", options });
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::light::{LightCard, state};
    use crate::panel::request;
    use serde_json::json;

    fn entity(id: &str, state: &str, unit: &str) -> Entity {
        Entity {
            entity_id: id.into(),
            domain: id.split('.').next().unwrap().into(),
            state: state.into(),
            name: "A".into(),
            icon: None,
            attrs: [("unit_of_measurement".to_string(), json!(unit))]
                .into_iter()
                .collect(),
            updated: None,
        }
    }

    fn card() -> Card {
        let card = json!({"id": "c1", "type": "printer", "entity": "sensor.p", "w": 3, "h": 2, "interval": 10, "parts": {
            "printer": "sensor.klipper", "progress": "sensor.done", "time_left": "sensor.left", "nozzle": "sensor.nozzle",
            "nozzle_target": "number.nozzle", "layer": "sensor.layer", "webcam": "camera.cam",
            "thumbnail": "camera.preview", "pause": "button.pause", "resume": "button.resume", "cancel": "button.cancel"}});
        let card: Card = serde_json::from_value(card).unwrap();
        card.check().unwrap();
        card
    }

    fn light(print: &str, klipper: &str, webcam: &str) -> LightCard {
        let layout = json!({"columns": 3, "cards": [card()]});
        let entities = [
            entity("sensor.p", print, ""),
            entity("sensor.klipper", klipper, ""),
            entity("sensor.done", "42.4", "%"),
            entity("sensor.left", "1.2", "h"),
            entity("sensor.nozzle", "209.7", "°C"),
            entity("number.nozzle", "215.0", "°C"),
            entity("sensor.layer", "12", ""),
            entity("camera.cam", webcam, ""),
            entity("camera.preview", "idle", ""),
        ];
        let layout = serde_json::from_value(layout).unwrap();
        state(&layout, &entities, true).cards.remove(0)
    }

    #[test]
    fn running_print_shows_progress_and_offers_its_actions() {
        let c = light("printing", "ready", "idle");
        assert_eq!(c.title, "3D-Drucker");
        assert_eq!(c.state, "druckt · 42 % · 1 h 12 min");
        assert_eq!(c.short, "1 h 12 min");
        assert_eq!(c.progress, Some(0.424));
        assert_eq!(c.picture.unwrap().kind, "webcam");
        let actions: Vec<_> = c.detail.iter().flat_map(DetailRow::actions).collect();
        let actions: Vec<_> = actions.iter().map(|a| a.0).collect();
        assert_eq!(actions, ["pause", "cancel"]);
        assert!(c.detail.contains(&DetailRow::Info {
            label: "Düse",
            value: "210 / 215 °C".into()
        }));
        for a in ["pause", "resume", "cancel"] {
            assert!(request(&card(), a, None).is_ok(), "{a}");
        }
        assert!(request(&card(), "emergency_stop", None).is_err());
        assert_eq!(light("paused", "ready", "idle").buttons[0].action, "resume");
    }

    #[test]
    fn idle_printer_has_no_actions_and_trouble_comes_first() {
        let idle = light("complete", "ready", "unavailable");
        assert_eq!((&*idle.state, idle.progress), ("fertig", None));
        assert_eq!(idle.picture.unwrap().kind, "thumbnail");
        assert!(idle.detail.iter().all(|r| r.actions().is_empty()));
        let off = light("standby", "error", "idle");
        assert_eq!((&*off.state, off.warn), ("Fehler", true));
    }

    #[test]
    fn parts_must_fit_their_role() {
        for (role, id) in [
            ("cancel", "switch.a"),
            ("webcam", "../x"),
            ("other", "sensor.a"),
        ] {
            let mut c = card();
            c.parts.insert(role.into(), id.into());
            assert!(c.check().is_err(), "{role}");
        }
    }

    #[test]
    fn durations_follow_the_unit_chosen_in_ha() {
        assert_eq!(duration(minutes(0.5, None)), "30 min");
        assert_eq!(duration(minutes(5400.0, Some("s"))), "1 h 30 min");
    }
}
