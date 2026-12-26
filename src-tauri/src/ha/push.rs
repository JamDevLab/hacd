//! Messages pushed by HA over the mobile_app push channel (`notify.mobile_app_<pc>`).
//! Everything here is untrusted input: any HA user with the notify service can send it.

use serde::Serialize;
use serde_json::Value;
use std::collections::VecDeque;

const MAX_TEXT: usize = 4096;
const MAX_FIELD: usize = 512;
const MAX_ACTIONS: usize = 3;
const MAX_DATA_KEYS: usize = 8;
const MAX_KEY: usize = 64;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Action {
    pub action: String,
    pub title: String,
    /// The user types a text that is sent back as `reply_text`.
    pub reply: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Notification {
    pub title: String,
    pub message: String,
    pub tag: Option<String>,
    /// As sent by HA: absolute URL or a path on the HA server (e.g. `/api/camera_proxy/...`).
    pub image: Option<String>,
    pub actions: Vec<Action>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Push {
    Show(Notification),
    /// `message: clear_notification` with `data.tag`.
    Clear {
        tag: String,
    },
    /// `message: command_*`. `data` holds only short strings, numbers and booleans.
    /// Validated and allowlisted in `actions` before anything runs.
    Command {
        name: String,
        data: Value,
    },
}

/// The pushed event plus its `hass_confirm_id`, if HA asked for a confirmation.
pub fn parse_push(event: &Value) -> (Push, Option<String>) {
    let confirm_id = event["hass_confirm_id"].as_str().map(str::to_string);
    let data = &event["data"];
    let message = text(&event["message"], MAX_TEXT);
    let tag = opt_text(&data["tag"]);

    let push = if message == "clear_notification" {
        match tag {
            Some(tag) => Push::Clear { tag },
            None => Push::Command {
                name: message,
                data: command_data(data),
            },
        }
    } else if message.starts_with("command_") {
        Push::Command {
            // It goes to the log, where a line break could fake an entry.
            name: message.replace('\n', " "),
            data: command_data(data),
        }
    } else {
        Push::Show(Notification {
            title: text(&event["title"], MAX_FIELD),
            message,
            tag,
            image: opt_text(&data["image"]),
            actions: data["actions"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| {
                            let action = opt_text(&x["action"])?;
                            let title = opt_text(&x["title"]).unwrap_or_else(|| action.clone());
                            let reply = action == "REPLY" || x["behavior"] == "textInput";
                            Some(Action {
                                action,
                                title,
                                reply,
                            })
                        })
                        .take(MAX_ACTIONS)
                        .collect()
                })
                .unwrap_or_default(),
        })
    };
    (push, confirm_id)
}

/// Keeps only flat scalar fields (capped strings, numbers, bools); nested values are dropped.
fn command_data(data: &Value) -> Value {
    let map = data.as_object().map(|m| {
        m.iter()
            .filter_map(|(k, v)| {
                let v = match v {
                    Value::String(_) => Value::String(text(v, MAX_FIELD)),
                    Value::Number(_) | Value::Bool(_) => v.clone(),
                    _ => return None,
                };
                Some((k.chars().take(MAX_KEY).collect::<String>(), v))
            })
            .take(MAX_DATA_KEYS)
            .collect()
    });
    Value::Object(map.unwrap_or_default())
}

fn text(v: &Value, max: usize) -> String {
    let s = v.as_str().unwrap_or_default();
    s.chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(max)
        .collect()
}

fn opt_text(v: &Value) -> Option<String> {
    Some(text(v, MAX_FIELD)).filter(|s| !s.is_empty())
}

/// Remembers the last confirm ids, so a redelivered push is shown (or executed) only once.
pub struct RecentIds {
    ids: VecDeque<String>,
    cap: usize,
}

impl RecentIds {
    pub fn new(cap: usize) -> Self {
        Self {
            ids: VecDeque::with_capacity(cap),
            cap,
        }
    }

