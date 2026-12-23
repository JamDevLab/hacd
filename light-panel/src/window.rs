//! Where the window is and how big: follows the cards and an open detail view until the user
//! drags an edge, then it keeps that size.

use eframe::egui::{self, ViewportCommand, vec2};
use serde::Deserialize;
use std::time::{Duration, Instant};

/// Smallest size, like the web panel.
const MIN: egui::Vec2 = vec2(280.0, 240.0);
/// How close to the edge the mouse resizes the window; inside the margin, so no card is there.
const EDGE: f32 = 6.0;
/// The size is reported once it stayed the same for this long.
const SETTLED: Duration = Duration::from_millis(400);

/// The free area next to the tray icon in logical pixels, chosen by the app.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default)]
pub struct Place {
    /// Top left of the area; `None` lets the system place the window.
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub width: f32,
    pub max_height: f32,
    /// The tray is at the top: the window grows downwards.
    pub at_top: bool,
    /// The user chose this size: use all of it.
    pub fixed: bool,
    pub resizable: bool,
    /// The usable part of the screen: x, y, width, height.
    pub screen: Option<[f32; 4]>,
}

impl Default for Place {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            width: 340.0,
            max_height: 640.0,
            at_top: false,
            fixed: false,
            resizable: false,
            screen: None,
        }
    }
}

/// The window grows for a detail view that is higher than the grid.
pub struct Window {
    pub place: Place,
    /// Height that the cards need.
    pub grid: f32,
    now: f32,
    /// Set once the user grabbed an edge: the last size seen.
    dragged: Option<egui::Vec2>,
    changed: Option<Instant>,
    /// While the big camera view is open: its place, and the window before it.
    big: Option<(egui::Rect, egui::Rect)>,
    pub full: bool,
}

impl Window {
    pub fn new(place: Place, grid: f32) -> Self {
        let mut w = Self {
            place,
            grid,
            now: 0.0,
            dragged: None,
            changed: None,
            big: None,
            full: false,
        };
        w.now = w.height(None);
        w
    }

    fn height(&self, detail: Option<f32>) -> f32 {
        if self.place.fixed {
            return self.place.max_height;
        }
        detail
            .map_or(self.grid, |d| d.max(self.grid))
            .min(self.place.max_height)
    }

    fn position(&self) -> Option<egui::Pos2> {
        let (x, y) = (self.place.x?, self.place.y?);
        let gap = if self.place.at_top {
            0.0
        } else {
            self.place.max_height - self.now
        };
        Some(egui::pos2(x, y + gap))
    }

    fn min_size(&self) -> egui::Vec2 {
        MIN.min(vec2(self.place.width, self.place.max_height))
    }

    pub fn viewport(&self) -> egui::ViewportBuilder {
        let v = egui::ViewportBuilder::default()
            .with_inner_size([self.place.width, self.now])
            .with_decorations(false)
            .with_resizable(self.place.resizable)
            .with_taskbar(false)
            .with_always_on_top();
        let v = if self.place.resizable {
            v.with_min_inner_size(self.min_size())
        } else {
            v
        };
        match self.position() {
            Some(at) => v.with_position(at),
            None => v,
        }
    }

    /// Shows the hidden window again.
    pub fn show(&self, ctx: &egui::Context) {
        let min = if self.place.resizable {
            self.min_size()
        } else {
            egui::Vec2::ZERO
        };
        ctx.send_viewport_cmd(ViewportCommand::Resizable(self.place.resizable));
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(min));
        self.apply(ctx);
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    fn apply(&self, ctx: &egui::Context) {
        if let Some(at) = self.position() {
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(at));
        }
        let size = vec2(self.place.width, self.now);
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
    }

    /// The place of a picture of this shape, up to a quarter of the screen, at the panel's corner.
    fn quarter(&self, picture: egui::Vec2, around: egui::Vec2) -> egui::Rect {
        let [left, top, w, h] = self.place.screen.unwrap_or([0.0, 0.0, 1280.0, 720.0]);
        let room = vec2(w, h) / 2.0 - around;
        let scale = (room.x / picture.x).min(room.y / picture.y);
        let size = (picture * scale + around).max(MIN);
        let x = self.place.x.unwrap_or(left) + self.place.width - size.x;
        let y = self.place.y.unwrap_or(top);
        let y = if self.place.at_top {
            y
        } else {
            y + self.place.max_height - size.y
        };
        let at = egui::pos2(x.max(left + crate::GAP), y.max(top + crate::GAP));
        egui::Rect::from_min_size(at, size)
    }

    /// Makes room for the camera picture; `fit` and `shrink` go back.
    pub fn enlarge(&mut self, ctx: &egui::Context, picture: egui::Vec2, around: egui::Vec2) {
        let new = self.quarter(picture, around);
        let before = match self.big {
            Some((now, _)) if self.full || (now.size() - new.size()).abs().max_elem() < 1.0 => {
                return;
            }
            Some((_, before)) => before,
            None => {
                let at = ctx.input(|i| i.viewport().outer_rect).map(|r| r.min);
                let at = at.or(self.position()).unwrap_or_default();
                egui::Rect::from_min_size(at, ctx.content_rect().size())
            }
        };
        self.big = Some((new, before));
        // Only the user's own drags count as a new size.
        self.dragged = None;
        self.move_to(ctx, new);
    }

    pub fn is_big(&self) -> bool {
        self.big.is_some()
    }

    pub fn set_full(&mut self, ctx: &egui::Context, full: bool) {
        self.full = full;
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(full));
        if let Some((now, _)) = self.big.filter(|_| !full) {
            self.move_to(ctx, now);
        }
    }

    /// Ends the big view.
    pub fn shrink(&mut self, ctx: &egui::Context) {
        let Some((_, before)) = self.big.take() else {
            return;
        };
        if self.full {
            self.set_full(ctx, false);
        }
        self.now = before.height();
        self.move_to(ctx, before);
    }

    fn move_to(&self, ctx: &egui::Context, to: egui::Rect) {
        if self.position().is_some() {
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(to.min));
        }
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(to.size()));
    }

    pub fn fit(&mut self, ctx: &egui::Context, detail: Option<f32>) {
        self.shrink(ctx);
        let height = self.height(detail);
        if self.place.fixed || (height - self.now).abs() < 1.0 {
            return;
        }
        self.now = height;
        self.apply(ctx);
    }

    /// Resizes at the edges; the window has no frame that would do it.
    pub fn edges(&mut self, ctx: &egui::Context) {
        if !self.place.resizable || self.big.is_some() {
            return;
        }
        let area = ctx.content_rect();
        self.resized(area.size());
        let (at, pressed) = ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed()));
        let Some((direction, cursor)) = at.and_then(|at| edge(area, at)) else {
            return;
        };
        ctx.set_cursor_icon(cursor);
        if pressed {
            self.dragged = Some(area.size());
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
        }
    }

    fn resized(&mut self, size: egui::Vec2) {
        // Before the first drag every change is our own.
        if self
            .dragged
            .is_some_and(|d| (d - size).abs().max_elem() >= 1.0)
        {
            self.dragged = Some(size);
            self.place.fixed = true;
            self.changed = Some(Instant::now());
        }
    }

    /// A new size to remember. `now`: do not wait until it settled.
    pub fn new_size(&mut self, now: bool) -> Option<[u32; 2]> {
        if !now && self.changed?.elapsed() < SETTLED {
            return None;
        }
        self.changed.take()?;
        self.dragged
            .map(|d| [d.x.round() as u32, d.y.round() as u32])
    }
}

