//! WebSocket connection to HA for the mobile_app push channel, with reconnect.

use super::link::{HaLink, ServiceCall};
use super::push::{Push, RecentIds, parse_push};
use super::ws::{self, Incoming};
use crate::sync::lock;
use futures_util::{SinkExt, Stream, StreamExt};
use std::collections::HashMap;
use std::time::{Duration, SystemTime};
use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, timeout};
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use tokio_tungstenite::tungstenite::{self, Message};

/// The first `subscribe_entities` event of a big HA instance is several MiB; the default
/// limit (64 MiB) would let a bad server fill our memory.
const MAX_WS_BYTES: usize = 16 * 1024 * 1024;

pub(super) fn ws_config() -> WebSocketConfig {
    WebSocketConfig::default()
        .max_message_size(Some(MAX_WS_BYTES))
        .max_frame_size(Some(MAX_WS_BYTES))
}
use url::Url;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const PING_EVERY: Duration = Duration::from_secs(30);
const PONG_TIMEOUT: Duration = Duration::from_secs(20);
const RESUMED: &str = "resumed from sleep";
const PUSH_SUBSCRIPTION_ID: u64 = 1;
const ENTITIES_SUBSCRIPTION_ID: u64 = 2;

#[derive(Debug, Clone, PartialEq)]
pub enum PushStatus {
    Connecting,
    Connected,
    /// Temporary problem, retrying.
    Retrying(String),
    /// Needs user action (bad token, device removed); no retry.
    Stopped(String),
}

#[derive(Debug, PartialEq)]
pub(super) enum SessionEnd {
    Fatal(String),
    Retry(String),
}

pub(super) type WsStream =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// Opens a connection and signs in.
pub(super) async fn connect(base: &Url, token: &str) -> Result<WsStream, SessionEnd> {
    let retry = |msg: &str| SessionEnd::Retry(msg.into());
    let url = ws::websocket_url(base);
    // `true` turns Nagle off: it would hold back a second small command until the first is acknowledged.
    let connecting =
        tokio_tungstenite::connect_async_with_config(url.as_str(), Some(ws_config()), true);
    let (mut stream, _) = timeout(CONNECT_TIMEOUT, connecting)
        .await
        .map_err(|_| retry("connect timed out"))?
        .map_err(|e| retry(&format!("connect failed: {e}")))?;

    // Handshake: auth_required -> auth -> auth_ok | auth_invalid.
    match timeout(CONNECT_TIMEOUT, next_msg(&mut stream)).await {
        Ok(Some(Incoming::AuthRequired)) => {}
        _ => return Err(retry("no auth_required from HA")),
    }
    // Only now, because the PC may have joined the Wi-Fi while connecting.
    let allowed = super::guard::check(base).await;
    allowed.map_err(|e| retry(&e.to_string()))?;
    let sent = stream.send(Message::text(ws::auth(token))).await;
    sent.map_err(|_| retry("connection lost while sending"))?;
    match timeout(CONNECT_TIMEOUT, next_msg(&mut stream)).await {
        Ok(Some(Incoming::AuthOk)) => Ok(stream),
        // Retrying a bad token can get our IP banned by HA.
        Ok(Some(Incoming::AuthInvalid { message })) => {
            Err(SessionEnd::Fatal(format!("token rejected: {message}")))
        }
        _ => Err(retry("no auth answer from HA")),
    }
}

/// Reads the next text frame as an HA message; `None` means the connection is gone.
pub(super) async fn next_msg(
    read: &mut (impl Stream<Item = Result<Message, tungstenite::Error>> + Unpin),
) -> Option<Incoming> {
    loop {
        match read.next().await? {
            Ok(Message::Text(t)) => {
                if let Ok(m) = ws::parse(t.as_str()) {
                    return Some(m);
                }
            }
            Ok(Message::Close(_)) | Err(_) => return None,
            Ok(_) => {}
        }
    }
}

pub struct PushChannel {
    pub base_url: Url,
    pub token: String,
    pub webhook_id: String,
    pub link: HaLink,
}

impl PushChannel {
    /// Keeps the channel open forever; returns only on a fatal error.
    pub async fn run(self, tx: mpsc::Sender<Push>, status: impl Fn(PushStatus)) {
        let mut seen = RecentIds::new(100);
        let mut attempt = 0;
        loop {
            status(PushStatus::Connecting);
            let started = Instant::now();
            let outcome = self.session(&tx, &mut seen, &status).await;
            self.link.reset();
            match outcome {
                SessionEnd::Fatal(msg) => return status(PushStatus::Stopped(msg)),
                SessionEnd::Retry(msg) if msg == RESUMED => {
                    // The socket is dead after standby: reconnect right away.
                    status(PushStatus::Retrying(msg));
                    attempt = 0;
                    continue;
                }
                SessionEnd::Retry(msg) => status(PushStatus::Retrying(msg)),
            }
            // A session that ran for a while was healthy: start the backoff from scratch.
            if started.elapsed() > Duration::from_secs(60) {
                attempt = 0;
            }
            tokio::time::sleep(ws::backoff(attempt)).await;
            attempt += 1;
        }
    }

