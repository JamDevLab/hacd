//! The user's own commands (edited only in the app) and the rate limit.

use super::{Action, Rejection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub(super) const MAX_ALLOWLIST: usize = 32;
pub const MAX_FIELD: usize = 512;
/// Same command at most once per this long.
pub const RATE_LIMIT: Duration = Duration::from_secs(5);

/// A user-defined program HA can start by id. Program and args are never taken from HA.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct CustomAction {
    pub id: String,
    pub program: String,
    pub args: Vec<String>,
}

/// The program and arguments saved under `id`.
pub fn own_command(list: &[CustomAction], id: &str) -> Result<Action, Rejection> {
    list.iter()
        .find(|c| c.id == id)
        .map(|c| Action::Run {
            program: c.program.clone(),
            args: c.args.clone(),
        })
        .ok_or(Rejection::NotInAllowlist)
}

/// Strips surrounding whitespace from ids and programs, so a stray space cannot make an id unmatchable.
pub fn trimmed(list: Vec<CustomAction>) -> Vec<CustomAction> {
    list.into_iter()
        .map(|c| CustomAction {
            id: c.id.trim().into(),
            program: c.program.trim().into(),
            args: c.args,
        })
        .collect()
}

/// Checks the allowlist before it is saved: no empty or duplicate ids, sane sizes.
pub fn validate_allowlist(list: &[CustomAction]) -> Result<(), String> {
    if list.len() > MAX_ALLOWLIST {
        return Err(format!("At most {MAX_ALLOWLIST} custom commands."));
    }
    for (i, c) in list.iter().enumerate() {
        if c.id.trim().is_empty() || c.program.trim().is_empty() {
            return Err("Every custom command needs an id and a program.".into());
        }
        let too_long = c.id.len() > MAX_FIELD
            || c.program.len() > MAX_FIELD
            || c.args.iter().any(|a| a.len() > MAX_FIELD);
        if too_long {
            return Err(format!(
                "Custom command \"{}\" has a field that is too long.",
                c.id
            ));
        }
        if list[..i].iter().any(|o| o.id == c.id) {
            return Err(format!("Duplicate custom command id \"{}\".", c.id));
        }
    }
    Ok(())
}

/// What counts as "the same command": its name, and for the user's own programs also the id.
/// The id of any other command comes unchecked from HA and must not get around the limit.
pub fn rate_key(name: &str, action: &Action, data: &Value) -> String {
    match action {
        Action::Run { .. } => format!("{name}:{}", data["id"].as_str().unwrap_or_default()),
        _ => name.into(),
    }
}

/// Allows the same command only once per [`RATE_LIMIT`]. Time is passed in for tests.
#[derive(Default)]
pub struct RateLimiter {
    last: HashMap<String, Instant>,
}

impl RateLimiter {
    /// True (and remembers `now`) if `key` has not run within the limit.
    pub fn allow(&mut self, key: &str, now: Instant) -> bool {
        if let Some(prev) = self.last.get(key)
            && now.saturating_duration_since(*prev) < RATE_LIMIT
        {
            return false;
        }
        self.last.insert(key.to_string(), now);
        true
    }
}
