//! Detail view of one card (controls, cover art, camera): takes the place of the grid while open.

use crate::protocol::{Card, DetailOption, DetailRow};
use crate::theme::Palette;
use crate::tile::{self, Input};
use crate::{GAP, HOLD, fonts, icons};
use eframe::egui::{self, Color32, RichText, Sense, Stroke, vec2};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub const TITLE: f32 = 34.0;
const CONTROL: f32 = 32.0;

pub struct Detail {
    pub card: String,
    /// Per action: the chosen value, shown until the card changes or `HOLD` is over.
    pending: HashMap<String, (Value, Instant)>,
    /// Action whose first of two clicks happened, and when.
    asking: Option<(String, Instant)>,
}

/// What the user did with a row; only `send` goes to the app.
struct Change {
    action: String,
    value: Value,
    send: bool,
}

impl Detail {
    pub fn new(card: String) -> Self {
        Self {
            card,
            pending: HashMap::new(),
            asking: None,
        }
    }

    pub fn card_changed(&mut self) {
        self.pending.clear();
        self.asking = None;
    }

    fn known(&self, action: &str) -> Option<&Value> {
        let (value, at) = self.pending.get(action)?;
        (at.elapsed() < HOLD).then_some(value)
    }

    /// The action to send, if any.
    pub fn show(&mut self, ui: &mut egui::Ui, card: &Card, p: &Palette) -> Option<(String, Value)> {
        let mut change = None;
        for (i, row) in card.detail.iter().enumerate() {
            let done = ui.push_id(i, |ui| self.row(ui, row, p)).inner;
            change = done.or(change);
        }
        let change = change?;
        if self.asks(card, &change.action) {
            return None;
        }
        let Change {
            action,
            value,
            send,
        } = change;
        self.pending
            .insert(action.clone(), (value.clone(), Instant::now()));
        send.then_some((action, value))
    }

    /// True for the first click on an action with a question.
    fn asks(&mut self, card: &Card, action: &str) -> bool {
        let options = card.detail.iter().flat_map(|r| match r {
            DetailRow::Choice { options, .. } => &options[..],
            _ => &[],
        });
        let question = options.filter(|o| o.action == action);
        if question.clone().all(|o| o.confirm.is_empty()) || self.asked(action) {
            self.asking = None;
            return false;
        }
        self.asking = Some((action.into(), Instant::now()));
        true
    }

    fn asked(&self, action: &str) -> bool {
        let asking = self.asking.as_ref();
        asking.is_some_and(|(a, at)| a == action && at.elapsed() < HOLD)
    }

    fn row(&self, ui: &mut egui::Ui, row: &DetailRow, p: &Palette) -> Option<Change> {
        match row {
            DetailRow::Control { label, control } => {
                let known = self.known(&control.action).and_then(Value::as_f64);
                let value = known.unwrap_or(control.value);
                let shown = (!control.stepper).then(|| format!("{value:.0} %"));
                caption(ui, label, shown.as_deref(), p);
                let input = strip(ui, p, |ui| {
                    if control.stepper {
                        tile::stepper(ui, control, value, p.text)
                    } else {
                        tile::slider(ui, control, value)
                    }
                });
                change(input, |v| json!(v))
            }
            DetailRow::Color { label, value } => {
                let [hue, sat] = self.pair("color", *value);
                caption(ui, label, None, p);
                let rainbow = |t: f32| hsl(t * 360.0, 1.0);
                let tint = |t: f32| hsl(hue as f32, t);
                let h = gradient(ui, p, "hue", hue, 360.0, rainbow);
                let s = gradient(ui, p, "saturation", sat, 100.0, tint);
                change(h, |h| json!([h, sat])).or(change(s, |s| json!([hue, s])))
            }
            DetailRow::Range {
                labels,
                value,
                min,
                max,
                step,
            } => {
                let now = self.pair("range", *value);
                let mut out = None;
                for (i, label) in labels.iter().enumerate() {
                    let control = crate::protocol::Control {
                        stepper: true,
                        action: "range".into(),
                        value: now[i],
                        min: *min,
                        max: *max,
                        step: *step,
                    };
                    caption(ui, label, None, p);
                    let input = strip(ui, p, |ui| tile::stepper(ui, &control, now[i], p.text));
                    out = change(input, |v| json!(range_with(now, i, v))).or(out);
                }
                out
            }
            DetailRow::Seek {
                label,
                position,
                duration,
                since,
            } => {
                // Whole seconds like the slider's steps.
                let duration = duration.floor();
                let now = SystemTime::now().duration_since(UNIX_EPOCH);
                let now = now.map_or(0.0, |t| t.as_secs_f64());
                let value = self.known("seek").and_then(Value::as_f64);
                let value = value.unwrap_or_else(|| playback(*position, duration, *since, now));
                let shown = format!("{} / {}", clock(value), clock(duration));
                caption(ui, label, Some(&shown), p);
                let control = crate::protocol::Control {
                    stepper: false,
                    action: "seek".into(),
                    value,
                    min: 0.0,
                    max: duration,
                    step: 1.0,
                };
                let input = strip(ui, p, |ui| tile::slider(ui, &control, value));
                change(input, |v| json!(v))
            }
            DetailRow::Info { label, value } => {
                caption(ui, label, Some(value), p);
                None
            }
            DetailRow::Choice { label, options } => {
                if !label.is_empty() {
                    caption(ui, label, None, p);
                }
                self.choice(ui, options, p)
            }
        }
    }