    async fn session(
        &self,
        tx: &mpsc::Sender<Push>,
        seen: &mut RecentIds,
        status: &impl Fn(PushStatus),
    ) -> SessionEnd {
        let stream = match connect(&self.base_url, &self.token).await {
            Ok(stream) => stream,
            Err(end) => return end,
        };
        let (mut write, mut read) = stream.split();

        macro_rules! send {
            ($text:expr) => {
                if write.send(Message::text($text)).await.is_err() {
                    return SessionEnd::Retry("connection lost while sending".into());
                }
            };
        }

        send!(ws::push_channel(PUSH_SUBSCRIPTION_ID, &self.webhook_id));
        send!(ws::subscribe_entities(ENTITIES_SUBSCRIPTION_ID));
        // Fresh store on every session: the first event carries all entities again.
        self.link.reset();
        let (call_tx, mut call_rx) = mpsc::channel::<ServiceCall>(8);
        *lock(&self.link.calls) = Some(call_tx);
        let mut pending: HashMap<u64, oneshot::Sender<Result<(), String>>> = HashMap::new();
        let mut next_id = ENTITIES_SUBSCRIPTION_ID + 1;
        let mut ping = tokio::time::interval_at(Instant::now() + PING_EVERY, PING_EVERY);
        let mut pong_deadline: Option<Instant> = None;
        let mut last_tick = SystemTime::now();

        loop {
            let deadline = pong_deadline.unwrap_or_else(|| Instant::now() + PING_EVERY * 10);
            tokio::select! {
                _ = ping.tick() => {
                    let now = SystemTime::now();
                    if ws::resumed_from_sleep(last_tick, now, PING_EVERY) {
                        return SessionEnd::Retry(RESUMED.into());
                    }
                    last_tick = now;
                    if pong_deadline.is_none() {
                        send!(ws::ping(next_id));
                        next_id += 1;
                        pong_deadline = Some(Instant::now() + PONG_TIMEOUT);
                    }
                }
                _ = tokio::time::sleep_until(deadline), if pong_deadline.is_some() => {
                    return SessionEnd::Retry("HA stopped answering".into());
                }
                Some(call) = call_rx.recv() => {
                    send!(ws::call_service(next_id, &call.request));
                    pending.insert(next_id, call.reply);
                    next_id += 1;
                }
                msg = next_msg(&mut read) => match msg {
                    None => return SessionEnd::Retry("connection closed".into()),
                    Some(Incoming::Pong { .. }) => pong_deadline = None,
                    Some(Incoming::Result { id: ENTITIES_SUBSCRIPTION_ID, success: false, error }) => {
                        // Not fatal: notifications still work, only the hotkey picker stays empty.
                        let e = error.map(|e| format!("{}: {}", e.code, e.message)).unwrap_or_default();
                        log::warn!("entity subscription refused ({e})");
                    }
                    Some(Incoming::Event { id: ENTITIES_SUBSCRIPTION_ID, event }) => {
                        lock(&self.link.entities).apply(&event);
                        self.link.changed.notify_one();
                    }
                    Some(Incoming::Result { id, success, error }) if pending.contains_key(&id) => {
                        let result = if success {
                            Ok(())
                        } else {
                            let e = error.map(|e| format!("{}: {}", e.code, e.message));
                            Err(e.unwrap_or_else(|| "unknown error".into()))
                        };
                        if let Some(reply) = pending.remove(&id) {
                            let _ = reply.send(result);
                        }
                    }
                    Some(Incoming::Result { id: PUSH_SUBSCRIPTION_ID, success, error }) => {
                        if !success {
                            // Only a token of another user is final. A starting HA answers
                            // unknown_command or not_found until mobile_app is loaded.
                            let fatal = error.as_ref().is_some_and(|e| e.code == "unauthorized");
                            let e = error.map(|e| format!("{}: {}", e.code, e.message)).unwrap_or_default();
                            let reason = format!("push channel refused ({e})");
                            return if fatal { SessionEnd::Fatal(reason) } else { SessionEnd::Retry(reason) };
                        }
                        status(PushStatus::Connected);
                    }
                    Some(Incoming::Event { id: PUSH_SUBSCRIPTION_ID, event }) => {
                        let (push, confirm_id) = parse_push(&event);
                        let is_new = confirm_id.as_deref().is_none_or(|c| seen.insert(c));
                        if is_new && tx.send(push).await.is_err() {
                            return SessionEnd::Fatal("app is shutting down".into());
                        }
                        // Confirm after handing it over, also for duplicates (HA is still waiting).
                        if let Some(c) = confirm_id {
                            send!(ws::push_confirm(next_id, &self.webhook_id, &c));
                            next_id += 1;
                        }
                    }
                    Some(_) => {}
                },
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
