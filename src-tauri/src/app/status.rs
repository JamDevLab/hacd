//! Connection status shown in the tray and the main window.

use super::util::lock;
use super::{AppState, EVENT_STATUS};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

/// State of one part of the connection (sensors via webhook, notifications via WebSocket).
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "state", content = "message", rename_all = "snake_case")]
pub(super) enum Part {
    Off,
    Ok,
    Pending(String),
    Error(String),
}

impl Part {
    fn label(&self) -> String {
        match self {
            Part::Off => "off".into(),
            Part::Ok => "ok".into(),
            Part::Pending(m) => format!("… {m}"),
            Part::Error(m) => format!("error: {m}"),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub(super) struct Status {
    pub(super) sensors: Part,
    pub(super) push: Part,
}

impl Status {
    fn label(&self) -> String {
        format!(
            "Sensors: {} · Notifications: {}",
            self.sensors.label(),
            self.push.label()
        )
    }
}

pub(super) fn update_status(app: &AppHandle, change: impl FnOnce(&mut Status)) {
    let state = app.state::<AppState>();
    let status = {
        let mut s = lock(&state.status);
        change(&mut s);
        s.clone()
    };
    let _ = state.status_item.set_text(status.label());
    let _ = app.emit(EVENT_STATUS, &status);
}

pub(super) fn set_sensor_status(app: &AppHandle, part: Part) {
    update_status(app, |s| s.sensors = part);
}

pub(super) fn set_push_status(app: &AppHandle, part: Part) {
    update_status(app, |s| s.push = part);
}
