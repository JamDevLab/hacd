//! Pictures, history and map tiles for the light panel. It asks by card id; the commands of the
//! web panel fetch them with their own checks, so the panel needs no token and no network.

use super::util::lock;
use super::{AppState, map, panel};
use crate::os::locale::is_german;
use crate::panel::{Card, printer};
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};
use time::{OffsetDateTime, UtcOffset};

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Fetch {
    Camera(String),
    Art(String),
    Avatar(String),
    History(String),
    Tiles { zoom: u8, tiles: Vec<(u32, u32)> },
}

/// The line to send back. `null` content: not available, the panel tries again later.
pub async fn answer(app: AppHandle, fetch: Fetch) -> Value {
    let state = app.state::<AppState>();
    let picture = |id: String, data: Option<String>| json!({"picture": {"id": id, "data": data}});
    let answer = match fetch {
        Fetch::Camera(id) => {
            let rotate = {
                let entities = state.link.entities();
                let s = lock(&state.settings);
                let card = s.panel_layout.as_ref().and_then(|l| l.card(&id));
                // The preview of a printed file is never upside down.
                let turned = |c: &&Card| printer::is_live(c, &entities) != Some(false);
                card.filter(turned).map_or(0, |c| c.rotate)
            };
            let data = panel::get_camera_image(app.clone(), state, id.clone()).await;
            json!({"picture": {"id": id, "data": data.ok(), "rotate": rotate}})
        }
        Fetch::Art(id) => {
            let data = panel::get_media_art(app.clone(), state, id.clone()).await;
            picture(id, data.ok().flatten())
        }
        Fetch::Avatar(id) => {
            let data = map::get_person_avatar(app.clone(), state, id.clone()).await;
            picture(id, data.ok().flatten())
        }
        Fetch::History(id) => {
            let points = panel::get_sensor_history(app.clone(), state, id.clone()).await;
            let times = points.as_ref().map(|p| times(p, is_german())).ok();
            json!({"history": {"id": id, "points": points.ok(), "times": times.unwrap_or_default()}})
        }
        Fetch::Tiles { zoom, tiles } => {
            let data = map::get_map_tiles(app.clone(), state, zoom, tiles.clone()).await;
            let data = data.unwrap_or_else(|_| vec![None; tiles.len()]);
            let tiles: Vec<_> = tiles.iter().zip(data).map(|(t, d)| (t.0, t.1, d)).collect();
            json!({"tiles": {"zoom": zoom, "tiles": tiles}})
        }
    };
    json!({ "answer": answer })
}

/// Local time of each point, with the date when the points span more than one day.
fn times(points: &[[f64; 2]], de: bool) -> Vec<String> {
    let local = |p: &[f64; 2]| {
        let at = OffsetDateTime::from_unix_timestamp(p[0] as i64).ok()?;
        let offset = UtcOffset::local_offset_at(at).unwrap_or(UtcOffset::UTC);
        Some(at.to_offset(offset))
    };
    let all: Vec<_> = points.iter().filter_map(local).collect();
    let date = all.first().map(|t| t.date()) != all.last().map(|t| t.date());
    all.iter().map(|t| time_label(*t, date, de)).collect()
}

fn time_label(t: OffsetDateTime, date: bool, de: bool) -> String {
    let clock = format!("{:02}:{:02}", t.hour(), t.minute());
    match (date, de) {
        (false, _) => clock,
        (true, true) => format!("{:02}.{:02}. {clock}", t.day(), u8::from(t.month())),
        (true, false) => format!("{} {}, {clock}", &t.month().to_string()[..3], t.day()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_have_a_date_only_when_needed() {
        let t = OffsetDateTime::from_unix_timestamp(1_798_120_800).unwrap();
        assert_eq!(time_label(t, false, true), "14:00");
        assert_eq!(time_label(t, true, true), "24.12. 14:00");
        assert_eq!(time_label(t, true, false), "Dec 24, 14:00");
        let day = 86_400.0;
        assert_eq!(times(&[[0.0, 1.0], [2.0 * day, 1.0]], true).len(), 2);
    }

    #[test]
    fn reads_the_requests_of_the_panel() {
        let parse = |s| serde_json::from_str::<Fetch>(s).ok();
        assert_eq!(
            parse(r#"{"camera":"c1"}"#),
            Some(Fetch::Camera("c1".into()))
        );
        assert_eq!(
            parse(r#"{"tiles":{"zoom":14,"tiles":[[1,2]]}}"#),
            Some(Fetch::Tiles {
                zoom: 14,
                tiles: vec![(1, 2)]
            })
        );
        assert_eq!(parse(r#"{"url":"http://example.org"}"#), None);
    }
}
