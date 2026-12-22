//! Connection status shown in the tray and the main window.

use super::util::lock;
use super::{AppState, EVENT_STATUS};
use crate::ha::push::Notification;
use serde::Serialize;
use tauri::{AppHandle, Manager};

/// State of one part of the connection (sensors via webhook, notifications via WebSocket).
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "state", content = "message", rename_all = "snake_case")]
pub(super) enum Part {
    Off,
    Ok,
    Pending(String),
    Error(String),
}

fn tr(en: &'static str, de: &'static str) -> &'static str {
    if crate::os::locale::is_german() {
        de
    } else {
        en
    }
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

    /// No message: a long text would make the tray menu very wide.
    fn short(&self) -> &'static str {
        match self {
            Part::Off => tr("off", "aus"),
            Part::Ok => tr("ok", "ok"),
            Part::Pending(_) => "…",
            Part::Error(_) => tr("error", "Fehler"),
        }
    }

    fn error(&self) -> Option<&str> {
        match self {
            Part::Error(m) => Some(m),
            _ => None,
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

    /// The worst part as a state key and a text, like the web panel's header.
    pub(super) fn summary(&self) -> (&'static str, String) {
        let parts = [&self.sensors, &self.push];
        let find = |f: fn(&Part) -> bool| parts.into_iter().find(|p| f(p));
        let worst = find(|p| matches!(p, Part::Error(_)))
            .or_else(|| find(|p| matches!(p, Part::Pending(_))))
            .or_else(|| find(|p| matches!(p, Part::Off)))
            .unwrap_or(&Part::Ok);
        match worst {
            Part::Ok => ("ok", tr("connected", "verbunden").into()),
            Part::Off => ("off", tr("not connected", "nicht verbunden").into()),
            Part::Pending(m) => ("pending", m.clone()),
            Part::Error(m) => ("error", m.clone()),
        }
    }

    fn menu_label(&self) -> String {
        let (sensors, push) = (self.sensors.short(), self.push.short());
        if crate::os::locale::is_german() {
            format!("Sensoren: {sensors} · Benachrichtigungen: {push}")
        } else {
            format!("Sensors: {sensors} · Notifications: {push}")
        }
    }
}

pub(super) fn update_status(app: &AppHandle, change: impl FnOnce(&mut Status)) {
    let state = app.state::<AppState>();
    let (old, status) = {
        let mut s = lock(&state.status);
        let old = s.clone();
        change(&mut s);
        (old, s.clone())
    };
    let _ = state.status_item.set_text(status.menu_label());
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_tooltip(Some(format!("HA Companion Desktop\n{}", status.label())));
    }
    notify_new_errors(app, &old, &status);
    super::windows::emit_ui(app, EVENT_STATUS, &status);
}

pub(super) fn set_sensor_status(app: &AppHandle, part: Part) {
    update_status(app, |s| s.sensors = part);
}

pub(super) fn set_push_status(app: &AppHandle, part: Part) {
    update_status(app, |s| s.push = part);
}

/// One notification per new error (a retry loop must not repeat it), if the user wants them.
fn notify_new_errors(app: &AppHandle, old: &Status, new: &Status) {
    if !lock(&app.state::<AppState>().settings).notify_connection_errors {
        return;
    }
    for (what, before, after) in [
        ("Sensors", &old.sensors, &new.sensors),
        ("Notifications", &old.push, &new.push),
    ] {
        let Some(message) = after.error() else {
            continue;
        };
        if before.error() == Some(message) {
            continue;
        }
        let notification = Notification {
            title: format!("Home Assistant connection problem: {what}"),
            message: message.to_string(),
            tag: Some("hacd-connection".into()),
            image: None,
            actions: Vec::new(),
        };
        let app = app.clone();
        tauri::async_runtime::spawn(
            async move { super::notifications::show(&app, notification).await },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_reports_the_worst_part() {
        let s = |sensors, push| Status { sensors, push }.summary().0;
        assert_eq!(s(Part::Ok, Part::Ok), "ok");
        assert_eq!(s(Part::Off, Part::Error("x".into())), "error");
        assert_eq!(s(Part::Pending("x".into()), Part::Off), "pending");
    }

    #[test]
    fn menu_label_never_contains_the_error_text() {
        let s = Status {
            sensors: Part::Ok,
            push: Part::Error("push channel refused (unknown_command)".into()),
        };
        assert!(s.menu_label().contains(": ok") && !s.menu_label().contains("unknown_command"));
        assert!(s.label().contains("unknown_command"));
    }
}