fn edge(area: egui::Rect, at: egui::Pos2) -> Option<(egui::ResizeDirection, egui::CursorIcon)> {
    use egui::{CursorIcon as C, ResizeDirection as D};
    let (left, right) = (at.x < area.min.x + EDGE, at.x > area.max.x - EDGE);
    let (top, bottom) = (at.y < area.min.y + EDGE, at.y > area.max.y - EDGE);
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => (D::NorthWest, C::ResizeNwSe),
        (_, true, _, true) => (D::SouthEast, C::ResizeNwSe),
        (_, true, true, _) => (D::NorthEast, C::ResizeNeSw),
        (true, _, _, true) => (D::SouthWest, C::ResizeNeSw),
        (true, ..) => (D::West, C::ResizeHorizontal),
        (_, true, ..) => (D::East, C::ResizeHorizontal),
        (_, _, true, _) => (D::North, C::ResizeVertical),
        (.., true) => (D::South, C::ResizeVertical),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place() -> Place {
        serde_json::from_str(r#"{"x":10,"y":20,"max_height":600,"resizable":true}"#).unwrap()
    }

    #[test]
    fn window_sits_at_the_tray_and_follows_the_cards() {
        let w = Window::new(place(), 300.0);
        assert_eq!((w.now, w.place.width), (300.0, 340.0));
        assert_eq!(w.position(), Some(egui::pos2(10.0, 320.0)));
        assert_eq!(w.height(Some(9000.0)), 600.0);
        let at_top = Place {
            at_top: true,
            ..place()
        };
        let w = Window::new(at_top, 300.0);
        assert_eq!(w.position(), Some(egui::pos2(10.0, 20.0)));
        assert_eq!(Window::new(Place::default(), 300.0).position(), None);
    }

    #[test]
    fn camera_gets_up_to_a_quarter_of_the_screen_at_the_same_corner() {
        let screen = Some([0.0, 0.0, 1920.0, 1040.0]);
        let place = Place {
            x: Some(1572.0),
            y: Some(392.0),
            max_height: 640.0,
            screen,
            ..Place::default()
        };
        let around = vec2(24.0, 66.0);
        let r = Window::new(place.clone(), 300.0).quarter(vec2(1600.0, 900.0), around);
        assert_eq!((r.max, r.height()), (egui::pos2(1912.0, 1032.0), 520.0));
        assert!(r.width() <= 960.0);
        // Portrait picture, tray at the top left.
        let place = Place {
            x: Some(8.0),
            y: Some(8.0),
            at_top: true,
            ..place
        };
        let r = Window::new(place, 300.0).quarter(vec2(900.0, 1600.0), around);
        assert_eq!((r.min.y, r.height()), (8.0, 520.0));
        assert!(r.min.x >= 8.0);
    }

    #[test]
    fn only_a_size_the_user_dragged_is_reported_and_kept() {
        let mut w = Window::new(place(), 300.0);
        w.resized(vec2(340.0, 500.0));
        assert_eq!(w.new_size(true), None);
        w.dragged = Some(vec2(340.0, 500.0));
        w.resized(vec2(420.4, 500.0));
        assert_eq!(w.new_size(false), None);
        assert_eq!(w.new_size(true), Some([420, 500]));
        assert_eq!(w.new_size(true), None);
        assert!(w.place.fixed);
    }

    #[test]
    fn edges_and_corners_are_found() {
        let area = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(300.0, 400.0));
        let at = |x, y| edge(area, egui::pos2(x, y)).map(|(d, _)| d);
        assert_eq!(at(1.0, 1.0), Some(egui::ResizeDirection::NorthWest));
        assert_eq!(at(299.0, 200.0), Some(egui::ResizeDirection::East));
        assert_eq!(at(150.0, 399.0), Some(egui::ResizeDirection::South));
        assert_eq!(at(150.0, 200.0), None);
    }
}
