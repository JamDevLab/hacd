//! The last notifications under the grid, one line each; the full text shows on hover.

use crate::GAP;
use crate::protocol::{Note, State};
use crate::theme::Palette;
use eframe::egui::{self, FontId, Sense, vec2};

const LINE: f32 = 20.0;

/// Height of the block with the gap above it; nothing without notifications.
pub fn height(state: &State) -> f32 {
    match state.notifications.len() {
        0 => 0.0,
        n => GAP + (n + 1) as f32 * LINE,
    }
}

pub fn draw(ui: &mut egui::Ui, state: &State, p: &Palette) {
    let width = ui.available_width();
    ui.spacing_mut().item_spacing.y = 0.0;
    let (area, _) = ui.allocate_exact_size(vec2(width, LINE), Sense::hover());
    let font = FontId::proportional(12.0);
    let left = egui::Align2::LEFT_TOP;
    ui.painter()
        .text(area.min, left, &state.notifications_label, font, p.muted);
    for note in &state.notifications {
        let (area, row) = ui.allocate_exact_size(vec2(width, LINE), Sense::hover());
        row.widget_info(|| {
            let text = format!("{}: {}", note.title, note.message);
            egui::WidgetInfo::labeled(egui::Role::Label, true, text)
        });
        let galley = ui.painter().layout_job(job(note, width, p));
        ui.painter().galley(area.min, galley, p.text);
        row.on_hover_text(format!("{}\n{}", note.title, note.message));
    }
}

fn job(note: &Note, width: f32, p: &Palette) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob {
        break_on_newline: false,
        wrap: egui::text::TextWrapping::truncate_at_width(width),
        ..Default::default()
    };
    let format = |color| egui::TextFormat::simple(FontId::proportional(13.0), color);
    job.append(&note.title, 0.0, format(p.text));
    let message = note.message.split_whitespace().collect::<Vec<_>>();
    job.append(&message.join(" "), 8.0, format(p.muted));
    job
}
