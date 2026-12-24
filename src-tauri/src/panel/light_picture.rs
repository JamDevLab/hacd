//! What a light panel card shows besides text: a picture, a history graph or a map position.
//! Only says that there is one; the panel asks for the content by card id (`app/light_fetch.rs`).

use super::light::num;
use super::{Card, CardType};
use crate::ha::entities::Entity;
use crate::ha::tiles;
use serde::Serialize;
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Debug, Serialize, PartialEq)]
pub struct LightPicture {
    /// "camera", "webcam", "thumbnail", "art" or "avatar".
    pub kind: &'static str,
    /// Changes with the picture. A hash, because HA's picture paths contain an access token.
    pub key: u64,
    /// Reload time; 0 = only when `key` changes.
    pub seconds: u32,
}

/// Fractions of the world map (see `tiles::world`) and the accuracy radius in metres.
#[derive(Debug, Serialize, PartialEq)]
pub struct LightPosition {
    pub x: f64,
    pub y: f64,
    pub accuracy_m: Option<f64>,
}

pub fn picture(card: &Card, entity: &Entity) -> Option<LightPicture> {
    let path = entity.picture();
    let of_path = |kind| {
        let mut hasher = DefaultHasher::new();
        path?.hash(&mut hasher);
        Some(LightPicture {
            kind,
            key: hasher.finish(),
            seconds: 0,
        })
    };
    match card.kind {
        CardType::Camera if entity.state != "unavailable" => {
            // Turned or another camera chosen in the settings: load it again.
            let mut hasher = DefaultHasher::new();
            (card.rotate, &card.entity).hash(&mut hasher);
            Some(LightPicture {
                kind: "camera",
                key: hasher.finish(),
                seconds: card.interval.max(5),
            })
        }
        CardType::MediaPlayer => of_path("art"),
        // An icon of its own wins, like in the web panel.
        CardType::Person if card.icon.is_empty() => of_path("avatar"),
        _ => None,
    }
}

pub fn position(card: &Card, entity: &Entity) -> Option<LightPosition> {
    if card.kind != CardType::Person {
        return None;
    }
    let (x, y) = tiles::world(num(entity, "latitude")?, num(entity, "longitude")?)?;
    Some(LightPosition {
        x,
        y,
        accuracy_m: num(entity, "gps_accuracy").filter(|a| *a > 0.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn case(kind: &str, id: &str, attrs: serde_json::Value) -> (Card, Entity) {
        let card = json!({"id": "c1", "type": kind, "entity": id});
        let entity = Entity {
            entity_id: id.into(),
            domain: kind.into(),
            state: "home".into(),
            name: "A".into(),
            icon: None,
            attrs: attrs.as_object().unwrap().clone(),
            updated: None,
        };
        (serde_json::from_value(card).unwrap(), entity)
    }

    #[test]
    fn picture_key_follows_the_path_without_revealing_it() {
        let art = |path: &str| {
            let (c, e) = case(
                "media_player",
                "media_player.a",
                json!({ "entity_picture": path }),
            );
            picture(&c, &e).unwrap()
        };
        let one = art("/api/x?token=secret&cache=1");
        assert_eq!(one, art("/api/x?token=secret&cache=1"));
        assert_ne!(one.key, art("/api/x?token=secret&cache=2").key);
        assert!(!serde_json::to_string(&one).unwrap().contains("secret"));
    }

    #[test]
    fn cover_from_the_internet_uses_the_copy_on_ha() {
        let both =
            json!({"entity_picture": "https://cdn.example/a", "entity_picture_local": "/api/a"});
        let (_, e) = case("media_player", "media_player.a", both);
        assert_eq!(e.picture(), Some("/api/a"));
        let none = json!({"entity_picture": "/api/b", "entity_picture_local": null});
        let (_, e) = case("media_player", "media_player.a", none);
        assert_eq!(e.picture(), Some("/api/b"));
    }

    #[test]
    fn own_icon_replaces_the_avatar() {
        let (mut c, e) = case("person", "person.a", json!({"entity_picture": "/a.png"}));
        assert_eq!(picture(&c, &e).unwrap().kind, "avatar");
        c.icon = "home".into();
        assert_eq!(picture(&c, &e), None);
    }

    #[test]
    fn only_persons_with_coordinates_have_a_position() {
        let gps = json!({"latitude": 0.0, "longitude": 0.0, "gps_accuracy": 0});
        let (c, e) = case("person", "person.a", gps.clone());
        let at = position(&c, &e).unwrap();
        assert_eq!((at.x, at.y, at.accuracy_m), (0.5, 0.5, None));
        let (c, e) = case("person", "person.a", json!({}));
        assert_eq!(position(&c, &e), None);
        let (c, e) = case("sensor", "sensor.a", gps);
        assert_eq!(position(&c, &e), None);
    }
}