    fn pair(&self, action: &str, fallback: [f64; 2]) -> [f64; 2] {
        self.known(action)
            .and_then(|v| Some([v.get(0)?.as_f64()?, v.get(1)?.as_f64()?]))
            .unwrap_or(fallback)
    }

    fn choice(&self, ui: &mut egui::Ui, options: &[DetailOption], p: &Palette) -> Option<Change> {
        let mut out = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().button_padding = vec2(10.0, 6.0);
            for o in options {
                let on = match self.known(&o.action) {
                    Some(v) if !v.is_null() => *v == o.value,
                    _ => o.on,
                };
                let (fill, text) = if on {
                    (p.accent, p.on_accent)
                } else {
                    (p.surface, p.text)
                };
                let face = match o.glyph {
                    Some(glyph) => RichText::new(glyph).font(fonts::icon(18.0)),
                    None => RichText::new(if self.asked(&o.action) {
                        &o.confirm
                    } else {
                        &o.label
                    })
                    .size(13.0),
                };
                let button = egui::Button::new(face.color(text))
                    .fill(fill)
                    .stroke(Stroke::new(1.0, if on { p.accent } else { p.border }))
                    .corner_radius(14.0);
                let button = ui.add(button);
                button.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::Button, true, on, &o.label)
                });
                let button = if o.glyph.is_some() {
                    button.on_hover_text(&o.label)
                } else {
                    button
                };
                if button.clicked() {
                    out = Some(Change {
                        action: o.action.clone(),
                        value: o.value.clone(),
                        send: true,
                    });
                }
            }
        });
        out
    }
}

/// Back button, card name and state; true when the view should close.
pub fn title(ui: &mut egui::Ui, card: &Card, back: &str, p: &Palette) -> bool {
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), TITLE), Sense::hover());
    let place = egui::Rect::from_min_size(area.min, vec2(30.0, 30.0));
    let glyph = icons::glyph("arrow-left").unwrap_or('<');
    let button = ui.put(
        place,
        egui::Button::new(RichText::new(glyph).font(fonts::icon(18.0))),
    );
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, back));
    let at = area.min + vec2(40.0, -1.0);
    let room = area.max.x - at.x;
    tile::line(ui, at, room, &card.title, fonts::strong(15.0), p.text);
    tile::line(
        ui,
        at + vec2(0.0, 19.0),
        room,
        &card.state,
        egui::FontId::proportional(12.0),
        p.muted,
    );
    button.on_hover_text(back).clicked()
}

/// A cover stays small, so the controls are in view.
pub fn picture(ui: &mut egui::Ui, picture: &egui::TextureHandle, height: f32) {
    let size = picture.resolution_vec2();
    let scale = (ui.available_width() / size.x).min(height / size.y);
    let (row, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), size.y * scale), Sense::hover());
    let place = egui::Rect::from_center_size(row.center(), size * scale);
    crate::content::cover(ui, place, picture, 6.0, 0.5);
}

/// Seconds into the title at `now`; while it plays it moves on from the last report.
fn playback(position: f64, duration: f64, since: Option<f64>, now: f64) -> f64 {
    let moved = since.map_or(0.0, |at| (now - at).max(0.0));
    (position + moved).min(duration)
}

fn clock(seconds: f64) -> String {
    let s = seconds as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Both targets after one changed; the other one moves along so that low stays below high.
fn range_with(now: [f64; 2], i: usize, v: f64) -> [f64; 2] {
    let mut next = now;
    next[i] = v;
    if next[0] > next[1] {
        next[1 - i] = v;
    }
    next
}

fn change(input: Option<Input>, value: impl Fn(f64) -> Value) -> Option<Change> {
    let (action, v, send) = match input? {
        Input::Set(action, v) => (action, v, true),
        Input::Drag(action, v) => (action, v, false),
        _ => return None,
    };
    Some(Change {
        action,
        value: value(v),
        send,
    })
}

fn caption(ui: &mut egui::Ui, label: &str, value: Option<&str>, p: &Palette) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.0).color(p.muted));
        if let Some(value) = value {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(value).size(12.0).color(p.text));
            });
        }
    });
}

/// Full width area of one control in the panel's colours.
fn strip<R>(ui: &mut egui::Ui, p: &Palette, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let size = vec2(ui.available_width(), CONTROL);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
        tile::tint(ui, p.bg, p.text);
        ui.visuals_mut().selection.bg_fill = p.accent;
        add(ui)
    })
    .inner
}

