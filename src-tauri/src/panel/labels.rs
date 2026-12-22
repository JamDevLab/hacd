//! State texts for the light panel, from the same file as the web UI's (`src/lib/states.json`).

use serde_json::Value;
use std::sync::OnceLock;

/// HA state in the UI language; unknown states stay as sent, timestamps lose seconds and offset.
pub fn state_label(state: &str, de: bool) -> String {
    static TEXTS: OnceLock<Value> = OnceLock::new();
    let texts = TEXTS.get_or_init(|| {
        serde_json::from_str(include_str!("../../../src/lib/states.json")).unwrap_or_default()
    });
    if let Some(text) = texts[if de { "de" } else { "en" }][state].as_str() {
        return text.into();
    }
    // shortcut: timestamps are shown in UTC, convert when a date crate is in the project anyway.
    match (state.get(..10), state.get(10..11), state.get(11..16)) {
        (Some(day), Some("T"), Some(time)) if state.ends_with("+00:00") => {
            format!("{day} {time} UTC")
        }
        _ => state.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_known_states_only() {
        assert_eq!(state_label("not_home", true), "unterwegs");
        assert_eq!(state_label("not_home", false), "away");
        assert_eq!(state_label("21.5", true), "21.5");
        assert_eq!(
            state_label("2026-12-22T08:15:30.123+00:00", true),
            "2026-12-22 08:15 UTC"
        );
    }
}
