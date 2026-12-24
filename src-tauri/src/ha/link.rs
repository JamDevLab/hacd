//! Shared handle to the running WebSocket session: entity store and service calls.

use super::entities::{Entities, Entity, toggle_service};
use super::services::{ServiceRequest, is_allowed};
use crate::sync::lock;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{Notify, mpsc, oneshot};
use tokio::time::timeout;

const CALL_TIMEOUT: Duration = Duration::from_secs(10);

/// How long our last command counts more than the state HA reports, which lags behind slow devices.
const SENT_VALID: Duration = Duration::from_secs(3);

pub(super) struct ServiceCall {
    pub(super) request: ServiceRequest,
    pub(super) reply: oneshot::Sender<Result<(), String>>,
}

/// What the running session shares with the app: the entity store and a way to call services.
/// Cheap to clone; all clones see the same session.
#[derive(Clone, Default)]
pub struct HaLink {
    pub(super) entities: Arc<Mutex<Entities>>,
    /// `Some` only while a session is connected, so a call never queues.
    pub(super) calls: Arc<Mutex<Option<mpsc::Sender<ServiceCall>>>>,
    /// Last on/off we sent per entity.
    sent: Arc<Mutex<HashMap<String, (bool, Instant)>>>,
    /// Signalled when the entity store changed.
    pub changed: Arc<Notify>,
}

impl HaLink {
    /// A session is open right now.
    pub fn connected(&self) -> bool {
        lock(&self.calls).is_some()
    }

    pub fn entities(&self) -> Vec<Entity> {
        lock(&self.entities).list()
    }

    pub fn entity(&self, entity_id: &str) -> Option<Entity> {
        lock(&self.entities).get(entity_id)
    }

    /// Waits for HA's answer to a checked call. Errors at once when there is no live connection.
    pub async fn call_service(&self, request: ServiceRequest) -> Result<(), String> {
        let request = self.explicit_toggle(request);
        let entity_id = request.entity_id.clone();
        let result = self.send(request).await;
        if result.is_err() {
            lock(&self.sent).remove(&entity_id);
        }
        result
    }

    /// HA toggles from the last state it knows, so two quick toggles would both switch on. This turns a toggle
    /// into on or off, based on what we sent last. Anything without an on/off state stays as it is.
    fn explicit_toggle(&self, request: ServiceRequest) -> ServiceRequest {
        let id = request.entity_id.clone();
        let mut sent = lock(&self.sent);
        let (request, on) = match request.service.as_str() {
            "turn_on" => (request, true),
            "turn_off" => (request, false),
            "toggle" if request.data.is_empty() && is_allowed(&request.domain, "turn_off") => {
                let last = sent.get(&id).filter(|(_, at)| at.elapsed() < SENT_VALID);
                let state = lock(&self.entities).state(&id);
                let on = match (last, state.as_deref()) {
                    (_, None | Some("unavailable" | "unknown")) => return request,
                    (Some((on, _)), _) => !on,
                    (None, Some("on")) => false,
                    (None, Some("off")) => true,
                    _ => return request,
                };
                let service = if on { "turn_on" } else { "turn_off" };
                match ServiceRequest::simple(&request.domain, service, &id) {
                    Ok(explicit) => (explicit, on),
                    Err(_) => return request,
                }
            }
            _ => return request,
        };
        sent.insert(id, (on, Instant::now()));
        request
    }

    async fn send(&self, request: ServiceRequest) -> Result<(), String> {
        let sender = lock(&self.calls).clone();
        let sender = sender.ok_or("not connected to Home Assistant")?;
        let (reply, answer) = oneshot::channel();
        let call = ServiceCall { request, reply };
        sender
            .try_send(call)
            .map_err(|_| "not connected to Home Assistant")?;
        match timeout(CALL_TIMEOUT, answer).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err("connection to Home Assistant lost".into()),
            Err(_) => Err("Home Assistant did not answer".into()),
        }
    }

    /// Runs the one fixed service for this entity (`toggle_service`); hotkeys, favorites and the
    /// overlay all go through here.
    pub async fn toggle(&self, entity_id: &str) -> Result<(), String> {
        let (domain, service) = toggle_service(entity_id).ok_or("unsupported entity")?;
        self.call_service(ServiceRequest::simple(domain, service, entity_id)?)
            .await
    }

    /// Forgets the session: empty store, no calls possible.
    pub fn reset(&self) {
        lock(&self.entities).clear();
        lock(&self.sent).clear();
        *lock(&self.calls) = None;
        self.changed.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn link() -> HaLink {
        let link = HaLink::default();
        lock(&link.entities).apply(&json!({"a": {
            "light.desk": {"s": "off", "a": {}},
            "light.gone": {"s": "unavailable", "a": {}},
            "automation.x": {"s": "on", "a": {}},
        }}));
        link
    }

    fn sends(link: &HaLink, domain: &str, service: &str, id: &str) -> String {
        link.explicit_toggle(ServiceRequest::simple(domain, service, id).unwrap())
            .service
    }

    #[test]
    fn quick_toggles_alternate_before_ha_reports_the_new_state() {
        let link = link();
        let toggle = || sends(&link, "light", "toggle", "light.desk");
        assert_eq!(
            [toggle(), toggle(), toggle()],
            ["turn_on", "turn_off", "turn_on"]
        );
        sends(&link, "light", "turn_off", "light.desk");
        assert_eq!(toggle(), "turn_on", "an explicit command counts too");
    }

    #[test]
    fn the_reported_state_counts_again_after_a_while() {
        let link = link();
        let long_ago = Instant::now().checked_sub(SENT_VALID).unwrap();
        lock(&link.sent).insert("light.desk".into(), (true, long_ago));
        assert_eq!(sends(&link, "light", "toggle", "light.desk"), "turn_on");
    }

    #[test]
    fn a_toggle_without_a_known_state_stays_a_toggle() {
        let link = link();
        for (domain, id) in [
            ("light", "light.gone"),
            ("light", "light.other"),
            ("automation", "automation.x"),
        ] {
            assert_eq!(sends(&link, domain, "toggle", id), "toggle", "{id}");
        }
    }

    #[tokio::test]
    async fn a_failed_call_is_forgotten() {
        let link = link();
        assert!(link.toggle("light.desk").await.is_err(), "not connected");
        assert_eq!(sends(&link, "light", "toggle", "light.desk"), "turn_on");
    }
}