/// A slider on a colour strip; only the knob's ring is drawn over it.
fn gradient(
    ui: &mut egui::Ui,
    p: &Palette,
    name: &str,
    value: f64,
    max: f64,
    color: impl Fn(f32) -> Color32,
) -> Option<Input> {
    let control = crate::protocol::Control {
        stepper: false,
        action: "color".into(),
        value,
        min: 0.0,
        max,
        step: 1.0,
    };
    ui.push_id(name, |ui| {
        strip(ui, p, |ui| {
            let bar = ui.max_rect().shrink2(vec2(0.0, 6.0));
            let mut mesh = egui::Mesh::default();
            const STEPS: u32 = 36;
            for i in 0..=STEPS {
                let t = i as f32 / STEPS as f32;
                let x = egui::lerp(bar.x_range(), t);
                mesh.colored_vertex(egui::pos2(x, bar.min.y), color(t));
                mesh.colored_vertex(egui::pos2(x, bar.max.y), color(t));
                if i > 0 {
                    mesh.add_triangle(2 * i - 2, 2 * i - 1, 2 * i);
                    mesh.add_triangle(2 * i - 1, 2 * i, 2 * i + 1);
                }
            }
            ui.painter().add(mesh);
            let v = ui.visuals_mut();
            v.slider_trailing_fill = false;
            let w = &mut v.widgets;
            for style in [&mut w.inactive, &mut w.hovered, &mut w.active] {
                style.bg_fill = Color32::TRANSPARENT;
                // Dark on every hue in both themes.
                style.fg_stroke = Stroke::new(3.0, Color32::from_rgb(0x1a, 0x1a, 0x1a));
            }
            tile::slider(ui, &control, value)
        })
    })
    .inner
}

/// HSL with 50 % lightness, like the web panel's sliders; `sat` 0 to 1.
fn hsl(hue: f32, sat: f32) -> Color32 {
    let part = |n: f32| {
        let k = (n + hue / 30.0) % 12.0;
        let v = 0.5 - sat * 0.5 * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0);
        (v * 255.0).round() as u8
    };
    Color32::from_rgb(part(0.0), part(8.0), part(4.0))
}

/// Height of the window that shows `content` without scrolling.
pub fn window_height(content: f32) -> f32 {
    2.0 * crate::MARGIN + TITLE + GAP + content
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hues_are_the_known_colours() {
        assert_eq!(hsl(0.0, 1.0), Color32::from_rgb(255, 0, 0));
        assert_eq!(hsl(120.0, 1.0), Color32::from_rgb(0, 255, 0));
        assert_eq!(hsl(240.0, 1.0), Color32::from_rgb(0, 0, 255));
        assert_eq!(hsl(200.0, 0.0), Color32::from_rgb(128, 128, 128));
    }

    #[test]
    fn playback_moves_on_while_playing_and_stops_at_the_end() {
        assert_eq!(playback(10.0, 200.0, None, 99.0), 10.0);
        assert_eq!(playback(10.0, 200.0, Some(60.0), 65.0), 15.0);
        assert_eq!(playback(10.0, 200.0, Some(60.0), 50.0), 10.0);
        assert_eq!(playback(10.0, 200.0, Some(60.0), 999.0), 200.0);
        assert_eq!(clock(125.9), "2:05");
    }

    #[test]
    fn range_never_crosses() {
        assert_eq!(range_with([19.0, 24.0], 0, 20.0), [20.0, 24.0]);
        assert_eq!(range_with([24.0, 24.0], 0, 24.5), [24.5, 24.5]);
        assert_eq!(range_with([20.0, 20.0], 1, 19.5), [19.5, 19.5]);
    }

    #[test]
    fn chosen_value_is_shown_until_the_card_changes() {
        let mut d = Detail::new("c1".into());
        d.pending
            .insert("color".into(), (json!([10.0, 50.0]), Instant::now()));
        assert_eq!(d.pair("color", [0.0, 100.0]), [10.0, 50.0]);
        d.card_changed();
        assert_eq!(d.pair("color", [0.0, 100.0]), [0.0, 100.0]);
    }

    #[test]
    fn an_action_with_a_question_needs_two_clicks() {
        let card = json!({"id": "c1", "title": "P", "detail": [{"kind": "choice", "label": "", "options": [
            {"action": "pause", "value": null, "label": "Pause", "on": false},
            {"action": "cancel", "value": null, "label": "Cancel", "on": false, "confirm": "Sure?"}]}]});
        let card: Card = serde_json::from_value(card).unwrap();
        let mut d = Detail::new("c1".into());
        assert!(d.asks(&card, "cancel") && !d.asks(&card, "cancel"));
        assert!(d.asks(&card, "cancel") && !d.asks(&card, "pause"));
        assert!(
            d.asks(&card, "cancel"),
            "another click takes the question back"
        );
    }
}
