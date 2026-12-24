//! Pictures and history graphs of the cards: asks the app for them and keeps the last answer.

use crate::protocol::{Card, Event, Fetch};
use crate::theme::Palette;
use eframe::egui::{self, ColorImage, Rect, Stroke, TextureHandle, TextureOptions, pos2, vec2};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};

const RETRY: Duration = Duration::from_secs(30);
/// Without an answer the question is asked again.
const LOST: Duration = Duration::from_secs(20);
const HISTORY: Duration = Duration::from_secs(5 * 60);

enum Content {
    /// Asked, nothing there yet.
    Waiting,
    Failed,
    Picture(TextureHandle),
    Graph(History),
}

#[derive(Debug, Default)]
pub struct History {
    pub points: Vec<[f64; 2]>,
    /// Local time of each point, ready to show.
    pub times: Vec<String>,
}

struct Slot {
    key: u64,
    asked: Instant,
    open: bool,
    content: Content,
    /// Failed answers in a row; one is forgiven, so a short gap does not blank the picture.
    misses: u8,
}

impl Slot {
    fn due(&self, key: u64, every: Option<Duration>, now: Instant) -> bool {
        let age = now.saturating_duration_since(self.asked);
        if self.open {
            return age > LOST;
        }
        let every = if self.misses > 0 {
            Some(every.map_or(RETRY, |e| e.min(RETRY)))
        } else {
            every
        };
        key != self.key || every.is_some_and(|e| age >= e)
    }

    fn answered(&mut self, content: Option<Content>) {
        self.open = false;
        if let Some(content) = content {
            self.content = content;
            self.misses = 0;
            return;
        }
        self.misses = self.misses.saturating_add(1);
        if self.misses > 1 || matches!(self.content, Content::Waiting) {
            self.content = Content::Failed;
        }
    }
}

/// Per card id.
#[derive(Default)]
pub struct Contents(HashMap<String, Slot>);

impl Contents {
    /// Asks for what the card shows when it is time. `live`: the camera is open in the big view.
    pub fn want(&mut self, card: &Card, live: bool) {
        let id = card.id.clone();
        let (fetch, key, every) = match &card.picture {
            Some(p) => {
                let fetch = match p.kind.as_str() {
                    "camera" | "webcam" | "thumbnail" => Fetch::Camera(id),
                    "art" => Fetch::Art(id),
                    "avatar" => Fetch::Avatar(id),
                    _ => return,
                };
                let seconds = if live { 1 } else { p.seconds };
                let every = (seconds > 0).then(|| Duration::from_secs(seconds));
                (fetch, p.key, every)
            }
            None if card.graph => {
                let mut hasher = DefaultHasher::new();
                card.graph_key.hash(&mut hasher);
                (Fetch::History(id), hasher.finish(), Some(HISTORY))
            }
            None => {
                self.0.remove(&id);
                return;
            }
        };
        let now = Instant::now();
        let slot = self.0.get(&card.id);
        if slot.is_some_and(|s| !s.due(key, every, now)) {
            return;
        }
        let old = self.0.remove(&card.id);
        // The content of another key is not forgiven: it shows the wrong camera or track.
        let misses = old
            .as_ref()
            .map_or(0, |s| if s.key == key { s.misses } else { 1 });
        let slot = Slot {
            key,
            asked: now,
            open: true,
            content: old.map_or(Content::Waiting, |s| s.content),
            misses,
        };
        self.0.insert(card.id.clone(), slot);
        crate::send(&Event::Fetch(fetch));
    }

    pub fn picture_came(&mut self, ctx: &egui::Context, id: &str, image: Option<ColorImage>) {
        let content = image.map(|i| {
            Content::Picture(ctx.load_texture(format!("card-{id}"), i, TextureOptions::LINEAR))
        });
        self.came(id, content);
    }

    pub fn history_came(&mut self, id: &str, history: Option<History>) {
        self.came(id, history.map(Content::Graph));
    }

    fn came(&mut self, id: &str, content: Option<Content>) {
        if let Some(slot) = self.0.get_mut(id) {
            slot.answered(content);
        }
    }

