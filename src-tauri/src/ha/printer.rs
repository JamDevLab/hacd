//! The entities of a 3D printer from the Moonraker integration (Klipper). Their ids depend on the language of
//! HA, so they are found by `unique_id` in the entity registry (docs/research/ha-protocol.md section 8).

use super::ws_client::{self, SessionEnd, WsStream};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::Duration;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use url::Url;

const TIMEOUT: Duration = Duration::from_secs(15);
/// There is no (such) printer; the UI has its own text for it.
pub const NOT_FOUND: &str = "no_printer";
const PRINT_STATE: &str = "print_state";
const THUMBNAIL: &str = "thumbnail";

/// Role on the card, key of the integration in `unique_id`, domain.
const ROLES: [(&str, &str, &str); 15] = [
    ("printer", "state", "sensor"),
    ("progress", "progress", "sensor"),
    ("time_left", "print_time_left", "sensor"),
    ("file", "filename", "sensor"),
    ("layer", "current_layer", "sensor"),
    ("layers", "total_layer", "sensor"),
    ("nozzle", "extruder_temp", "sensor"),
    ("nozzle_target", "extruder_target", "number"),
    ("bed", "heater_bed_temp", "sensor"),
    ("bed_target", "heater_bed_target", "number"),
    ("pause", "pause_print", "button"),
    ("resume", "resume_print", "button"),
    ("cancel", "cancel_print", "button"),
    (THUMBNAIL, THUMBNAIL, "camera"),
    // Every other camera of the printer; its key contains the name the user gave it.
    ("webcam", "", "camera"),
];

pub type Parts = BTreeMap<String, String>;

/// Domain an entity with this role must have; `None`: unknown role.
pub fn role_domain(role: &str) -> Option<&'static str> {
    ROLES.iter().find(|r| r.0 == role).map(|r| r.2)
}

/// Print state sensor and other entities of the printer that `anchor` belongs to; empty = the first one.
pub async fn find(base: &Url, token: &str, anchor: &str) -> Result<(String, Parts), String> {
    timeout(TIMEOUT, session(base, token, anchor))
        .await
        .unwrap_or_else(|_| Err("no answer from Home Assistant".into()))
}

async fn session(base: &Url, token: &str, anchor: &str) -> Result<(String, Parts), String> {
    let mut ws = ws_client::connect(base, token).await.map_err(|e| match e {
        SessionEnd::Fatal(m) | SessionEnd::Retry(m) => m,
    })?;
    // The full registry can be several megabytes; the short list names the integration of each entity.
    let list = json!({"id": 1, "type": "config/entity_registry/list_for_display"});
    let list = ask(&mut ws, list).await?;
    let ours = list["entities"].as_array().into_iter().flatten();
    let ids: Vec<&Value> = ours
        .filter(|e| e["pl"] == "moonraker")
        .map(|e| &e["ei"])
        .collect();
    if ids.is_empty() {
        return Err(NOT_FOUND.into());
    }
    let entries = json!({"id": 2, "type": "config/entity_registry/get_entries", "entity_ids": ids});
    let entries = ask(&mut ws, entries).await?;
    let _ = ws.close(None).await;
    parts(&entries, anchor).ok_or_else(|| NOT_FOUND.into())
}

async fn ask(ws: &mut WsStream, command: Value) -> Result<Value, String> {
    const LOST: &str = "connection to Home Assistant lost";
    let sent = ws.send(Message::text(command.to_string())).await;
    sent.map_err(|_| LOST)?;
    while let Some(Ok(message)) = ws.next().await {
        let Message::Text(text) = message else {
            continue;
        };
        let mut answer: Value = serde_json::from_str(text.as_str()).map_err(|e| e.to_string())?;
        if answer["id"] != command["id"] {
            continue;
        }
        if answer["success"] != true {
            let why = answer["error"]["message"].as_str();
            return Err(why.unwrap_or("unknown error").into());
        }
        return Ok(answer["result"].take());
    }
    Err(LOST.into())
}

