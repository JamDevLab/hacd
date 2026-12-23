//! Pictures, history and map tiles for the light panel. It asks by card id; the commands of the
//! web panel fetch them with their own checks, so the panel needs no token and no network.

use super::util::lock;
use super::{AppState, map, panel};
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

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
                let s = lock(&state.settings);
                let card = s.panel_layout.as_ref().and_then(|l| l.card(&id));
                card.map_or(0, |c| c.rotate)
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
            json!({"history": {"id": id, "points": points.ok()}})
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

#[cfg(test)]
mod tests {
    use super::*;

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
