//! JSON lines between the main app and the panel. The panel never sees the HA token:
//! the app sends ready-made card state and receives only "run this action of this card" back.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// stdin: one full panel state per line; the newest replaces the old.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct State {
    #[serde(default = "default_columns")]
    pub columns: usize,
    pub cards: Vec<Card>,
    /// "ok", "pending", "error" or "off".
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub status_text: String,
    /// Shown instead of the grid when there are no cards.
    #[serde(default)]
    pub empty: String,
    #[serde(default)]
    pub settings_label: String,
    #[serde(default)]
    pub back_label: String,
    #[serde(default)]
    pub fullscreen_label: String,
    #[serde(default)]
    pub notifications_label: String,
    /// Newest first.
    #[serde(default)]
    pub notifications: Vec<Note>,
    /// Empty: the dashboard is switched off, no button.
    #[serde(default)]
    pub dashboard_label: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Note {
    pub title: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Card {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub state: String,
    /// Replaces `state` in one cell; a stepper adds its target.
    #[serde(default)]
    pub short: String,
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
    /// Action of a click; none = display only.
    pub tap: Option<String>,
    /// Question after the first click; only the second one sends `tap`.
    pub confirm: Option<String>,
    #[serde(default)]
    pub warn: bool,
    pub control: Option<Control>,
    #[serde(default)]
    pub buttons: Vec<Button>,
    /// Rows of the detail view; empty = no corner button.
    #[serde(default)]
    pub detail: Vec<DetailRow>,
    pub picture: Option<Picture>,
    #[serde(default)]
    pub graph: bool,
    /// Another key: load the graph again.
    #[serde(default)]
    pub graph_key: String,
    /// Of the values in the graph.
    #[serde(default)]
    pub unit: String,
    pub map: Option<Position>,
    /// Why a click opens nothing.
    #[serde(default)]
    pub hint: String,
    /// Small text in the upper right corner.
    #[serde(default)]
    pub corner: String,
    /// A click opens the detail view.
    #[serde(default)]
    pub popup: bool,
    /// 0 to 1, drawn as a bar.
    #[serde(default)]
    pub progress: Option<f32>,
    /// Part of a cropped picture, 0 (top or left) to 1.
    #[serde(default = "middle")]
    pub crop: f32,
}

impl Card {
    pub fn is_camera(&self) -> bool {
        self.picture.as_ref().is_some_and(|p| p.kind == "camera")
    }

    /// Live picture, reloaded every second in the detail view.
    pub fn is_live(&self) -> bool {
        let kind = self.picture.as_ref().map(|p| p.kind.as_str());
        matches!(kind, Some("camera" | "webcam"))
    }

    /// A click opens the big view (map, camera, graph); such cards have no action.
    pub fn opens(&self) -> bool {
        self.tap.is_none() && (self.popup || self.map.is_some() || self.graph || self.is_camera())
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Picture {
    /// "camera", "webcam", "thumbnail", "art" or "avatar".
    pub kind: String,
    pub key: u64,
    /// Reload time; 0 = only when `key` changes.
    #[serde(default)]
    pub seconds: u64,
}

/// Fractions of the world map.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
    pub accuracy_m: Option<f64>,
}

/// stdin: the reply to an `Event::Fetch`, as `{"answer": ...}`. Pictures are data URLs.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Picture {
        id: String,
        data: Option<String>,
        /// Degrees to turn it clockwise.
        #[serde(default)]
        rotate: u32,
    },
    History {
        id: String,
        points: Option<Vec<[f64; 2]>>,
        /// Local time of each point, ready to show.
        #[serde(default)]
        times: Vec<String>,
    },
    Tiles {
        zoom: u8,
        tiles: Vec<(u32, u32, Option<String>)>,
    },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DetailRow {
    Control {
        label: String,
        control: Control,
    },
    /// Hue 0-360 and saturation 0-100, action "color".
    Color {
        label: String,
        value: [f64; 2],
    },
    /// Low and high target, action "range".
    Range {
        labels: [String; 2],
        value: [f64; 2],
        min: f64,
        max: f64,
        step: f64,
    },
    /// Seconds, action "seek"; `since` (Unix seconds) is set while the title plays.
    Seek {
        label: String,
        position: f64,
        duration: f64,
        since: Option<f64>,
    },
    /// Display only.
    Info {
        label: String,
        value: String,
    },
    Choice {
        label: String,
        options: Vec<DetailOption>,
    },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DetailOption {
    pub action: String,
    pub value: Value,
    pub label: String,
    /// Drawn in place of the label when set.
    #[serde(default)]
    pub icon: String,
    #[serde(skip)]
    pub glyph: Option<char>,
    pub on: bool,
    /// Question after the first click; only the second one sends the action.
    #[serde(default)]
    pub confirm: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Button {
    pub action: String,
    pub icon: String,
    pub label: String,
    #[serde(skip)]
    pub glyph: Option<char>,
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

fn middle() -> f32 {
    0.5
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
        value: Value,
    },
    Fetch(Fetch),
    /// The user changed the window size (logical pixels).
    Size([u32; 2]),
    /// The window is hidden and waits for `show`.
    Hidden,
    /// Open the copyright page of OpenStreetMap.
    Copyright,
    /// Open the settings window of the app.
    Settings,
    /// Open the Home Assistant web view of the app.
    Dashboard,
}

/// Content the app gets for the card with this id.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fetch {
    Camera(String),
    Art(String),
    Avatar(String),
    History(String),
    Tiles { zoom: u8, tiles: Vec<(u32, u32)> },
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
        for b in &mut card.buttons {
            b.glyph = crate::icons::glyph(&b.icon);
        }
        for row in &mut card.detail {
            if let DetailRow::Choice { options, .. } = row {
                for o in options {
                    o.glyph = crate::icons::glyph(&o.icon);
                }
            }
        }
    }
    Ok(state)
}

pub fn parse_answer(line: &str) -> Result<Answer, serde_json::Error> {
    #[derive(Deserialize)]
    struct Line {
        answer: Answer,
    }
    serde_json::from_str::<Line>(line).map(|l| l.answer)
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
            value: Value::Null,
        };
        assert_eq!(
            encode(&e),
            r#"{"action":{"id":"c1","name":"toggle","value":null}}"#
        );
        // The app compares these literally.
        assert_eq!(encode(&Event::Settings), "\"settings\"");
        assert_eq!(encode(&Event::Dashboard), "\"dashboard\"");
    }
}
