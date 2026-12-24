//! Reads the app's lines on its own thread and decodes pictures there, so the window stays smooth.

use crate::content::History;
use crate::protocol::{self, Answer, State};
use crate::window::Place;
use base64::Engine;
use eframe::egui::{self, ColorImage};
use std::io::BufRead;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};

/// Larger pictures are scaled down: twice the window width is sharp on every screen.
const MAX_SIDE: u32 = 800;
const MAX_SIDE_BIG: u32 = 1920;
/// The big camera view is open.
pub static BIG: AtomicBool = AtomicBool::new(false);
const MAX_SOURCE_SIDE: u32 = 8192;

pub type Tile = (u32, u32, Option<ColorImage>);

pub enum Message {
    State(Box<State>),
    /// `None`: not available.
    Picture(String, Option<ColorImage>),
    History(String, Option<History>),
    Tiles(u8, Vec<Tile>),
    Show(Place),
    Hide,
}

static CONTEXT: OnceLock<egui::Context> = OnceLock::new();

/// From now on every message wakes the window, also while it is hidden.
pub fn wake(ctx: &egui::Context) {
    let _ = CONTEXT.set(ctx.clone());
}

/// The first state (it decides the window height) and everything after it. Bad lines are skipped.
pub fn read() -> Option<(State, Receiver<Message>)> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Some(m) = message(&line) {
                let _ = tx.send(m);
                if let Some(ctx) = CONTEXT.get() {
                    ctx.request_repaint();
                }
            }
        }
        // The app is gone.
        std::process::exit(0);
    });
    match rx.recv().ok()? {
        Message::State(s) => Some((*s, rx)),
        _ => None,
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Command {
    Show(Place),
    Hide,
}

fn message(line: &str) -> Option<Message> {
    if line.starts_with("{\"show\"") || line == "\"hide\"" {
        return serde_json::from_str(line).ok().map(|c| match c {
            Command::Show(place) => Message::Show(place),
            Command::Hide => Message::Hide,
        });
    }
    if !line.starts_with("{\"answer\"") {
        return protocol::parse(line).ok().map(|s| Message::State(s.into()));
    }
    let picture = |data: Option<String>| data.as_deref().and_then(|d| decode(d, 0));
    Some(match protocol::parse_answer(line).ok()? {
        Answer::Picture { id, data, rotate } => {
            let turned = data.as_deref().and_then(|d| decode(d, rotate));
            Message::Picture(id, turned)
        }
        Answer::History { id, points, times } => {
            Message::History(id, points.map(|points| History { points, times }))
        }
        Answer::Tiles { zoom, tiles } => {
            let tiles = tiles.into_iter().map(|(x, y, d)| (x, y, picture(d)));
            Message::Tiles(zoom, tiles.collect())
        }
    })
}

/// A data URL with a JPEG, PNG or WebP picture.
fn decode(url: &str, rotate: u32) -> Option<ColorImage> {
    let (_, data) = url.split_once(";base64,")?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data)
        .ok()?;
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_SIDE);
    limits.max_image_height = Some(MAX_SOURCE_SIDE);
    reader.limits(limits);
    let mut picture = reader.decode().ok()?;
    let side = if BIG.load(Ordering::Relaxed) {
        MAX_SIDE_BIG
    } else {
        MAX_SIDE
    };
    if picture.width().max(picture.height()) > side {
        picture = picture.thumbnail(side, side);
    }
    let picture = match rotate {
        90 => picture.rotate90(),
        180 => picture.rotate180(),
        270 => picture.rotate270(),
        _ => picture,
    };
    let picture = picture.into_rgba8();
    let size = [picture.width() as usize, picture.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, &picture))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> String {
        encoded(w, h, image::ImageFormat::Png)
    }

    fn encoded(w: u32, h: u32, format: image::ImageFormat) -> String {
        let mut out = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(w, h, image::Rgb([255, 0, 0]))
            .write_to(&mut out, format)
            .unwrap();
        let data = base64::engine::general_purpose::STANDARD.encode(out.into_inner());
        format!("data:image/png;base64,{data}")
    }

    #[test]
    fn pictures_are_decoded_and_scaled_down() {
        let decode = |url: &str| super::decode(url, 0);
        assert_eq!(super::decode(&png(4, 2), 90).unwrap().resolution(), [2, 4]);
        assert_eq!(decode(&png(4, 2)).unwrap().resolution(), [4, 2]);
        assert_eq!(decode(&png(1600, 400)).unwrap().resolution(), [800, 200]);
        let webp = encoded(4, 2, image::ImageFormat::WebP);
        assert_eq!(decode(&webp).unwrap().resolution(), [4, 2]);
        assert!(decode("data:image/png;base64,AAAA").is_none());
        assert!(decode("http://example.org/a.png").is_none());
        assert!(decode(&png(9000, 1)).is_none());
    }

    #[test]
    fn answers_and_states_are_told_apart() {
        let m = message(r#"{"answer":{"history":{"id":"c1","points":[[1,2.5]]}}}"#);
        assert!(
            matches!(m, Some(Message::History(id, Some(p))) if id == "c1" && p.points.len() == 1)
        );
        let m = message(r#"{"answer":{"tiles":{"zoom":3,"tiles":[[1,2,null]]}}}"#);
        assert!(matches!(m, Some(Message::Tiles(3, t)) if t.len() == 1 && t[0].2.is_none()));
        assert!(matches!(
            message(r#"{"cards":[]}"#),
            Some(Message::State(_))
        ));
        assert!(matches!(message("\"hide\""), Some(Message::Hide)));
        let m = message(r#"{"show":{"x":1,"y":2,"width":400}}"#);
        assert!(matches!(m, Some(Message::Show(p)) if p.width == 400.0 && p.x == Some(1.0)));
        assert!(message("nonsense").is_none());
    }
}
