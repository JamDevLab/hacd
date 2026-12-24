//! The history graph in the big view: scale, times and the value under the mouse.

use crate::content::{self, History};
use crate::theme::Palette;
use eframe::egui::{self, Align2, FontId, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

pub const HEIGHT: f32 = 220.0;
/// Room for the times under the graph.
const FOOT: f32 = 18.0;
const TEXT: f32 = 11.0;

pub fn show(ui: &mut egui::Ui, history: Option<&History>, unit: &str, p: &Palette) {
    let size = vec2(ui.available_width(), HEIGHT);
    let (area, response) = ui.allocate_exact_size(size, Sense::hover());
    let Some(History { points, times }) = history else {
        return;
    };
    let font = FontId::proportional(TEXT);
    let paint = ui.painter();
    let values = || points.iter().map(|v| v[1]);
    let low = values().fold(f64::INFINITY, f64::min);
    let high = values().fold(f64::NEG_INFINITY, f64::max);
    // A constant value is drawn in the middle and needs one label.
    let scale: &[(f32, f64)] = if high > low {
        &[(0.0, high), (0.5, (low + high) / 2.0), (1.0, low)]
    } else {
        &[(0.5, low)]
    };
    let labels = scale.iter().map(|(_, v)| with_unit(*v, unit));
    let labels: Vec<_> = labels
        .map(|t| paint.layout_no_wrap(t, font.clone(), p.muted))
        .collect();
    let gutter = labels.iter().map(|l| l.size().x).fold(0.0, f32::max) + 6.0;
    let plot = Rect::from_min_max(
        area.min + vec2(gutter, TEXT / 2.0 + 2.0),
        area.max - vec2(3.0, FOOT),
    );
    for ((at, _), label) in scale.iter().zip(labels) {
        let y = egui::lerp(plot.y_range(), *at);
        paint.hline(plot.x_range(), y, Stroke::new(1.0, p.border));
        let corner = pos2(plot.min.x - 6.0 - label.size().x, y - label.size().y / 2.0);
        paint.galley(corner, label, p.muted);
    }
    let foot = |x: f32, align: Align2, time: Option<&String>| {
        let time = time.map_or("", String::as_str);
        paint.text(pos2(x, area.max.y), align, time, font.clone(), p.muted);
    };
    foot(plot.min.x, Align2::LEFT_BOTTOM, times.first());
    foot(plot.max.x, Align2::RIGHT_BOTTOM, times.last());
    let line = content::line(points, plot);
    paint.add(egui::Shape::line(line.clone(), Stroke::new(2.0, p.accent)));

    let Some(mouse) = response.hover_pos() else {
        return;
    };
    let Some(i) = nearest(&line, mouse.x) else {
        return;
    };
    let at = line[i];
    paint.vline(at.x, plot.y_range(), Stroke::new(1.0, p.muted));
    paint.circle(at, 4.0, p.accent, Stroke::new(1.5, p.bg));
    let time = times.get(i).map_or("", String::as_str);
    let text = format!("{}\n{time}", with_unit(points[i][1], unit));
    let text = paint.layout_no_wrap(text, FontId::proportional(12.0), p.text);
    let bubble = bubble(text.size() + vec2(12.0, 8.0), at.x, mouse.y, plot);
    let border = Stroke::new(1.0, p.border);
    paint.rect(bubble, 5, p.surface, border, StrokeKind::Inside);
    paint.galley(bubble.min + vec2(6.0, 4.0), text, p.text);
}

/// Right of the marked point, or left of it when there is no room; never outside of the graph.
fn bubble(size: egui::Vec2, x: f32, y: f32, plot: Rect) -> Rect {
    let right = x + 10.0;
    let left = if right + size.x > plot.max.x {
        x - 10.0 - size.x
    } else {
        right
    };
    let top = (y - size.y - 6.0).clamp(plot.min.y, (plot.max.y - size.y).max(plot.min.y));
    Rect::from_min_size(pos2(left.max(plot.min.x), top), size)
}

fn nearest(line: &[egui::Pos2], x: f32) -> Option<usize> {
    let far = |i: &usize| (line[*i].x - x).abs();
    (0..line.len()).min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// At most two decimals.
fn with_unit(value: f64, unit: &str) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    // `+ 0.0` turns -0 into 0.
    format!("{} {unit}", rounded + 0.0).trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_have_at_most_two_decimals() {
        assert_eq!(with_unit(21.456, "°C"), "21.46 °C");
        assert_eq!(with_unit(412.0, "W"), "412 W");
        assert_eq!(with_unit(-0.001, ""), "0");
    }

    #[test]
    fn the_mouse_picks_the_nearest_point() {
        let line = [pos2(0.0, 5.0), pos2(10.0, 5.0), pos2(30.0, 5.0)];
        assert_eq!(nearest(&line, -5.0), Some(0));
        assert_eq!(nearest(&line, 19.0), Some(1));
        assert_eq!(nearest(&line, 99.0), Some(2));
        assert_eq!(nearest(&[], 1.0), None);
    }

    #[test]
    fn the_bubble_stays_in_the_graph() {
        let plot = Rect::from_min_max(pos2(40.0, 10.0), pos2(300.0, 200.0));
        for (x, y) in [(40.0, 10.0), (300.0, 200.0), (170.0, 100.0)] {
            assert!(plot.contains_rect(bubble(vec2(70.0, 36.0), x, y, plot)));
        }
    }
}
