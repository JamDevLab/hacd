//! Webhook payloads (`POST /api/webhook/<webhook_id>`) and response handling.

use super::HaError;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SensorType {
    Sensor,
    BinarySensor,
}

/// One sensor as HA sees it. `unique_id` must never change (see CLAUDE.md "Must not break").
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sensor {
    #[serde(rename = "type")]
    pub kind: SensorType,
    pub unique_id: &'static str,
    pub name: &'static str,
    pub state: Value,
    pub icon: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_class: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_of_measurement: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_class: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_category: Option<&'static str>,
    /// Sent with every update; HA resets them when omitted.
    pub attributes: Value,
    /// Only sent when switching a sensor on or off (`register_sensor`), see ha-protocol.md.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
}

impl Sensor {
    pub fn new(
        kind: SensorType,
        unique_id: &'static str,
        name: &'static str,
        icon: &'static str,
        state: Value,
    ) -> Self {
        Self {
            kind,
            unique_id,
            name,
            state,
            icon,
            device_class: None,
            unit_of_measurement: None,
            state_class: None,
            entity_category: None,
            attributes: json!({}),
            disabled: None,
        }
    }

    pub fn device_class(mut self, v: &'static str) -> Self {
        self.device_class = Some(v);
        self
    }

    /// Numeric reading with unit; HA keeps long-term statistics for it.
    pub fn measurement(mut self, unit: &'static str) -> Self {
        self.unit_of_measurement = Some(unit);
        self.state_class = Some("measurement");
        self
    }

    pub fn category(mut self, v: &'static str) -> Self {
        self.entity_category = Some(v);
        self
    }

    pub fn attributes(mut self, v: Value) -> Self {
        self.attributes = v;
        self
    }

    pub fn disabled(mut self, v: bool) -> Self {
        self.disabled = Some(v);
        self
    }
}

pub fn register_sensor_body(sensor: &Sensor) -> Value {
    json!({ "type": "register_sensor", "data": sensor })
}

/// Always sends `icon` and `attributes`: HA resets them to defaults when omitted.
pub fn update_sensor_states_body(sensors: &[Sensor]) -> Value {
    let data: Vec<Value> = sensors
        .iter()
        .map(|s| {
            json!({
                "type": s.kind,
                "unique_id": s.unique_id,
                "state": s.state,
                "icon": s.icon,
                "attributes": s.attributes,
            })
        })
        .collect();
    json!({ "type": "update_sensor_states", "data": data })
}

/// Feeds the device_tracker that HA creates for every registered device.
pub fn update_location_body(home: bool) -> Value {
    let name = if home { "home" } else { "not_home" };
    json!({ "type": "update_location", "data": { "location_name": name } })
}

/// Button press on a notification, as the official apps report it, so automations can
/// trigger on `event_type: mobile_app_notification_action` with `event_data.action`.
pub fn notification_action_body(
    action: &str,
    tag: Option<&str>,
    reply_text: Option<&str>,
    device_id: &str,
) -> Value {
    let mut event_data = json!({ "action": action, "device_id": device_id });
    if let Some(tag) = tag {
        event_data["tag"] = json!(tag);
    }
    if let Some(reply) = reply_text {
        event_data["reply_text"] = json!(reply);
    }
    json!({
        "type": "fire_event",
        "data": { "event_type": "mobile_app_notification_action", "event_data": event_data },
    })
}

/// A pressed event hotkey. `name` is what the user typed in the settings.
pub fn hotkey_event_body(name: &str, keys: &str, device_id: &str) -> Value {
    json!({
        "type": "fire_event",
        "data": {
            "event_type": "hacd_hotkey",
            "event_data": { "name": name, "keys": keys, "device_id": device_id },
        },
    })
}

/// Outcome of a PC command, so automations can react to
/// `event_type: hacompanion_command_result`. Never contains secrets.
pub fn command_result_body(
    command: &str,
    success: bool,
    error: Option<&str>,
    device_id: &str,
) -> Value {
    let mut event_data = json!({ "command": command, "success": success, "device_id": device_id });
    if let Some(error) = error {
        event_data["error"] = json!(error);
    }
    json!({
        "type": "fire_event",
        "data": { "event_type": "hacompanion_command_result", "event_data": event_data },
    })
}

/// Turns a raw webhook answer into JSON. HA returns 410 for retired ids and an empty
/// 200 for ids it never knew; every real answer has at least `{}`.
pub fn parse_webhook_response(status: u16, body: &str) -> Result<Value, HaError> {
    match status {
        410 => Err(HaError::RegistrationGone),
        200 | 201 if body.trim().is_empty() => Err(HaError::RegistrationGone),
        200 | 201 => {
            serde_json::from_str(body).map_err(|e| HaError::InvalidResponse(e.to_string()))
        }
        _ => Err(HaError::UnexpectedStatus { status }),
    }
}

