//! JSON lines between the main app and the panel. The panel never sees the HA token:
//! the app sends ready-made card state and receives only "toggle this id" back.

use serde::{Deserialize, Serialize};

/// stdin: one full panel state per line; the newest replaces the old.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct State {
    #[serde(default = "default_columns")]
    pub columns: usize,
    pub cards: Vec<Card>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Card {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub on: bool,
    #[serde(default)]
    pub spacer: bool,
}

/// stdout: one event per line.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    Toggle(String),
}

fn default_columns() -> usize {
    3
}

/// Columns are clamped like the web panel (2 to 6).
pub fn columns(state: &State) -> usize {
    state.columns.clamp(2, 6)
}

pub fn parse(line: &str) -> Result<State, serde_json::Error> {
    serde_json::from_str(line)
}

pub fn encode(event: &Event) -> String {
    serde_json::to_string(event).expect("events are plain data")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_state_with_defaults() {
        let s = parse(r#"{"cards":[{"id":"light.desk","title":"Desk"}]}"#).unwrap();
        assert_eq!(columns(&s), 3);
        assert_eq!(s.cards[0].state, "");
        assert!(!s.cards[0].on);
    }

    #[test]
    fn columns_are_clamped() {
        let s = parse(r#"{"columns":99,"cards":[]}"#).unwrap();
        assert_eq!(columns(&s), 6);
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse("not json").is_err());
    }

    #[test]
    fn toggle_event_is_one_line() {
        assert_eq!(
            encode(&Event::Toggle("light.desk".into())),
            r#"{"toggle":"light.desk"}"#
        );
    }
}
