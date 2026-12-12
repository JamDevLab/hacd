//! The only way to build a service call: domain and service must be in the allowlist.

use super::entities::is_entity_id;
use serde_json::{Map, Value};

const ALLOWED: &[(&str, &[&str])] = &[
    ("light", &["turn_on", "turn_off", "toggle"]),
    ("switch", &["turn_on", "turn_off", "toggle"]),
    ("fan", &["turn_on", "turn_off", "toggle"]),
    ("input_boolean", &["turn_on", "turn_off", "toggle"]),
    ("automation", &["toggle"]),
    (
        "cover",
        &[
            "open_cover",
            "close_cover",
            "stop_cover",
            "set_cover_position",
            "toggle",
        ],
    ),
    (
        "climate",
        &[
            "set_temperature",
            "set_hvac_mode",
            "set_fan_mode",
            "set_swing_mode",
            "set_preset_mode",
            "turn_on",
            "turn_off",
        ],
    ),
    ("lock", &["lock", "unlock"]),
    (
        "vacuum",
        &["start", "pause", "stop", "return_to_base", "locate"],
    ),
    ("humidifier", &["turn_on", "turn_off", "set_humidity"]),
    (
        "alarm_control_panel",
        &[
            "alarm_arm_home",
            "alarm_arm_away",
            "alarm_arm_night",
            "alarm_disarm",
        ],
    ),
    ("scene", &["turn_on"]),
    ("script", &["turn_on"]),
    ("button", &["press"]),
    ("input_button", &["press"]),
    (
        "media_player",
        &[
            "media_play_pause",
            "media_play",
            "media_pause",
            "media_next_track",
            "media_previous_track",
            "volume_up",
            "volume_down",
            "volume_set",
            "volume_mute",
            "media_seek",
            "turn_on",
            "turn_off",
        ],
    ),
    ("homeassistant", &["toggle", "turn_on", "turn_off"]),
];

/// Keys that would retarget the call; the target is always the one `entity_id`.
const TARGET_KEYS: [&str; 5] = ["entity_id", "device_id", "area_id", "floor_id", "label_id"];

pub fn is_allowed(domain: &str, service: &str) -> bool {
    ALLOWED
        .iter()
        .any(|(d, services)| *d == domain && services.contains(&service))
}

/// One checked service call on one entity.
#[derive(Debug, Clone, PartialEq)]
pub struct ServiceRequest {
    pub(super) domain: String,
    pub(super) service: String,
    pub(super) entity_id: String,
    pub(super) data: Map<String, Value>,
}

impl ServiceRequest {
    pub fn new(
        domain: &str,
        service: &str,
        entity_id: &str,
        data: Map<String, Value>,
    ) -> Result<Self, String> {
        if !is_allowed(domain, service) {
            return Err(format!("service {domain}.{service} is not allowed"));
        }
        if !is_entity_id(entity_id) {
            return Err(format!("\"{entity_id}\" is not an entity id"));
        }
        if TARGET_KEYS.iter().any(|k| data.contains_key(*k)) {
            return Err("service data must not choose a target".into());
        }
        Ok(Self {
            domain: domain.into(),
            service: service.into(),
            entity_id: entity_id.into(),
            data,
        })
    }

    pub fn domain(&self) -> &str {
        &self.domain
    }

    pub fn service(&self) -> &str {
        &self.service
    }

    pub fn entity_id(&self) -> &str {
        &self.entity_id
    }

    pub fn data(&self) -> &Map<String, Value> {
        &self.data
    }

    pub fn simple(domain: &str, service: &str, entity_id: &str) -> Result<Self, String> {
        Self::new(domain, service, entity_id, Map::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ha::entities::toggle_service;
    use serde_json::json;

    #[test]
    fn allowlist_accepts_known_and_refuses_the_rest() {
        assert!(is_allowed("light", "turn_on"));
        assert!(is_allowed("homeassistant", "toggle"));
        assert!(!is_allowed("shell_command", "anything"));
        assert!(!is_allowed("homeassistant", "restart"));
        assert!(!is_allowed("light", "turn_on; rm"));
        assert!(!is_allowed("script", "reload"));
    }

    #[test]
    fn every_toggle_service_is_allowed() {
        for d in crate::ha::entities::SUPPORTED_DOMAINS {
            let (domain, service) = toggle_service(&format!("{d}.x")).unwrap();
            assert!(is_allowed(domain, service), "{domain}.{service}");
        }
    }

    #[test]
    fn rejects_bad_entity_and_retargeting_data() {
        assert!(ServiceRequest::simple("light", "toggle", "light.desk").is_ok());
        assert!(ServiceRequest::simple("light", "toggle", "desk").is_err());
        assert!(ServiceRequest::simple("light", "toggle", "light.a b").is_err());
        let data = json!({"entity_id": "all"}).as_object().unwrap().clone();
        assert!(ServiceRequest::new("light", "turn_off", "light.desk", data).is_err());
        assert!(ServiceRequest::simple("lock", "open", "lock.door").is_err());
    }
}
