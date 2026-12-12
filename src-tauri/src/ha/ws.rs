//! WebSocket API messages (pure). The connection itself lives in `ws_client`.
//! Shapes: docs/research/ha-protocol.md section 3.

use super::HaError;
use super::services::ServiceRequest;
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::{Duration, SystemTime};
use url::Url;

/// Messages HA sends us. Unknown types end up in `Other` and are ignored.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Incoming {
    AuthRequired,
    AuthOk,
    AuthInvalid {
        #[serde(default)]
        message: String,
    },
    Result {
        id: u64,
        success: bool,
        #[serde(default)]
        error: Option<WsError>,
    },
    Event {
        id: u64,
        event: Value,
    },
    Pong {
        id: u64,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct WsError {
    pub code: String,
    #[serde(default)]
    pub message: String,
}

pub fn parse(text: &str) -> Result<Incoming, HaError> {
    serde_json::from_str(text).map_err(|e| HaError::InvalidResponse(e.to_string()))
}

/// `http(s)://host:8123/...` → `ws(s)://host:8123/api/websocket`.
pub fn websocket_url(base: &Url) -> Url {
    let mut url = base.join("api/websocket").expect("static path joins");
    let scheme = if base.scheme() == "https" {
        "wss"
    } else {
        "ws"
    };
    url.set_scheme(scheme)
        .expect("ws and wss are valid schemes");
    url
}

pub fn auth(token: &str) -> String {
    json!({ "type": "auth", "access_token": token }).to_string()
}

pub fn push_channel(id: u64, webhook_id: &str) -> String {
    json!({
        "id": id,
        "type": "mobile_app/push_notification_channel",
        "webhook_id": webhook_id,
        "support_confirm": true,
    })
    .to_string()
}

pub fn push_confirm(id: u64, webhook_id: &str, confirm_id: &str) -> String {
    json!({
        "id": id,
        "type": "mobile_app/push_notification_confirm",
        "webhook_id": webhook_id,
        "confirm_id": confirm_id,
    })
    .to_string()
}

pub fn subscribe_entities(id: u64) -> String {
    json!({ "id": id, "type": "subscribe_entities" }).to_string()
}

pub fn call_service(id: u64, call: &ServiceRequest) -> String {
    let mut msg = json!({
        "id": id,
        "type": "call_service",
        "domain": call.domain,
        "service": call.service,
        "target": { "entity_id": call.entity_id },
    });
    if !call.data.is_empty() {
        msg["service_data"] = call.data.clone().into();
    }
    msg.to_string()
}

pub fn ping(id: u64) -> String {
    json!({ "id": id, "type": "ping" }).to_string()
}

/// Wait before reconnect attempt `n` (0-based): 1 s, 2 s, 4 s ... capped at 60 s.
/// shortcut: no jitter, fine for one client per HA; add jitter if many clients reconnect at once.
pub fn backoff(attempt: u32) -> Duration {
    Duration::from_secs(1u64 << attempt.min(6)).min(Duration::from_secs(60))
}

/// True if the wall clock jumped by more than 2x `interval` between two ticks, which means the
/// machine was suspended (tokio timers do not count suspend time). A clock that went backwards
/// counts as "not slept".
pub fn resumed_from_sleep(prev: SystemTime, now: SystemTime, interval: Duration) -> bool {
    now.duration_since(prev).is_ok_and(|d| d > interval * 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_resume_only_after_a_big_forward_jump() {
        let t0 = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);
        let iv = Duration::from_secs(30);
        assert!(!resumed_from_sleep(t0, t0 + Duration::from_secs(31), iv));
        assert!(!resumed_from_sleep(t0, t0 + Duration::from_secs(60), iv));
        assert!(resumed_from_sleep(t0, t0 + Duration::from_secs(61), iv));
        assert!(!resumed_from_sleep(t0, t0 - Duration::from_secs(500), iv));
    }

    #[test]
    fn parses_auth_and_result_messages() {
        assert_eq!(
            parse(r#"{"type":"auth_required","ha_version":"2026.12.0"}"#).unwrap(),
            Incoming::AuthRequired
        );
        assert_eq!(
            parse(r#"{"type":"auth_invalid","message":"Invalid access token or password"}"#)
                .unwrap(),
            Incoming::AuthInvalid {
                message: "Invalid access token or password".into()
            }
        );
        let r = parse(include_str!("../../tests/fixtures/ha/ws_result_error.json")).unwrap();
        assert!(matches!(
            r,
            Incoming::Result { id: 1, success: false, error: Some(WsError { ref code, .. }) } if code == "unauthorized"
        ));
    }

    #[test]
    fn unknown_message_types_are_ignored() {
        assert_eq!(
            parse(r#"{"type":"something_new","id":3}"#).unwrap(),
            Incoming::Other
        );
    }

    #[test]
    fn builds_websocket_url_from_base() {
        let http = Url::parse("http://127.0.0.1:8123").unwrap();
        assert_eq!(
            websocket_url(&http).as_str(),
            "ws://127.0.0.1:8123/api/websocket"
        );
        let https = Url::parse("https://ha.example.org/").unwrap();
        assert_eq!(
            websocket_url(&https).as_str(),
            "wss://ha.example.org/api/websocket"
        );
    }

    #[test]
    fn push_channel_requests_confirmations() {
        let v: Value = serde_json::from_str(&push_channel(4, "abc")).unwrap();
        assert_eq!(v["type"], "mobile_app/push_notification_channel");
        assert_eq!(v["support_confirm"], true);
        assert_eq!(v["id"], 4);
    }

    #[test]
    fn call_service_targets_one_entity() {
        let req = ServiceRequest::simple("light", "toggle", "light.desk").unwrap();
        let v: Value = serde_json::from_str(&call_service(7, &req)).unwrap();
        assert_eq!(
            v,
            json!({"id": 7, "type": "call_service", "domain": "light", "service": "toggle",
                   "target": {"entity_id": "light.desk"}})
        );
    }

    #[test]
    fn call_service_sends_data_as_service_data() {
        let data = json!({"brightness_pct": 40}).as_object().unwrap().clone();
        let req = ServiceRequest::new("light", "turn_on", "light.desk", data).unwrap();
        let v: Value = serde_json::from_str(&call_service(8, &req)).unwrap();
        assert_eq!(v["service_data"], json!({"brightness_pct": 40}));
    }

    #[test]
    fn backoff_doubles_and_caps_at_60s() {
        let secs: Vec<u64> = (0..9).map(|n| backoff(n).as_secs()).collect();
        assert_eq!(secs, [1, 2, 4, 8, 16, 32, 60, 60, 60]);
    }
}
