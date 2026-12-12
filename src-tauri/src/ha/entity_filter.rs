//! Entity list filter for the search overlay: hide or allow entities by id or `*` pattern.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum FilterMode {
    #[default]
    Off,
    /// Listed entities are hidden.
    Hide,
    /// Only listed entities are shown.
    Only,
}

/// `*` matches any run of characters (also none), everything else must match exactly.
/// `light.kitchen_*` and `light.*` both work.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let Some((first, tail)) = pattern.split_once('*') else {
        return pattern == text;
    };
    let Some(mut rest) = text.strip_prefix(first) else {
        return false;
    };
    let mut parts: Vec<&str> = tail.split('*').collect();
    let last = parts.pop().unwrap_or_default();
    for p in parts {
        let Some(i) = rest.find(p) else { return false };
        rest = &rest[i + p.len()..];
    }
    rest.ends_with(last)
}

/// Whether the filter lets `entity_id` through. An empty list never filters.
pub fn allows(mode: FilterMode, patterns: &[String], entity_id: &str) -> bool {
    if patterns.is_empty() {
        return true;
    }
    let listed = patterns.iter().any(|p| glob_match(p, entity_id));
    match mode {
        FilterMode::Off => true,
        FilterMode::Hide => !listed,
        FilterMode::Only => listed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_and_wildcards() {
        assert!(glob_match("light.desk", "light.desk"));
        assert!(!glob_match("light.desk", "light.desk2"));
        assert!(glob_match("light.*", "light.desk"));
        assert!(!glob_match("light.*", "switch.desk"));
        assert!(glob_match("light.kitchen_*", "light.kitchen_main"));
        assert!(glob_match("*.kitchen*", "switch.kitchen"));
        assert!(glob_match("a*b*c", "a1b2c"));
        assert!(!glob_match("a*b*c", "a1c2b"));
        assert!(!glob_match("*b", "ab_"));
        assert!(glob_match("*", "anything"));
    }

    #[test]
    fn modes() {
        let list = vec!["light.*".to_string(), "switch.fan".to_string()];
        assert!(allows(FilterMode::Off, &list, "light.a"));
        assert!(!allows(FilterMode::Hide, &list, "light.a"));
        assert!(allows(FilterMode::Hide, &list, "fan.a"));
        assert!(allows(FilterMode::Only, &list, "switch.fan"));
        assert!(!allows(FilterMode::Only, &list, "fan.a"));
    }

    #[test]
    fn empty_list_never_filters() {
        assert!(allows(FilterMode::Only, &[], "light.a"));
        assert!(allows(FilterMode::Hide, &[], "light.a"));
    }
}