/// Unique ids that HA reported as `not_registered` in an `update_sensor_states` answer.
pub fn not_registered_ids(response: &Value) -> Vec<String> {
    let Ok(map) = serde_json::from_value::<HashMap<String, Value>>(response.clone()) else {
        return Vec::new();
    };
    let mut ids: Vec<String> = map
        .into_iter()
        .filter(|(_, v)| v["error"]["code"] == "not_registered")
        .map(|(k, _)| k)
        .collect();
    ids.sort();
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cpu(state: f64) -> Sensor {
        Sensor::new(
            SensorType::Sensor,
            "cpu_usage",
            "CPU usage",
            "mdi:cpu-64-bit",
            json!(state),
        )
        .measurement("%")
    }

    #[test]
    fn register_body_has_type_and_sensor_fields() {
        let v = register_sensor_body(&cpu(12.5));
        assert_eq!(v["type"], "register_sensor");
        assert_eq!(v["data"]["type"], "sensor");
        assert_eq!(v["data"]["unique_id"], "cpu_usage");
        assert_eq!(v["data"]["unit_of_measurement"], "%");
        assert!(v["data"].get("device_class").is_none());
        assert!(v["data"].get("disabled").is_none());
    }

    #[test]
    fn disabled_is_sent_only_when_set() {
        let v = register_sensor_body(&cpu(1.0).disabled(true));
        assert_eq!(v["data"]["disabled"], true);
    }

    #[test]
    fn update_body_carries_attributes() {
        let s = cpu(1.0).attributes(json!({"free_gb": 3.5}));
        let v = update_sensor_states_body(&[s]);
        assert_eq!(v["data"][0]["attributes"]["free_gb"], 3.5);
    }

    #[test]
    fn update_body_always_includes_icon_and_attributes() {
        let v = update_sensor_states_body(&[cpu(3.0)]);
        assert_eq!(v["type"], "update_sensor_states");
        let item = &v["data"][0];
        assert_eq!(item["icon"], "mdi:cpu-64-bit");
        assert!(item["attributes"].is_object());
        assert_eq!(item["state"], 3.0);
    }

    #[test]
    fn notification_action_fires_mobile_app_event() {
        let v = notification_action_body("OPEN_DOOR", Some("door"), None, "dev-1");
        assert_eq!(v["type"], "fire_event");
        assert_eq!(v["data"]["event_type"], "mobile_app_notification_action");
        assert_eq!(
            v["data"]["event_data"],
            json!({"action": "OPEN_DOOR", "tag": "door", "device_id": "dev-1"})
        );
        let no_tag = notification_action_body("X", None, Some("on my way"), "dev-1");
        assert!(no_tag["data"]["event_data"].get("tag").is_none());
        assert_eq!(no_tag["data"]["event_data"]["reply_text"], "on my way");
    }

    #[test]
    fn location_uses_the_state_names_of_device_trackers() {
        assert_eq!(
            update_location_body(true),
            json!({"type": "update_location", "data": {"location_name": "home"}})
        );
        assert_eq!(
            update_location_body(false)["data"]["location_name"],
            "not_home"
        );
    }

    #[test]
    fn command_result_fires_event_with_optional_error() {
        let ok = command_result_body("command_lock", true, None, "dev-1");
        assert_eq!(ok["data"]["event_type"], "hacompanion_command_result");
        assert_eq!(
            ok["data"]["event_data"],
            json!({"command": "command_lock", "success": true, "device_id": "dev-1"})
        );
        let failed = command_result_body("command_lock", false, Some("disabled"), "dev-1");
        assert_eq!(failed["data"]["event_data"]["error"], "disabled");
    }

    #[test]
    fn status_410_and_empty_200_mean_registration_gone() {
        assert!(matches!(
            parse_webhook_response(410, ""),
            Err(HaError::RegistrationGone)
        ));
        assert!(matches!(
            parse_webhook_response(200, ""),
            Err(HaError::RegistrationGone)
        ));
    }

    #[test]
    fn other_errors_are_unexpected_status() {
        assert!(matches!(
            parse_webhook_response(400, "{}"),
            Err(HaError::UnexpectedStatus { status: 400 })
        ));
    }

    #[test]
    fn finds_not_registered_sensors_in_update_response() {
        let body = include_str!("../../tests/fixtures/ha/update_sensor_states_response.json");
        let v = parse_webhook_response(200, body).unwrap();
        assert_eq!(not_registered_ids(&v), vec!["ram_usage".to_string()]);
    }
}
