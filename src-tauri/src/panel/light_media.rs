//! Detail rows of a media player: position, transport buttons, volume and mute.

use super::Card;
use super::light::num;
use super::light_controls::{MEDIA_OFF, main_control};
use super::light_detail::{DetailOption, DetailRow};
use crate::ha::entities::Entity;
use crate::ha::history::parse_iso;
use serde_json::{Value, json};

// MediaPlayerEntityFeature bits, same as `media.ts`.
const SEEK: u64 = 2;
const VOLUME: u64 = 4;
const PREVIOUS: u64 = 16;
const NEXT: u64 = 32;

pub fn rows(card: &Card, entity: &Entity, de: bool) -> Vec<DetailRow> {
    let tr = |en: &'static str, german: &'static str| if de { german } else { en };
    let features = entity
        .attrs
        .get("supported_features")
        .and_then(Value::as_u64);
    // Without a bitmask everything is offered.
    let can = |bit| features.is_none_or(|f| f & bit != 0);
    let button = |action, icon, label: &str| DetailOption {
        action,
        value: Value::Null,
        label: label.into(),
        icon,
        on: false,
        confirm: "",
    };
    if MEDIA_OFF.contains(&entity.state.as_str()) {
        let on = button("on", "power", tr("Switch on", "Einschalten"));
        return vec![DetailRow::Choice {
            label: "",
            options: vec![on],
        }];
    }
    let playing = entity.state == "playing";
    let mut rows = Vec::new();
    let duration = num(entity, "media_duration").filter(|d| *d > 0.0);
    if let (Some(position), Some(duration), true) =
        (num(entity, "media_position"), duration, can(SEEK))
    {
        let at = entity
            .attrs
            .get("media_position_updated_at")
            .and_then(Value::as_str);
        rows.push(DetailRow::Seek {
            label: "Position",
            position,
            duration,
            since: at.filter(|_| playing).and_then(parse_iso),
        });
    }
    let mut options = Vec::new();
    if can(PREVIOUS) {
        options.push(button(
            "previous",
            "skip-previous",
            tr("Previous", "Zurück"),
        ));
    }
    let icon = if playing { "pause" } else { "play" };
    options.push(button(
        "play_pause",
        icon,
        tr("Play/pause", "Wiedergabe/Pause"),
    ));
    if can(NEXT) {
        options.push(button("next", "skip-next", tr("Next", "Weiter")));
    }
    options.push(button("off", "power", tr("Switch off", "Ausschalten")));
    rows.push(DetailRow::Choice { label: "", options });
    if let Some(control) = main_control(card, entity, true).filter(|_| can(VOLUME)) {
        rows.push(DetailRow::Control {
            label: tr("Volume", "Lautstärke"),
            control,
        });
        let muted = entity.attrs.get("is_volume_muted") == Some(&Value::Bool(true));
        let sound = |value, icon, label: &str| DetailOption {
            action: "mute",
            value: json!(value),
            label: label.into(),
            icon,
            on: muted == (value == 1),
            confirm: "",
        };
        rows.push(DetailRow::Choice {
            label: "",
            options: vec![
                sound(0, "volume-high", tr("Sound on", "Ton an")),
                sound(1, "volume-off", tr("Mute", "Stumm")),
            ],
        });
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(state: &str, attrs: Value) -> Vec<DetailRow> {
        let card = json!({"id": "c1", "type": "media_player", "entity": "media_player.a"});
        let entity = Entity {
            entity_id: "media_player.a".into(),
            domain: "media_player".into(),
            state: state.into(),
            name: "A".into(),
            icon: None,
            attrs: attrs.as_object().unwrap().clone(),
            updated: None,
        };
        rows(&serde_json::from_value(card).unwrap(), &entity, true)
    }

    #[test]
    fn position_only_runs_while_playing() {
        let attrs = json!({"media_position": 10, "media_duration": 200,
            "media_position_updated_at": "1970-01-01T00:01:00+00:00"});
        let since = |state| match player(state, attrs.clone()).remove(0) {
            DetailRow::Seek { since, .. } => since,
            other => panic!("{other:?}"),
        };
        assert_eq!(since("playing"), Some(60.0));
        assert_eq!(since("paused"), None);
    }

    #[test]
    fn only_supported_features_are_offered() {
        let attrs = json!({"media_position": 10, "media_duration": 200, "volume_level": 0.5,
            "supported_features": NEXT});
        let rows = player("playing", attrs);
        let actions: Vec<_> = rows
            .iter()
            .flat_map(DetailRow::actions)
            .map(|a| a.0)
            .collect();
        assert_eq!(actions, ["play_pause", "next", "off"]);
        assert_eq!(player("off", json!({"volume_level": 0.5})).len(), 1);
    }
}
