//! Home Assistant protocol: mobile_app registration and webhook payloads.
//! No Tauri imports here; field names follow docs/research/ha-protocol.md.

pub mod address;
pub mod assist;
pub mod client;
pub mod dashboard;
pub mod discover;
pub mod entities;
pub mod entity_filter;
pub mod geo;
pub mod guard;
pub mod history;
pub mod link;
pub mod oauth;
pub mod printer;
mod public_dns;
pub mod push;
pub mod registration;
pub mod services;
pub mod tile_fetch;
pub mod tiles;
pub mod tts;
pub mod voice;
pub mod webhook;
pub mod ws;
pub mod ws_client;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum HaError {
    #[error("invalid Home Assistant URL: {0}")]
    InvalidUrl(String),
    #[error("Home Assistant rejected the token (HTTP 401)")]
    Unauthorized,
    /// Webhook answered 410 or an empty 200: the device was removed in HA or re-registered.
    #[error("registration is no longer valid in Home Assistant")]
    RegistrationGone,
    #[error("unexpected response from Home Assistant: HTTP {status}")]
    UnexpectedStatus { status: u16 },
    #[error("network error: {0}")]
    Network(String),
    #[error("unknown Wi-Fi: the http address of Home Assistant is not used here")]
    ForeignWifi,
    #[error("invalid response: {0}")]
    InvalidResponse(String),
}
