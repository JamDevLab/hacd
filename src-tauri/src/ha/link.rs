//! Shared handle to the running WebSocket session: entity store and service calls.

use super::entities::{Entities, Entity, toggle_service};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{Notify, mpsc, oneshot};
use tokio::time::timeout;

const CALL_TIMEOUT: Duration = Duration::from_secs(10);

pub(super) struct ServiceCall {
    pub(super) domain: &'static str,
    pub(super) service: &'static str,
    pub(super) entity_id: String,
    pub(super) reply: oneshot::Sender<Result<(), String>>,
}

/// What the running session shares with the app: the entity store and a way to call services.
/// Cheap to clone; all clones see the same session.
#[derive(Clone, Default)]
pub struct HaLink {
    pub(super) entities: Arc<Mutex<Entities>>,
    /// `Some` only while a session is connected, so a call never queues.
    pub(super) calls: Arc<Mutex<Option<mpsc::Sender<ServiceCall>>>>,
    /// Signalled when the entity store changed.
    pub changed: Arc<Notify>,
}

impl HaLink {
    pub fn entities(&self) -> Vec<Entity> {
        self.entities.lock().unwrap().list()
    }

    /// Calls `domain.service` on one entity and waits for HA's answer.
    /// Errors at once when there is no live connection.
    pub async fn call_service(
        &self,
        domain: &'static str,
        service: &'static str,
        entity_id: &str,
    ) -> Result<(), String> {
        let sender = self.calls.lock().unwrap().clone();
        let sender = sender.ok_or("not connected to Home Assistant")?;
        let (reply, answer) = oneshot::channel();
        let call = ServiceCall {
            domain,
            service,
            entity_id: entity_id.into(),
            reply,
        };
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
        self.call_service(domain, service, entity_id).await
    }

    /// Forgets the session: empty store, no calls possible.
    pub fn reset(&self) {
        self.entities.lock().unwrap().clear();
        *self.calls.lock().unwrap() = None;
        self.changed.notify_one();
    }
}