    /// True if the id is new (and remembers it).
    pub fn insert(&mut self, id: &str) -> bool {
        if self.ids.iter().any(|x| x == id) {
            return false;
        }
        if self.ids.len() == self.cap {
            self.ids.pop_front();
        }
        self.ids.push_back(id.to_string());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_command_name_is_one_line() {
        let (push, _) = parse_push(&json!({"message": "command_x\n[INFO] fake"}));
        let Push::Command { name, .. } = push else {
            panic!("not a command")
        };
        assert_eq!(name, "command_x [INFO] fake");
    }

    #[test]
    fn reply_actions_ask_for_a_text() {
        let (push, _) = parse_push(&json!({"message": "m", "data": {"actions": [
            {"action": "REPLY", "title": "Answer"},
            {"action": "NOTE", "title": "Note", "behavior": "textInput"},
            {"action": "OK", "title": "OK"},
        ]}}));
        let Push::Show(n) = push else {
            panic!("not a notification")
        };
        let reply: Vec<bool> = n.actions.iter().map(|a| a.reply).collect();
        assert_eq!(reply, [true, true, false]);
    }

    #[test]
    fn parses_notification_with_image_and_actions() {
        let event: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/ha/push_notification_event.json"
        ))
        .unwrap();
        let (push, confirm) = parse_push(&event);
        assert_eq!(confirm.as_deref(), Some("8b1f0c6e2a4d4f7e9c3b5a1d0e2f4a6b"));
        let Push::Show(n) = push else {
            panic!("expected a notification")
        };
        assert_eq!(n.title, "Doorbell");
        assert_eq!(n.message, "Someone is at the door");
        assert_eq!(n.tag.as_deref(), Some("door"));
        assert_eq!(
            n.image.as_deref(),
            Some("/api/camera_proxy/camera.front_door")
        );
        assert_eq!(
            n.actions,
            vec![
                Action {
                    action: "OPEN_DOOR".into(),
                    title: "Open".into(),
                    reply: false,
                },
                Action {
                    action: "IGNORE".into(),
                    title: "IGNORE".into(),
                    reply: false,
                },
            ]
        );
    }

    #[test]
    fn plain_message_without_data_is_a_notification() {
        let (push, confirm) = parse_push(&json!({"message": "Hello"}));
        assert_eq!(confirm, None);
        assert!(
            matches!(push, Push::Show(n) if n.message == "Hello" && n.title.is_empty() && n.actions.is_empty())
        );
    }

    #[test]
    fn recognises_clear_and_commands() {
        let (p, _) = parse_push(&json!({"message": "clear_notification", "data": {"tag": "door"}}));
        assert_eq!(p, Push::Clear { tag: "door".into() });
        let (p, _) = parse_push(&json!({"message": "command_lock"}));
        assert_eq!(
            p,
            Push::Command {
                name: "command_lock".into(),
                data: json!({})
            }
        );
    }

    #[test]
    fn command_data_keeps_only_capped_scalars() {
        let data: serde_json::Map<String, Value> =
            (0..20).map(|i| (format!("k{i}"), json!(i))).collect();
        let (p, _) = parse_push(&json!({"message": "command_volume", "data": data}));
        let Push::Command { data, .. } = p else {
            panic!()
        };
        assert_eq!(data.as_object().unwrap().len(), MAX_DATA_KEYS);

        let (p, _) = parse_push(&json!({"message": "command_run", "data": {
            "id": "x".repeat(2000), "level": 5, "nested": {"a": 1}, "list": [1], "nothing": null, "ok": true
        }}));
        let Push::Command { data, .. } = p else {
            panic!()
        };
        assert_eq!(data["id"].as_str().unwrap().len(), MAX_FIELD);
        assert_eq!(data["level"], 5);
        assert_eq!(data["ok"], true);
        for k in ["nested", "list", "nothing"] {
            assert!(data.get(k).is_none(), "{k}");
        }

        let (p, _) = parse_push(&json!({"message": "command_lock", "data": "text"}));
        assert_eq!(
            p,
            Push::Command {
                name: "command_lock".into(),
                data: json!({})
            }
        );
    }

    #[test]
    fn caps_sizes_and_strips_control_chars() {
        let long = "x".repeat(10_000);
        let actions: Vec<Value> = (0..10)
            .map(|i| json!({"action": format!("A{i}")}))
            .collect();
        let (p, _) = parse_push(
            &json!({"message": long, "title": "a\u{1b}[31mb", "data": {"actions": actions}}),
        );
        let Push::Show(n) = p else { panic!() };
        assert_eq!(n.message.len(), MAX_TEXT);
        assert_eq!(n.title, "a[31mb");
        assert_eq!(n.actions.len(), MAX_ACTIONS);
    }

    #[test]
    fn recent_ids_detect_duplicates_and_forget_old_ones() {
        let mut r = RecentIds::new(2);
        assert!(r.insert("a"));
        assert!(!r.insert("a"));
        assert!(r.insert("b"));
        assert!(r.insert("c")); // evicts "a"
        assert!(r.insert("a"));
    }
}
