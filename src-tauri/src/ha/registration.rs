//! `POST /api/mobile_app/registrations` request and response.

use serde::{Deserialize, Serialize};

pub const APP_ID: &str = "de.jamdevlab.hacompanion";
pub const APP_NAME: &str = "HA Companion Desktop";

#[derive(Debug, Serialize)]
pub struct RegistrationRequest {
    pub app_id: &'static str,
    pub app_name: &'static str,
    pub app_version: String,
    pub device_name: String,
    /// Stable per install: without it every re-register creates a new device in HA.
    pub device_id: String,
    pub manufacturer: String,
    pub model: String,
    pub os_name: String,
    /// HA indexes this without a default, so it is always sent.
    pub os_version: String,
    pub supports_encryption: bool,
    pub app_data: AppData,
}

#[derive(Debug, Serialize)]
pub struct AppData {
    /// Makes HA create `notify.mobile_app_<device>`; the channel itself is opened over WebSocket (M2).
    pub push_websocket_channel: bool,
}

impl RegistrationRequest {
    pub fn new(device_id: &str, device_name: &str, os_name: &str, os_version: &str) -> Self {
        Self {
            app_id: APP_ID,
            app_name: APP_NAME,
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            device_name: device_name.to_string(),
            device_id: device_id.to_string(),
            manufacturer: "PC".to_string(),
            model: "Desktop".to_string(),
            os_name: os_name.to_string(),
            os_version: os_version.to_string(),
            supports_encryption: false,
            app_data: AppData {
                push_websocket_channel: true,
            },
        }
    }

    pub fn hardware(mut self, manufacturer: String, model: String) -> Self {
        self.manufacturer = manufacturer;
        self.model = model;
        self
    }

    /// `update_registration` webhook with the same values, so HA's device page follows app,
    /// OS and name changes. Only these keys are allowed; extra ones make HA drop the update.
    pub fn update_body(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "update_registration",
            "data": {
                "app_version": self.app_version,
                "device_name": self.device_name,
                "manufacturer": self.manufacturer,
                "model": self.model,
                "os_version": self.os_version,
                "app_data": self.app_data,
            },
        })
    }
}

/// 201 response. `cloudhook_url`, `remote_ui_url` and `secret` are ignored for now.
#[derive(Debug, Deserialize)]
pub struct RegistrationResponse {
    pub webhook_id: String,
}

/// The webhook id is a credential and ends up in a URL path: HA sends 64 hex characters.
/// Anything else is refused so it cannot steer the request to another path.
pub fn valid_webhook_id(id: &str) -> bool {
    (32..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_contains_all_required_fields() {
        let req = RegistrationRequest::new("dev-1", "Office PC", "Linux", "6.6");
        let v = serde_json::to_value(&req).unwrap();
        for key in [
            "app_id",
            "app_name",
            "app_version",
            "device_name",
            "manufacturer",
            "model",
            "os_name",
            "os_version",
            "device_id",
        ] {
            assert!(v[key].is_string(), "missing {key}");
        }
        assert_eq!(v["supports_encryption"], false);
        assert_eq!(v["app_data"]["push_websocket_channel"], true);
    }

    #[test]
    fn update_body_has_only_allowed_keys() {
        let req = RegistrationRequest::new("dev-1", "Office PC", "Windows", "11")
            .hardware("LENOVO".into(), "ThinkPad".into());
        let v = req.update_body();
        assert_eq!(v["type"], "update_registration");
        let mut keys: Vec<_> = v["data"].as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "app_data",
                "app_version",
                "device_name",
                "manufacturer",
                "model",
                "os_version"
            ]
        );
        assert_eq!(v["data"]["model"], "ThinkPad");
        assert_eq!(v["data"]["app_data"]["push_websocket_channel"], true);
    }

    #[test]
    fn parses_registration_response_fixture() {
        let body = include_str!("../../tests/fixtures/ha/registration_response.json");
        let resp: RegistrationResponse = serde_json::from_str(body).unwrap();
        assert_eq!(resp.webhook_id.len(), 64);
    }

    #[test]
    fn webhook_id_must_be_plain_alphanumeric() {
        let body = include_str!("../../tests/fixtures/ha/registration_response.json");
        let resp: RegistrationResponse = serde_json::from_str(body).unwrap();
        assert!(valid_webhook_id(&resp.webhook_id));

        let long = "a".repeat(32);
        assert!(valid_webhook_id(&long));
        for bad in [
            String::new(),
            "short".into(),
            format!("{long}?x"),
            format!("{long}/../admin"),
            format!("{long}#frag"),
            format!("{long} "),
        ] {
            assert!(!valid_webhook_id(&bad), "{bad}");
        }
    }
}
