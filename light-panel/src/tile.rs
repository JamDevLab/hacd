//! Draws one card and reports what the user did with it.

use crate::content::{self, Contents};
use crate::fonts;
use crate::protocol::{Card, Control, DetailRow};
use crate::theme::{Palette, card_colors};
use eframe::egui::{self, Align2, Color32, FontId, Rect, Stroke, StrokeKind, pos2, vec2};

/// Height of the slider, stepper or button strip.
const STRIP: f32 = 26.0;
const PAD: f32 = 8.0;
/// Side of the button that opens the detail view.
const CORNER: f32 = 24.0;

/// What the panel remembers about a card between two states of the app.
#[derive(Default, Clone, Copy)]
pub struct Local {
    /// Value the user just chose; shown until HA reports a new one.
    pub value: Option<f64>,
    /// The first of two clicks happened.
    pub asking: bool,
}

pub enum Input {
    /// A click on a card with a question; nothing is sent yet.
    Ask,
    Run(String),
    /// A slider is being dragged: show the value, do not send it.
    Drag(String, f64),
    Set(String, f64),
    /// The corner button: open the detail view.
    Detail,
}

pub fn draw(
    ui: &mut egui::Ui,
    card: &Card,
    local: Local,
    contents: &Contents,
    p: &Palette,
    rect: Rect,
) -> Option<Input> {
    let (fill, text, muted) = card_colors(p, card);
    let hinting = card.tap.is_none() && !card.hint.is_empty();
    // Without a history there is nothing to open.
    let opens = card.opens() && (!card.graph || contents.history(&card.id).is_some());
    let clickable = card.tap.is_some() || opens || hinting;
    let sense = if clickable {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    // The body is the click target; strips are added later, so they get their own clicks.
    let body = ui.interact(rect, ui.scope_id().with(&card.id), sense);
    body.widget_info(|| {
        let label = format!("{}, {}", card.title, card.state);
        egui::WidgetInfo::labeled(egui::Role::Button, clickable, label)
    });
    let active = clickable && (body.hovered() || body.has_focus());
    let border = if active { p.accent } else { p.border };
    let width = if body.has_focus() { 2.0 } else { 1.0 };
    ui.painter().rect(
        rect,
        8,
        fill,
        Stroke::new(width, border),
        StrokeKind::Inside,
    );

    let picture = contents.picture(&card.id);
    if let Some(picture) = picture.filter(|_| card.is_camera()) {
        content::cover(ui, rect.shrink(width), picture, 7.0, card.crop);
        let clicked = body.on_hover_text(&card.title).clicked();
        return clicked.then_some(Input::Detail);
    }
    let graph = contents.graph(&card.id).filter(|_| card.graph);

    let strips = usize::from(card.control.is_some()) + usize::from(!card.buttons.is_empty());
    // Icon beside the text when the card is wide or its lower part is taken, else above it.
    let beside = card.w > 1 || strips > 0 || graph.is_some();
    let mut at = rect.min + vec2(PAD + 1.0, PAD);
    // One cell with a corner button is too narrow for icon and name side by side.
    let cramped = beside && card.w == 1 && (!card.detail.is_empty() || graph.is_some());
    if let Some(picture) = picture.filter(|_| !cramped) {
        // Beside the text it may use the empty part above the strips.
        let free = rect.height() - PAD - 6.0 - strips as f32 * (STRIP + 2.0);
        let most = if card.popup { 120.0 } else { 80.0 };
        let side = if beside { free.clamp(30.0, most) } else { 24.0 };
        // A webcam picture is wide.
        let width = if card.popup { side * 1.5 } else { side };
        let round = card.picture.as_ref().is_some_and(|p| p.kind == "avatar");
        let radius = if round { side / 2.0 } else { 5.0 };
        content::cover(
            ui,
            Rect::from_min_size(at, vec2(width, side)),
            picture,
            radius,
            0.5,
        );
        at += if beside {
            vec2(width + 9.0, 0.0)
        } else {
            vec2(0.0, side + 1.0)
        };
    } else if let Some(glyph) = card.glyph.filter(|_| !cramped) {
        let size = 22.0;
        let pos = if beside { at + vec2(0.0, 5.0) } else { at };
        ui.painter()
            .text(pos, Align2::LEFT_TOP, glyph, fonts::icon(size), text);
        at += if beside {
            vec2(size + 7.0, 0.0)
        } else {
            vec2(0.0, size + 3.0)
        };
    }
    let room = rect.max.x - PAD - at.x;
    let narrow = card.w == 1;
    let state = match (local, &card.confirm, &card.control) {
        (Local { asking: true, .. }, Some(question), _) => question.clone(),
        (Local { asking: true, .. }, ..) if hinting => card.hint.clone(),
        // No room for the target between the buttons.
        (Local { value, .. }, _, Some(c)) if narrow && c.stepper => {
            let target = degrees(value.unwrap_or(c.value));
            if card.short.is_empty() {
                target
            } else {
                format!("{} › {target}", card.short)
            }
        }
        _ if narrow && !card.short.is_empty() => card.short.clone(),
        (Local { value: Some(v), .. }, _, Some(c)) if !c.stepper => format!("{v:.0} %"),
        _ => card.state.clone(),
    };
    let mut taken = 0.0;
    if !card.corner.is_empty() {
        let at = pos2(rect.max.x - PAD, rect.min.y + 6.0);
        let font = FontId::proportional(11.0);
        let drawn = ui
            .painter()
            .text(at, Align2::RIGHT_TOP, &card.corner, font, muted);
        if beside {
            taken = drawn.width() + 4.0;
        }
    }
    // Beside the icon the title shares its line with the corner button.
    let corner = if beside && !card.detail.is_empty() {
        CORNER - PAD
    } else {
        0.0
    };
    let cut = line(
        ui,
        at,
        room - corner - taken,
        &card.title,
        fonts::strong(14.0),
        text,
    );
    let cut = line(
        ui,
        at + vec2(0.0, 19.0),
        room,
        &state,
        FontId::proportional(12.0),
        muted,
    ) || cut;
    // A high printer tile has room for some of its details; the file name is too long for it.
    if card.popup && card.h > 1 && card.w > 2 {
        let infos = card.detail.iter().filter_map(|row| match row {
            DetailRow::Info { label, value } => Some(format!("{label}: {value}")),
            _ => None,
        });
        for (i, info) in infos.skip(1).take(4).enumerate() {
            let at = at + vec2(0.0, 40.0 + 16.0 * i as f32);
            line(ui, at, room, &info, FontId::proportional(12.0), muted);
        }
    }
    let full = if card.short.is_empty() {
        &state
    } else {
        &card.state
    };
    let hover = format!("{}\n{full}", card.title);
    let body = if cut || (narrow && !card.short.is_empty()) {
        body.on_hover_text(hover)
    } else {
        body
    };

    let mut input = None;
    if body.clicked() {
        input = match (&card.confirm, &card.tap) {
            (Some(_), _) if !local.asking => Some(Input::Ask),
            (_, None) if opens => Some(Input::Detail),
            (_, None) if hinting => Some(Input::Ask),
            (_, tap) => tap.clone().map(Input::Run),
        };
    }
    if let Some(points) = graph {
        let min = pos2(rect.min.x + PAD, rect.min.y + 48.0);
        let area = Rect::from_min_max(min, rect.max - vec2(PAD, 6.0));
        content::graph(ui, area, points, p);
    }
    if let Some(part) = card.progress {
        let min = pos2(rect.min.x + PAD, rect.max.y - 5.0);
        let bar = Rect::from_min_size(min, vec2(rect.width() - 2.0 * PAD, 3.0));
        let done = Rect::from_min_size(min, vec2(bar.width() * part.clamp(0.0, 1.0), 3.0));
        ui.painter()
            .rect_filled(bar, 1.5, fill.lerp_to_gamma(text, 0.2));
        ui.painter().rect_filled(done, 1.5, text);
    }
    if !card.detail.is_empty() {
        let min = pos2(rect.max.x - CORNER - 2.0, rect.min.y + 2.0);
        let cell = Rect::from_min_size(min, vec2(CORNER, CORNER));
        let on_cell = egui::UiBuilder::new().max_rect(cell);
        let clicked = ui
            .scope_builder(on_cell, |ui| {
                tint(ui, fill, text);
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                let dots = crate::icons::glyph("dots-horizontal");
                icon_button(ui, cell.size(), dots, &format!("Details: {}", card.title))
            })
            .inner;
        if clicked {
            input = Some(Input::Detail);
        }
    }
    let lift = if card.progress.is_some() { 11.0 } else { 5.0 };
    let strip = |from_bottom: usize| {
        let bottom = rect.max.y - lift - from_bottom as f32 * (STRIP + 2.0);
        Rect::from_min_max(
            pos2(rect.min.x + PAD, bottom - STRIP),
            pos2(rect.max.x - PAD, bottom),
        )
    };
    if let Some(c) = &card.control {
        let value = local.value.unwrap_or(c.value);
        let on_strip = egui::UiBuilder::new().max_rect(strip(0));
        let done = ui
            .scope_builder(on_strip, |ui| {
                tint(ui, fill, text);
                if c.stepper && narrow {
                    halves(ui, c, value)
                } else if c.stepper {
                    stepper(ui, c, value, text)
                } else {
                    slider(ui, c, value)
                }
            })
            .inner;
        input = done.or(input);
    }
    if !card.buttons.is_empty() {
        let area = strip(strips - 1);
        let step = area.width() / card.buttons.len() as f32;
        for (i, b) in card.buttons.iter().enumerate() {
            let min = area.min + vec2(i as f32 * step, 0.0);
            let cell = Rect::from_min_size(min, vec2(step - 4.0, STRIP));
            let on_cell = egui::UiBuilder::new().max_rect(cell);
            let clicked = ui
                .scope_builder(on_cell, |ui| {
                    tint(ui, fill, text);
                    icon_button(ui, cell.size(), b.glyph, &b.label)
                })
                .inner;
            if clicked {
                input = Some(Input::Run(b.action.clone()));
            }
        }
    }
    input
}

/// One line of text, cut with "…" when it does not fit; true if it was cut.
pub fn line(
    ui: &egui::Ui,
    at: egui::Pos2,
    room: f32,
    text: &str,
    font: FontId,
    color: Color32,
) -> bool {
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(room);
    let galley = ui.painter().layout_job(job);
    let cut = galley.elided;
    ui.painter().galley(at, galley, color);
    cut
}

/// Controls take the card's own colours, so they stay readable on every card colour.
pub fn tint(ui: &mut egui::Ui, fill: Color32, text: Color32) {
    let v = ui.visuals_mut();
    let mix = |t| fill.lerp_to_gamma(text, t);
    v.selection.bg_fill = mix(0.75);
    v.slider_trailing_fill = true;
    let w = &mut v.widgets;
    for (style, t) in [
        (&mut w.inactive, 0.14),
        (&mut w.hovered, 0.3),
        (&mut w.active, 0.45),
    ] {
        style.bg_fill = mix(t);
        style.weak_bg_fill = mix(t);
        style.fg_stroke = Stroke::new(1.5, text);
        style.corner_radius = 6.into();
    }
}

fn icon_button(ui: &mut egui::Ui, size: egui::Vec2, glyph: Option<char>, label: &str) -> bool {
    let icon = egui::RichText::new(glyph.unwrap_or('•')).font(fonts::icon(18.0));
    // Else the button is bigger than its place, and grows more under the mouse.
    ui.spacing_mut().button_padding = egui::Vec2::ZERO;
    ui.visuals_mut().widgets.hovered.expansion = 0.0;
    ui.visuals_mut().widgets.active.expansion = 0.0;
    let button = ui.add_sized(size, egui::Button::new(icon));
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    button.on_hover_text(label).clicked()
}

pub fn slider(ui: &mut egui::Ui, c: &Control, mut value: f64) -> Option<Input> {
    // The slider rounds to its steps and reports that as a change, which would send an action.
    value = (c.min + ((value - c.min) / c.step).round() * c.step)
        .max(c.min)
        .min(c.max);
    ui.spacing_mut().slider_width = ui.available_width();
    let range = c.min..=c.max;
    let slider = egui::Slider::new(&mut value, range)
        .step_by(c.step)
        .show_value(false);
    let r = ui.add_sized(ui.available_size(), slider);
    if r.drag_stopped() || (r.changed() && !r.dragged()) {
        Some(Input::Set(c.action.clone(), value))
    } else {
        r.changed().then(|| Input::Drag(c.action.clone(), value))
    }
}

fn degrees(value: f64) -> String {
    format!("{}°", (value * 10.0).round() / 10.0)
}

/// Not `clamp`: that panics when an entity reports a minimum above its maximum.
fn stepped(c: &Control, value: f64, up: bool) -> f64 {
    let next = if up { value + c.step } else { value - c.step };
    next.max(c.min).min(c.max)
}

fn step(c: &Control, value: f64, up: bool) -> Input {
    Input::Set(c.action.clone(), stepped(c, value, up))
}

/// − and + share the whole width of a narrow tile.
fn halves(ui: &mut egui::Ui, c: &Control, value: f64) -> Option<Input> {
    let area = ui.max_rect();
    let size = vec2((area.width() - 4.0) / 2.0, area.height());
    let mut out = None;
    for (min, icon, up) in [
        (area.min, "minus", false),
        (pos2(area.max.x - size.x, area.min.y), "plus", true),
    ] {
        let place = egui::UiBuilder::new().max_rect(Rect::from_min_size(min, size));
        let next = degrees(stepped(c, value, up));
        let glyph = crate::icons::glyph(icon);
        if ui
            .scope_builder(place, |ui| icon_button(ui, size, glyph, &next))
            .inner
        {
            out = Some(step(c, value, up));
        }
    }
    out
}

pub fn stepper(ui: &mut egui::Ui, c: &Control, value: f64, text: Color32) -> Option<Input> {
    let area = ui.max_rect();
    let size = vec2(STRIP, area.height());
    let button = |ui: &mut egui::Ui, min, label| {
        ui.put(Rect::from_min_size(min, size), egui::Button::new(label))
            .clicked()
    };
    let minus = button(ui, area.min, "−");
    let plus = button(ui, pos2(area.max.x - STRIP, area.min.y), "+");
    let font = FontId::proportional(14.0);
    let label = format!("{value:.1}°");
    ui.painter()
        .text(area.center(), Align2::CENTER_CENTER, label, font, text);
    (minus || plus).then(|| step(c, value, plus))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swapped_limits_of_a_thermostat_do_not_panic() {
        let c = Control {
            stepper: true,
            action: "temperature".into(),
            value: 20.0,
            min: 30.0,
            max: 10.0,
            step: 0.5,
        };
        assert_eq!(stepped(&c, 20.0, true), 10.0);
    }

    /// Lights report colours like 28.395, and showing one must not send it back.
    #[test]
    fn slider_sends_nothing_without_input() {
        for value in [28.395, -3.0, 400.0] {
            let control = Control {
                stepper: false,
                action: "color".into(),
                value,
                min: 0.0,
                max: 360.0,
                step: 1.0,
            };
            let mut input = None;
            let ctx = egui::Context::default();
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                input = slider(ui, &control, value);
            });
            out.textures_delta.clear();
            assert!(input.is_none(), "{value}");
        }
    }
}
