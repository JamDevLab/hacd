//! Map view of a person: OpenStreetMap tiles from the app, dragging, zoom and the marker.

use crate::content;
use crate::input::Tile;
use crate::protocol::{Card, Event, Fetch, Position};
use crate::theme::Palette;
use crate::{fonts, icons};
use eframe::egui::{
    self, Color32, ColorImage, Rect, RichText, Sense, Stroke, TextureHandle, TextureOptions, pos2,
    vec2,
};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Least height; the map fills a higher window.
pub const HEIGHT: f32 = 320.0;
const TILE: f64 = 256.0;
const ZOOMS: std::ops::RangeInclusive<u8> = 5..=17;
/// At most this often while dragging, to spare the tile server.
const ASK_EVERY: Duration = Duration::from_millis(250);
/// After this pause tiles that did not come are asked for again.
const RETRY: Duration = Duration::from_secs(30);
const WHEEL_EVERY: Duration = Duration::from_millis(150);
const EARTH_M: f64 = 40_075_016.686;

type Key = (u8, u32, u32);

pub struct Map {
    zoom: u8,
    /// Fractions of the world map; `None` until the first draw: the person's place.
    center: Option<(f64, f64)>,
    /// `None`: asked for, or it does not exist.
    tiles: HashMap<Key, Option<TextureHandle>>,
    asked: Option<Instant>,
    wheel: Option<Instant>,
}

impl Map {
    pub fn new() -> Self {
        Self {
            zoom: 14,
            center: None,
            tiles: HashMap::new(),
            asked: None,
            wheel: None,
        }
    }

    pub fn tiles_came(&mut self, ctx: &egui::Context, zoom: u8, tiles: Vec<Tile>) {
        let dark = ctx.theme() == egui::Theme::Dark;
        for (x, y, image) in tiles {
            let texture = image.map(|mut i| {
                if dark {
                    let pixels = i.pixels().iter().map(|c| darken(*c)).collect();
                    i = ColorImage::new(i.resolution(), pixels);
                }
                ctx.load_texture(format!("map-{zoom}-{x}-{y}"), i, TextureOptions::LINEAR)
            });
            self.tiles.insert((zoom, x, y), texture);
        }
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        card: &Card,
        at: &Position,
        avatar: Option<&TextureHandle>,
        p: &Palette,
    ) {
        let size = vec2(ui.available_width(), ui.available_height());
        let (area, drag) = ui.allocate_exact_size(size, Sense::drag());
        let scale = TILE * f64::from(1u32 << self.zoom);
        let mut center = self.center.unwrap_or((at.x, at.y));
        let moved = drag.drag_delta();
        center.0 = (center.0 - f64::from(moved.x) / scale).rem_euclid(1.0);
        center.1 = (center.1 - f64::from(moved.y) / scale).clamp(0.0, 1.0);
        self.center = Some(center);
        if drag.hovered() {
            self.on_wheel(ui);
        }
        let paint = ui.painter().with_clip_rect(area);
        paint.rect_filled(area, 6, p.surface);
        let shown = visible(center, self.zoom, area);
        for (key, rect) in &shown {
            if let Some(Some(t)) = self.tiles.get(key) {
                let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                paint.image(t.id(), *rect, uv, Color32::WHITE);
            }
        }
        self.ask(&shown);

        // The nearest copy of the person: the world repeats sideways.
        let dx = (at.x - center.0 + 0.5).rem_euclid(1.0) - 0.5;
        let marker = area.center() + vec2((dx * scale) as f32, ((at.y - center.1) * scale) as f32);
        let radius = at.accuracy_m.map_or(0.0, |m| pixels(m, at.y, scale));
        if radius > 8.0 {
            let ring = Stroke::new(1.0, p.accent);
            paint.circle(marker, radius, p.accent.gamma_multiply(0.18), ring);
        }
        let dot = if avatar.is_some() { 17.0 } else { 8.0 };
        paint.circle(marker, dot, p.accent, Stroke::new(2.0, Color32::WHITE));
        if let Some(a) = avatar {
            let clip = ui.clip_rect();
            ui.set_clip_rect(area);
            let place = Rect::from_center_size(marker, vec2(30.0, 30.0));
            content::cover(ui, place, a, 15.0, 0.5);
            ui.set_clip_rect(clip);
        }
        self.buttons(ui, area, card, p);
    }

