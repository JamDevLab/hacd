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
    #[serde(default = "one")]
    pub w: usize,
    #[serde(default = "one")]
    pub h: usize,
    /// Colour key of the card while on (same names as the web panel); empty = theme.
    #[serde(default)]
    pub color: String,
    /// Material Design Icons name without prefix; drawn from the bundled icon font.
    #[serde(default)]
    pub icon: String,
    #[serde(skip)]
    pub glyph: Option<char>,
    pub control: Option<Control>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Control {
    pub stepper: bool,
    pub action: String,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

fn one() -> usize {
    1
}

/// stdout: one event per line.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    /// `name` is a card action of the web panel ("toggle", "brightness", ...); the app validates it.
    Action {
        id: String,
        name: String,
        value: Option<f64>,
    },
}

fn default_columns() -> usize {
    3
}

/// Columns are clamped like the web panel (2 to 6).
pub fn columns(state: &State) -> usize {
    state.columns.clamp(2, 6)
}

pub fn parse(line: &str) -> Result<State, serde_json::Error> {
    let mut state: State = serde_json::from_str(line)?;
    for card in &mut state.cards {
        card.glyph = crate::icons::glyph(&card.icon);
    }
    Ok(state)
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
    fn action_event_is_one_line() {
        let e = Event::Action {
            id: "c1".into(),
            name: "toggle".into(),
            value: None,
        };
        assert_eq!(
            encode(&e),
            r#"{"action":{"id":"c1","name":"toggle","value":null}}"#
        );
    }
}
