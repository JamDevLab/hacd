//! Numeric history of one entity from HA's REST `history/period` endpoint, thinned for a sparkline.

use serde_json::Value;

/// Upper bound of points handed to the UI.
const MAX_POINTS: usize = 120;

/// `YYYY-MM-DDTHH:MM:SSZ` for Unix seconds (UTC).
pub fn iso_utc(secs: i64) -> String {
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil-from-days (H. Hinnant), valid for the whole proleptic Gregorian calendar.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// Unix seconds of an RFC 3339 timestamp such as `2026-12-12T10:11:12.5+00:00`.
pub fn parse_iso(s: &str) -> Option<f64> {
    let num = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, m, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, min, sec) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let (y, mp) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * mp + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    let frac: f64 = s
        .get(19..)
        .and_then(|r| r.strip_prefix('.'))
        .map(|r| {
            r.chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
        })
        .and_then(|f| format!("0.{f}").parse().ok())
        .unwrap_or(0.0);
    // The offset is not read: HA answers in UTC.
    Some((days * 86_400 + h * 3600 + min * 60 + sec) as f64 + frac)
}

/// The REST path for `entity_id` between two Unix times; `None` for a malformed id.
pub fn path(entity_id: &str, start: i64, end: i64) -> Option<String> {
    crate::ha::entities::is_entity_id(entity_id).then(|| {
        format!(
            "api/history/period/{}?filter_entity_id={entity_id}&end_time={}&minimal_response&no_attributes",
            iso_utc(start),
            iso_utc(end)
        )
    })
}

/// `[unix seconds, value]` pairs of the numeric states, at most `MAX_POINTS`. A long series keeps
/// the lowest and highest value of each stretch, so the ends of the scale are real.
pub fn points(body: &Value) -> Vec<[f64; 2]> {
    let all: Vec<[f64; 2]> = body[0]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let value = s["state"].as_str()?.parse::<f64>().ok()?;
            let at = s["last_changed"].as_str().or(s["last_updated"].as_str())?;
            if !value.is_finite() {
                return None;
            }
            Some([parse_iso(at)?, value])
        })
        .collect();
    if all.len() <= MAX_POINTS {
        return all;
    }
    let stretch = all.len().div_ceil(MAX_POINTS / 2);
    all.chunks(stretch)
        .flat_map(|c| {
            let (mut low, mut high) = (0, 0);
            for (i, p) in c.iter().enumerate() {
                if p[1] < c[low][1] {
                    low = i;
                }
                if p[1] > c[high][1] {
                    high = i;
                }
            }
            let (first, last) = (low.min(high), low.max(high));
            let last = (first != last).then_some(c[last]);
            std::iter::once(c[first]).chain(last)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn iso_round_trips() {
        for t in [0, 1_797_110_141, 951_782_400, 1_709_251_199] {
            assert_eq!(parse_iso(&iso_utc(t)), Some(t as f64));
        }
        assert_eq!(iso_utc(0), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn fractions_are_kept() {
        assert_eq!(parse_iso("1970-01-01T00:00:01.5+00:00"), Some(1.5));
    }

    #[test]
    fn skips_non_numeric_states_and_thins_long_series() {
        let body = json!([[
            {"state": "unavailable", "last_changed": "2026-12-12T10:00:00+00:00"},
            {"state": "21.5", "last_changed": "2026-12-12T10:01:00+00:00"},
            {"state": "x", "last_changed": "2026-12-12T10:02:00+00:00"}
        ]]);
        let p = points(&body);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0][1], 21.5);
        let state = |i: i32| if i == 777 { -5 } else { i % 500 };
        let many: Vec<_> = (0..1001)
            .map(|i| json!({"state": state(i).to_string(), "last_changed": iso_utc(i.into())}))
            .collect();
        let p = points(&json!([many]));
        assert!(p.len() <= MAX_POINTS && p.is_sorted_by(|a, b| a[0] < b[0]));
        assert!(p.contains(&[777.0, -5.0]) && p.contains(&[499.0, 499.0]));
        assert!(points(&json!([])).is_empty());
    }

    #[test]
    fn path_needs_a_valid_id() {
        assert!(
            path("sensor.temp", 0, 60)
                .unwrap()
                .contains("filter_entity_id=sensor.temp")
        );
        assert!(path("sensor.a&b", 0, 60).is_none());
    }
}
