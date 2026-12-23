//! Window size: follows the cards and notifications, and an open detail view.

use crate::WIDTH;
use eframe::egui::{self, vec2};

/// The window grows for a detail view that is higher than the grid.
pub struct Window {
    pub grid: f32,
    pub now: f32,
    pub max: f32,
    /// Position of the bottom edge when the tray is at the bottom: the window grows upwards.
    pub bottom: Option<egui::Pos2>,
}

impl Window {
    pub fn fit(&mut self, ctx: &egui::Context, detail: Option<f32>) {
        let height = detail.map_or(self.grid, |d| d.max(self.grid)).min(self.max);
        if (height - self.now).abs() < 1.0 {
            return;
        }
        self.now = height;
        if let Some(b) = self.bottom {
            let at = egui::pos2(b.x, b.y - height);
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(at));
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(WIDTH, height)));
    }
}