/// From the answer of `get_entries`: `{entity_id: entry}`.
fn parts(entries: &Value, anchor: &str) -> Option<(String, Parts)> {
    let entries = entries.as_object()?;
    // The part of `unique_id` after the config entry says what the entity is.
    let key = |e: &Value, config: &str| {
        let id = e["unique_id"].as_str()?.strip_prefix(config)?;
        id.strip_prefix('_').map(str::to_owned)
    };
    let config_of = |e: &Value| e["config_entry_id"].as_str().map(str::to_owned);
    let config = if anchor.is_empty() {
        entries.values().find_map(config_of)?
    } else {
        config_of(entries.get(anchor)?)?
    };
    let mut state = None;
    let mut parts = Parts::new();
    for (id, entry) in entries {
        let Some(key) = key(entry, &config) else {
            continue;
        };
        let domain = super::entities::domain(id);
        if domain == "sensor" && key == PRINT_STATE {
            state = Some(id.clone());
        }
        let role = ROLES.iter().find(|r| r.2 == domain && r.1 == key);
        let role = role.map(|r| r.0);
        if let Some(role) = role.or((domain == "camera").then_some("webcam")) {
            parts.entry(role.into()).or_insert_with(|| id.clone());
        }
    }
    Some((state?, parts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ha::ws_client::tests::{fake_ha, recv_json, send_json};

    fn entry(config: &str, key: &str) -> Value {
        json!({"config_entry_id": config, "platform": "moonraker", "unique_id": format!("{config}_{key}")})
    }

    fn two_printers() -> Value {
        json!({
            "sensor.ender_druckstatus": entry("e1", "print_state"),
            "sensor.ender_status": entry("e1", "state"),
            "number.ender_duese": entry("e1", "extruder_target"),
            "button.ender_abbrechen": entry("e1", "cancel_print"),
            "button.ender_notaus": entry("e1", "emergency_stop"),
            "camera.ender_vorschau": entry("e1", "thumbnail"),
            "camera.ender_webcam": entry("e1", "webcam_0"),
            "sensor.voron_state": entry("e2", "print_state"),
            "sensor.gone": null,
        })
    }

    #[test]
    fn finds_the_parts_of_one_printer_whatever_they_are_called() {
        let (state, parts) = super::parts(&two_printers(), "camera.ender_webcam").unwrap();
        assert_eq!(state, "sensor.ender_druckstatus");
        let parts: Vec<_> = parts.iter().map(|(r, e)| (&**r, &**e)).collect();
        assert_eq!(
            parts,
            [
                ("cancel", "button.ender_abbrechen"),
                ("nozzle_target", "number.ender_duese"),
                ("printer", "sensor.ender_status"),
                ("thumbnail", "camera.ender_vorschau"),
                ("webcam", "camera.ender_webcam"),
            ]
        );
        let second = super::parts(&two_printers(), "sensor.voron_state").unwrap();
        assert_eq!(second, ("sensor.voron_state".into(), Parts::new()));
        assert_eq!(super::parts(&two_printers(), "sensor.other"), None);
    }

    #[tokio::test]
    async fn asks_only_for_entities_of_the_integration() {
        let url = fake_ha(|mut ws| async move {
            send_json(&mut ws, json!({"type": "auth_required"})).await;
            recv_json(&mut ws).await;
            send_json(&mut ws, json!({"type": "auth_ok"})).await;
            let list = recv_json(&mut ws).await;
            assert_eq!(list["type"], "config/entity_registry/list_for_display");
            let entities = json!([{"ei": "light.a", "pl": "hue"},
                {"ei": "sensor.ender_druckstatus", "pl": "moonraker"}]);
            let result = json!({"entity_categories": {}, "entities": entities});
            send_json(
                &mut ws,
                json!({"id": 1, "type": "result", "success": true, "result": result}),
            )
            .await;
            let get = recv_json(&mut ws).await;
            assert_eq!(get["entity_ids"], json!(["sensor.ender_druckstatus"]));
            let result = json!({"sensor.ender_druckstatus": entry("e1", "print_state")});
            send_json(
                &mut ws,
                json!({"id": 2, "type": "result", "success": true, "result": result}),
            )
            .await;
        })
        .await;
        let found = find(&url, "tok", "").await.unwrap();
        assert_eq!(found.0, "sensor.ender_druckstatus");
    }
}
