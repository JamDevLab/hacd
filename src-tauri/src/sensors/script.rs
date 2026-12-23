//! Sensors fed by the user's own programs: run on a schedule, output becomes the sensor state.

use crate::ha::webhook::{Sensor, SensorType};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

pub const MAX_SCRIPTS: usize = 20;
pub const INTERVAL_SECS: std::ops::RangeInclusive<u32> = 10..=86_400;
/// HA refuses states longer than this.
const MAX_STATE_CHARS: usize = 255;
const MAX_ATTRIBUTES_BYTES: usize = 4096;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScriptSensor {
    /// Lowercase letters, digits and `_`; the HA `unique_id` is `script_<id>` and never changes.
    pub id: String,
    pub name: String,
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
    pub interval_secs: u32,
    #[serde(default)]
    pub unit: String,
    #[serde(default = "yes")]
    pub enabled: bool,
}

fn yes() -> bool {
    true
}

fn plain(s: &str, max: usize) -> bool {
    !s.is_empty() && s.chars().count() <= max && !s.chars().any(char::is_control)
}

pub fn check_program(program: &str, args: &[String]) -> Result<(), String> {
    if !plain(program, 260)
        || args.len() > 20
        || args
            .iter()
            .any(|a| a.chars().count() > 500 || a.contains('\0'))
    {
        return Err("Script sensor program or arguments are not valid.".into());
    }
    Ok(())
}

impl ScriptSensor {
    pub fn check(&self) -> Result<(), String> {
        if !(1..=32).contains(&self.id.len())
            || !self
                .id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return Err("Script sensor id: 1 to 32 characters a-z, 0-9, _.".into());
        }
        if !plain(&self.name, 40) {
            return Err("Script sensor name: 1 to 40 characters.".into());
        }
        check_program(&self.program, &self.args)?;
        if !INTERVAL_SECS.contains(&self.interval_secs) {
            return Err(format!(
                "Script sensor interval: {} to {} seconds.",
                INTERVAL_SECS.start(),
                INTERVAL_SECS.end()
            ));
        }
        if self.unit.chars().count() > 16 || self.unit.chars().any(char::is_control) {
            return Err("Script sensor unit: at most 16 characters.".into());
        }
        Ok(())
    }
}

/// The whole list: each entry valid, ids unique, at most `MAX_SCRIPTS`.
pub fn check_all(list: &[ScriptSensor]) -> Result<(), String> {
    if list.len() > MAX_SCRIPTS {
        return Err(format!("At most {MAX_SCRIPTS} script sensors."));
    }
    let mut seen = HashSet::new();
    for s in list {
        s.check()?;
        if !seen.insert(&s.id) {
            return Err(format!("Script sensor id \"{}\" is used twice.", s.id));
        }
    }
    Ok(())
}

/// Sensor fields are `&'static str`; the few names and units a user types are kept for the whole run.
// shortcut: never freed. At most 20 scripts x a few edits per session; upgrade if the Sensor type gets owned strings.
pub(super) fn intern(s: &str) -> &'static str {
    static POOL: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut pool = POOL
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(known) = pool.get(s) {
        return known;
    }
    let leaked: &'static str = Box::leak(s.to_owned().into_boxed_str());
    pool.insert(leaked);
    leaked
}

fn scalar(v: &Value) -> Option<Value> {
    match v {
        Value::String(s) => Some(Value::String(s.chars().take(MAX_STATE_CHARS).collect())),
        Value::Number(_) | Value::Bool(_) => Some(v.clone()),
        _ => None,
    }
}

/// `(state, attributes)` from program output: a JSON object `{"state": .., "attributes": {..}}`,
/// a plain number, or text.
pub fn parse_output(out: &str) -> Option<(Value, Map<String, Value>)> {
    let out = out.trim();
    if out.is_empty() {
        return None;
    }
    if out.starts_with('{') {
        let v: Value = serde_json::from_str(out).ok()?;
        let state = scalar(v.get("state")?)?;
        let attrs = v
            .get("attributes")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let too_big =
            serde_json::to_string(&attrs).map_or(true, |s| s.len() > MAX_ATTRIBUTES_BYTES);
        return Some((state, if too_big { Map::new() } else { attrs }));
    }
    let state = out
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .map_or_else(
            || json!(out.chars().take(MAX_STATE_CHARS).collect::<String>()),
            |n| json!(n),
        );
    Some((state, Map::new()))
}

pub fn to_sensor(def: &ScriptSensor, state: Value, attrs: Map<String, Value>) -> Sensor {
    let mut s = Sensor::new(
        SensorType::Sensor,
        intern(&format!("script_{}", def.id)),
        intern(&def.name),
        "mdi:script-text-outline",
        state,
    )
    .attributes(Value::Object(attrs));
    if !def.unit.is_empty() {
        s = s.measurement(intern(&def.unit));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def() -> ScriptSensor {
        ScriptSensor {
            id: "temp_1".into(),
            name: "Temp".into(),
            program: "/usr/bin/x".into(),
            args: vec![],
            interval_secs: 60,
            unit: "°C".into(),
            enabled: true,
        }
    }

    #[test]
    fn plain_numbers_text_and_json() {
        assert_eq!(parse_output(" 21.5\n").unwrap().0, json!(21.5));
        assert_eq!(parse_output("hello world").unwrap().0, json!("hello world"));
        let (state, attrs) = parse_output(r#"{"state": 3, "attributes": {"max": 9}}"#).unwrap();
        assert_eq!((state, attrs["max"].clone()), (json!(3), json!(9)));
        assert!(parse_output("").is_none());
        assert!(parse_output(r#"{"no_state": 1}"#).is_none());
        assert!(parse_output(r#"{"state": [1]}"#).is_none());
        assert_eq!(parse_output("NaN").unwrap().0, json!("NaN"));
    }

    #[test]
    fn long_text_is_cut_and_huge_attributes_dropped() {
        assert_eq!(
            parse_output(&"a".repeat(1000))
                .unwrap()
                .0
                .as_str()
                .unwrap()
                .len(),
            255
        );
        let big = format!(
            r#"{{"state": 1, "attributes": {{"x": "{}"}}}}"#,
            "y".repeat(5000)
        );
        assert!(parse_output(&big).unwrap().1.is_empty());
    }

    #[test]
    fn validation_rejects_bad_entries() {
        assert!(def().check().is_ok());
        for bad in [
            ScriptSensor {
                id: "Bad Id".into(),
                ..def()
            },
            ScriptSensor {
                name: String::new(),
                ..def()
            },
            ScriptSensor {
                program: "a\nb".into(),
                ..def()
            },
            ScriptSensor {
                interval_secs: 1,
                ..def()
            },
            ScriptSensor {
                unit: "x".repeat(17),
                ..def()
            },
        ] {
            assert!(bad.check().is_err(), "{bad:?}");
        }
        assert!(check_all(&[def(), def()]).is_err());
    }

    #[test]
    fn sensor_gets_prefixed_id_and_unit() {
        let s = to_sensor(&def(), json!(1), Map::new());
        assert_eq!(
            (s.unique_id, s.unit_of_measurement),
            ("script_temp_1", Some("°C"))
        );
    }
}
