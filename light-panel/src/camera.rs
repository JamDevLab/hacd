//! Big camera view: a quarter of the screen beside the tray, or the full screen after a click.

use crate::protocol::{Card, State};
use crate::theme::Palette;
use crate::window::Window;
use crate::{GAP, MARGIN, detail, fonts, icons};
use eframe::egui::{self, Color32, Rect, Sense, vec2};

/// Side of the button in the corner.
const BUTTON: f32 = 30.0;

/// True when the view should close.
pub fn show(
    ui: &mut egui::Ui,
    card: &Card,
    state: &State,
    picture: Option<&egui::TextureHandle>,
    window: &mut Window,
    p: &Palette,
) -> bool {
    let size = picture.map_or(vec2(16.0, 9.0), |t| t.resolution_vec2());
    let around = vec2(2.0 * MARGIN, 2.0 * MARGIN + detail::TITLE + GAP);
    window.enlarge(ui.ctx(), size, around);
    let full = window.full;
    let screen = ui.ctx().content_rect();
    let mut back = false;
    let corner = if full {
        ui.painter()
            .with_clip_rect(screen)
            .rect_filled(screen, 0.0, Color32::BLACK);
        screen.right_top() + vec2(-BUTTON - MARGIN, MARGIN)
    } else {
        let corner = ui.max_rect().right_top() - vec2(BUTTON, 0.0);
        ui.scope(|ui| {
            ui.set_max_width(ui.available_width() - BUTTON - GAP);
            back = detail::title(ui, card, &state.back_label, p);
        });
        corner
    };
    let area = if full {
        screen
    } else {
        ui.available_rect_before_wrap()
    };
    let body = ui.interact(area, ui.scope_id().with("camera"), Sense::click());
    if let Some(picture) = picture {
        let place = inside(area, size);
        let all = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        ui.painter()
            .with_clip_rect(screen)
            .image(picture.id(), place, all, Color32::WHITE);
    }
    let name = if full {
        "fullscreen-exit"
    } else {
        "fullscreen"
    };
    let glyph = egui::RichText::new(icons::glyph(name).unwrap_or('+')).font(fonts::icon(20.0));
    let place = Rect::from_min_size(corner, vec2(BUTTON, BUTTON));
    let button = ui.put(place, egui::Button::new(glyph));
    let label = &state.fullscreen_label;
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if button.on_hover_text(label).clicked() || body.clicked() {
        window.set_full(ui.ctx(), !full);
    }
    back
}

/// The whole picture as big as `area` allows, in its middle.
fn inside(area: Rect, picture: egui::Vec2) -> Rect {
    let scale = (area.width() / picture.x).min(area.height() / picture.y);
    Rect::from_center_size(area.center(), picture * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picture_is_shown_whole_and_centred() {
        let area = Rect::from_min_size(egui::pos2(10.0, 0.0), vec2(200.0, 200.0));
        let r = inside(area, vec2(1600.0, 800.0));
        assert_eq!(
            (r.min, r.size()),
            (egui::pos2(10.0, 50.0), vec2(200.0, 100.0))
        );
    }
}