    fn on_wheel(&mut self, ui: &egui::Ui) {
        let turned = ui.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::MouseWheel { delta, .. } if delta.y != 0.0 => Some(delta.y),
                _ => None,
            })
        });
        if let Some(y) = turned.filter(|_| self.wheel.is_none_or(|t| t.elapsed() > WHEEL_EVERY)) {
            self.wheel = Some(Instant::now());
            self.zoom_by(if y > 0.0 { 1 } else { -1 });
        }
    }

    fn zoom_by(&mut self, step: i8) {
        let next = self.zoom.saturating_add_signed(step);
        self.zoom = next.clamp(*ZOOMS.start(), *ZOOMS.end());
    }

    fn ask(&mut self, shown: &[(Key, Rect)]) {
        if self.asked.is_some_and(|t| t.elapsed() < ASK_EVERY) {
            return;
        }
        if self.asked.is_some_and(|t| t.elapsed() > RETRY) {
            self.tiles.retain(|_, t| t.is_some());
        }
        let known = |k: &Key| self.tiles.contains_key(k);
        let mut need: Vec<_> = shown.iter().map(|s| s.0).filter(|k| !known(k)).collect();
        // Far out the same tile can be on screen twice.
        need.sort_unstable();
        need.dedup();
        if need.is_empty() {
            return;
        }
        if self.tiles.len() > 100 {
            self.tiles.retain(|k, _| shown.iter().any(|s| s.0 == *k));
        }
        self.asked = Some(Instant::now());
        let tiles = need.iter().map(|k| (k.1, k.2)).collect();
        self.tiles.extend(need.into_iter().map(|k| (k, None)));
        let zoom = self.zoom;
        crate::send(&Event::Fetch(Fetch::Tiles { zoom, tiles }));
    }

    fn buttons(&mut self, ui: &mut egui::Ui, area: Rect, card: &Card, p: &Palette) {
        let size = vec2(28.0, 28.0);
        let names = [
            ("plus", "+"),
            ("minus", "−"),
            ("crosshairs-gps", card.title.as_str()),
        ];
        for (i, (icon, label)) in names.into_iter().enumerate() {
            let min = pos2(area.max.x - 34.0, area.min.y + 6.0 + i as f32 * 32.0);
            let glyph = RichText::new(icons::glyph(icon).unwrap_or('•')).font(fonts::icon(16.0));
            let button = egui::Button::new(glyph.color(p.text))
                .fill(p.surface)
                .stroke(Stroke::new(1.0, p.border));
            let button = ui.put(Rect::from_min_size(min, size), button);
            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
            if button.clicked() {
                match i {
                    0 => self.zoom_by(1),
                    1 => self.zoom_by(-1),
                    _ => self.center = None,
                }
            }
        }
        // The licence of the map data asks for this link.
        let size = vec2(118.0, 18.0);
        let place = Rect::from_min_size(area.max - size, size);
        let text = RichText::new("© OpenStreetMap").size(11.0).color(p.text);
        let fill = p.surface.gamma_multiply(0.85);
        let link = egui::Button::new(text).fill(fill).stroke(Stroke::NONE);
        if ui.put(place, link).clicked() {
            crate::send(&Event::Copyright);
        }
    }
}

/// The tiles under `area` and where they go.
fn visible(center: (f64, f64), zoom: u8, area: Rect) -> Vec<(Key, Rect)> {
    let n = 1i64 << zoom;
    let middle = (center.0 * n as f64, center.1 * n as f64);
    let half = (
        f64::from(area.width()) / 2.0 / TILE,
        f64::from(area.height()) / 2.0 / TILE,
    );
    let range = |m: f64, h: f64| (m - h).floor() as i64..=(m + h).floor() as i64;
    let mut out = Vec::new();
    for y in range(middle.1, half.1).filter(|y| (0..n).contains(y)) {
        for x in range(middle.0, half.0) {
            let offset = vec2(
                ((x as f64 - middle.0) * TILE).round() as f32,
                ((y as f64 - middle.1) * TILE).round() as f32,
            );
            let rect = Rect::from_min_size(area.center() + offset, egui::Vec2::splat(TILE as f32));
            out.push(((zoom, x.rem_euclid(n) as u32, y as u32), rect));
        }
    }
    out
}

/// Ground metres as pixels at this height of the map (Web Mercator).
fn pixels(metres: f64, y: f64, scale: f64) -> f32 {
    use std::f64::consts::PI;
    let lat = (PI * (1.0 - 2.0 * y)).sinh().atan();
    (metres * scale / (EARTH_M * lat.cos())) as f32
}

/// OSM only has a light style: inverted with the hues kept, like the web panel's CSS filter.
fn darken(c: Color32) -> Color32 {
    let [r, g, b] = [c.r(), c.g(), c.b()].map(|v| 255.0 - f32::from(v));
    let dim = |v: f32| ((v * 0.9 - 127.5) * 0.9 + 127.5) as u8;
    Color32::from_rgb(
        dim(-0.574 * r + 1.430 * g + 0.144 * b),
        dim(0.426 * r + 0.430 * g + 0.144 * b),
        dim(0.426 * r + 1.430 * g - 0.856 * b),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_cover_the_area_and_wrap_around_the_world() {
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(316.0, 320.0));
        let berlin = (0.537_236, 0.327_994);
        let shown = visible(berlin, 10, area);
        assert!(shown.iter().any(|s| s.0 == (10, 550, 335)));
        let all = shown.iter().fold(Rect::NOTHING, |a, s| a.union(s.1));
        assert!(all.contains_rect(area));
        let edge = visible((0.0, 0.5), 5, area);
        assert!(edge.iter().any(|s| s.0.1 == 31) && edge.iter().any(|s| s.0.1 == 0));
        assert!(visible((0.5, 0.0), 5, area).iter().all(|s| s.0.2 < 32));
    }

    #[test]
    fn accuracy_circle_has_the_size_of_the_ground() {
        // One world width at the equator.
        assert_eq!(pixels(EARTH_M, 0.5, 256.0), 256.0);
        // At 60 degrees a metre is twice as wide on the map.
        let y60 = 0.290_4;
        assert!((pixels(EARTH_M, y60, 256.0) - 512.0).abs() < 2.0);
    }

    #[test]
    fn dark_map_turns_white_to_dark_and_keeps_grey_grey() {
        let c = darken(Color32::WHITE);
        assert!(c.r() < 40 && c.r() == c.g() && c.g() == c.b());
    }
}
