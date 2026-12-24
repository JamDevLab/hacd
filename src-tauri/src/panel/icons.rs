//! Icon names (Material Design Icons, without prefix) for the light panel, which draws them from a font.
//! Same choice as the web panel: the card's own icon, else HA's entity icon, else the type's default.

use super::{Card, CardType};

/// The fixed picker keys of the web panel (`customIcons.ts`).
const PICKER: [(&str, &str); 32] = [
    ("power", "power"),
    ("lightbulb", "lightbulb-outline"),
    ("lamp", "lamp-outline"),
    ("play", "play"),
    ("home", "home-outline"),
    ("bell", "bell-outline"),
    ("lock", "lock-outline"),
    ("shield", "shield-home-outline"),
    ("star", "star-outline"),
    ("fan", "fan"),
    ("thermometer", "thermometer"),
    ("fire", "fire"),
    ("snowflake", "snowflake"),
    ("water", "water-outline"),
    ("sprinkler", "sprinkler"),
    ("sun", "weather-sunny"),
    ("garage", "garage"),
    ("door", "door"),
    ("window", "window-open-variant"),
    ("blinds", "blinds-horizontal"),
    ("sofa", "sofa-outline"),
    ("bed", "bed-outline"),
    ("coffee", "coffee-outline"),
    ("tv", "television"),
    ("speaker", "speaker"),
    ("music", "music"),
    ("camera", "cctv"),
    ("car", "car-outline"),
    ("washer", "washing-machine"),
    ("vacuum", "robot-vacuum"),
    ("flash", "flash"),
    ("person", "account"),
];

pub fn name(card: &Card, entity_icon: Option<&str>) -> String {
    if let Some(mdi) = card.icon.strip_prefix("mdi-") {
        return mdi.into();
    }
    if let Some((_, mdi)) = PICKER.iter().find(|(k, _)| *k == card.icon) {
        return (*mdi).into();
    }
    if let Some(mdi) = entity_icon.and_then(|i| i.strip_prefix("mdi:")) {
        return mdi.into();
    }
    default(card.kind).into()
}

fn default(kind: CardType) -> &'static str {
    match kind {
        CardType::Light => "lightbulb-outline",
        CardType::Cover => "window-shutter",
        CardType::Climate => "thermostat",
        CardType::MediaPlayer => "play-pause",
        CardType::Person => "account",
        CardType::Camera => "cctv",
        CardType::Lock => "lock",
        CardType::Vacuum => "robot-vacuum",
        CardType::Humidifier => "water-percent",
        CardType::Alarm => "shield-home-outline",
        CardType::Weather => "weather-partly-cloudy",
        CardType::Sensor => "chart-line",
        CardType::Printer => "printer-3d-nozzle",
        CardType::Button => "gesture-tap-button",
        CardType::Spacer => "",
        CardType::Command => "console",
        CardType::Assist => "comment-processing-outline",
        CardType::Entity | CardType::Switch | CardType::Custom => "toggle-switch-outline",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(icon: &str) -> Card {
        let mut c = Card::basic("c1".into(), CardType::Light, "light.a");
        c.icon = icon.into();
        c
    }

    #[test]
    fn own_icon_beats_entity_icon_beats_default() {
        assert_eq!(
            name(&card("mdi-sofa-outline"), Some("mdi:lamp")),
            "sofa-outline"
        );
        assert_eq!(name(&card("fire"), None), "fire");
        assert_eq!(name(&card(""), Some("mdi:lamp")), "lamp");
        assert_eq!(name(&card(""), None), "lightbulb-outline");
    }
}