    pub fn picture(&self, id: &str) -> Option<&TextureHandle> {
        match &self.0.get(id)?.content {
            Content::Picture(t) => Some(t),
            _ => None,
        }
    }

    /// The points; empty while they load. `None`: there is nothing to draw, use the plain tile.
    pub fn graph(&self, id: &str) -> Option<&[[f64; 2]]> {
        match &self.0.get(id)?.content {
            Content::Waiting => Some(&[]),
            Content::Graph(h) if h.points.len() > 1 => Some(&h.points),
            _ => None,
        }
    }

    /// Two or more points and their times, for the big view.
    pub fn history(&self, id: &str) -> Option<&History> {
        match &self.0.get(id)?.content {
            Content::Graph(h) if h.points.len() > 1 => Some(h),
            _ => None,
        }
    }
}

/// Fills `rect` with the picture; `crop` 0 to 1 picks the part when one side does not fit.
pub fn cover(ui: &egui::Ui, rect: Rect, picture: &TextureHandle, radius: f32, crop: f32) {
    let size = picture.resolution_vec2();
    let scale = (rect.width() / size.x).max(rect.height() / size.y);
    let shown = rect.size() / (size * scale);
    let uv = Rect::from_min_size(((vec2(1.0, 1.0) - shown) * crop).to_pos2(), shown);
    egui::Image::from_texture((picture.id(), rect.size()))
        .uv(uv)
        .corner_radius(radius)
        .paint_at(ui, rect);
}

/// Time from left to right, high values up; the same line as the web panel.
pub fn graph(ui: &egui::Ui, rect: Rect, points: &[[f64; 2]], p: &Palette) {
    let line = line(points, rect.shrink2(vec2(0.0, 2.0)));
    ui.painter()
        .add(egui::Shape::line(line, Stroke::new(1.5, p.accent)));
}

pub fn line(points: &[[f64; 2]], rect: Rect) -> Vec<egui::Pos2> {
    let ends = |i: usize| {
        let values = points.iter().map(|p| p[i]);
        (
            values.clone().fold(f64::INFINITY, f64::min),
            values.fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
    let part = |v: f64, a: f64, b: f64, flat: f32| {
        if b > a {
            ((v - a) / (b - a)) as f32
        } else {
            flat
        }
    };
    let at = |p: &[f64; 2]| {
        let x = egui::lerp(rect.x_range(), part(p[0], x0, x1, 0.0));
        let y = egui::lerp(rect.max.y..=rect.min.y, part(p[1], y0, y1, 0.5));
        pos2(x, y)
    };
    points.iter().map(at).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_again_only_when_it_is_time() {
        let start = Instant::now();
        let after = |s| start + Duration::from_secs(s);
        let mut slot = Slot {
            key: 1,
            asked: start,
            open: true,
            content: Content::Waiting,
            misses: 0,
        };
        let ten = Some(Duration::from_secs(10));
        assert!(!slot.due(2, ten, after(11)), "one question at a time");
        assert!(slot.due(1, ten, after(21)), "the answer got lost");
        slot.open = false;
        slot.content = Content::Graph(History::default());
        assert!(!slot.due(1, ten, after(9)) && slot.due(1, ten, after(10)));
        assert!(!slot.due(1, None, after(999)) && slot.due(2, None, after(1)));
        slot.answered(None);
        assert!(!slot.due(1, None, after(29)) && slot.due(1, None, after(30)));
        assert!(matches!(slot.content, Content::Graph(_)), "one is forgiven");
        slot.answered(None);
        assert!(matches!(slot.content, Content::Failed));
    }

    #[test]
    fn line_spans_the_area_and_a_constant_value_is_in_the_middle() {
        let rect = Rect::from_min_max(pos2(10.0, 0.0), pos2(110.0, 20.0));
        let l = line(&[[0.0, 5.0], [50.0, 7.0], [100.0, 6.0]], rect);
        assert_eq!(l, [pos2(10.0, 20.0), pos2(60.0, 0.0), pos2(110.0, 10.0)]);
        let flat = line(&[[0.0, 5.0], [1.0, 5.0]], rect);
        assert_eq!(flat, [pos2(10.0, 10.0), pos2(110.0, 10.0)]);
    }
}
