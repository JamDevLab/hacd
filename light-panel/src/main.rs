//! Light quick panel: reads panel state as JSON lines on stdin, shows a card grid,
//! prints `{"toggle": id}` on stdout when a card is clicked. `--demo` shows sample cards.
// No console window on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod icons;
mod layout;
mod protocol;

use eframe::egui;
use protocol::{Card, Event, State};
use std::io::{BufRead, Write};
use std::sync::mpsc::{Receiver, channel};

const WIDTH: f32 = 340.0;
const HEIGHT: f32 = 400.0;
/// Height of one grid row (the web panel uses 76 px).
const ROW: f32 = 76.0;
const ICON_FONT: &str = "mdi";

/// Value of `--flag N` (logical pixels).
fn arg(flag: &str) -> Option<f32> {
    let mut args = std::env::args();
    args.by_ref().find(|a| a == flag)?;
    args.next()?.parse().ok()
}

struct Panel {
    state: State,
    rx: Receiver<State>,
    seen_focus: bool,
}

impl eframe::App for Panel {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        // Polls the pipe; only runs while the panel is open.
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
        while let Ok(s) = self.rx.try_recv() {
            self.state = s;
        }
        // Closes like the web panel: Escape or focus loss (not before it had focus once).
        let focused = ctx.input(|i| i.focused);
        self.seen_focus |= focused;
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) || (self.seen_focus && !focused) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            let cols = protocol::columns(&self.state);
            let gap = ui.spacing().item_spacing.x;
            let side = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
            let sizes: Vec<_> = self.state.cards.iter().map(|c| (c.w, c.h)).collect();
            let placed = layout::place(cols, &sizes);
            let total = egui::vec2(
                ui.available_width(),
                layout::rows(&placed) as f32 * (ROW + gap),
            );
            egui::ScrollArea::vertical().show(ui, |ui| {
                let (area, _) = ui.allocate_exact_size(total, egui::Sense::hover());
                for (card, &(c, r, w, h)) in self.state.cards.iter().zip(&placed) {
                    if card.spacer {
                        continue;
                    }
                    let min =
                        area.min + egui::vec2(c as f32 * (side + gap), r as f32 * (ROW + gap));
                    let size = egui::vec2(
                        w as f32 * side + (w - 1) as f32 * gap,
                        h as f32 * ROW + (h - 1) as f32 * gap,
                    );
                    if let Some(event) = tile(ui, card, egui::Rect::from_min_size(min, size)) {
                        send(&event);
                    }
                }
            });
        });
    }
}

/// Fill and text colour of a card, like the web panel's `cardColors`.
fn colors(ui: &egui::Ui, card: &Card) -> (egui::Color32, egui::Color32) {
    let rgb = |r, g, b| egui::Color32::from_rgb(r, g, b);
    let white = egui::Color32::WHITE;
    let custom = match card.color.as_str() {
        "red" => Some((rgb(0xe5, 0x48, 0x4d), white)),
        "orange" => Some((rgb(0xf7, 0x6b, 0x15), white)),
        "yellow" => Some((rgb(0xff, 0xc5, 0x3d), rgb(0x1a, 0x1a, 0x1a))),
        "green" => Some((rgb(0x30, 0xa4, 0x6c), white)),
        "teal" => Some((rgb(0x12, 0xa5, 0x94), white)),
        "blue" => Some((rgb(0x3e, 0x63, 0xdd), white)),
        "purple" => Some((rgb(0x8e, 0x4e, 0xc6), white)),
        "pink" => Some((rgb(0xd6, 0x40, 0x9f), white)),
        _ => None,
    };
    match (card.on, custom) {
        (true, Some(c)) => c,
        (true, None) => (rgb(0xf5, 0xc2, 0x42), egui::Color32::BLACK),
        (false, _) => (
            ui.visuals().widgets.inactive.bg_fill,
            ui.visuals().text_color(),
        ),
    }
}

/// Draws one card in `rect`; returns the event of a click or of its control.
fn tile(ui: &mut egui::Ui, card: &Card, rect: egui::Rect) -> Option<Event> {
    let (fill, text) = colors(ui, card);
    let action = |name: &str, value| Event::Action {
        id: card.id.clone(),
        name: name.into(),
        value,
    };
    let mut event = None;
    // The body is the click target; the control sits on top so its clicks do not toggle.
    let body = ui.put(rect, egui::Button::new("").fill(fill));
    let paint = ui.painter().with_clip_rect(rect.shrink(2.0));
    let at = rect.min + egui::vec2(10.0, 8.0);
    let mut y = 0.0;
    if let Some(glyph) = card.glyph {
        let font = egui::FontId::new(22.0, egui::FontFamily::Name(ICON_FONT.into()));
        paint.text(at, egui::Align2::LEFT_TOP, glyph, font, text);
        y = 26.0;
    }
    let title = egui::FontId::proportional(14.0);
    paint.text(
        at + egui::vec2(0.0, y),
        egui::Align2::LEFT_TOP,
        &card.title,
        title,
        text,
    );
    let small = egui::FontId::proportional(11.5);
    paint.text(
        at + egui::vec2(0.0, y + 17.0),
        egui::Align2::LEFT_TOP,
        &card.state,
        small,
        text.gamma_multiply(0.75),
    );
    if body.clicked() {
        event = Some(action("toggle", None));
    }
    if let Some(c) = &card.control {
        let strip = egui::Rect::from_min_max(
            egui::pos2(rect.min.x + 6.0, rect.max.y - 26.0),
            egui::pos2(rect.max.x - 6.0, rect.max.y - 4.0),
        );
        let mut value = c.value;
        let changed = ui
            .scope_builder(egui::UiBuilder::new().max_rect(strip), |ui| {
                if c.stepper {
                    stepper(ui, c, &mut value, text)
                } else {
                    let r = ui.add_sized(
                        strip.size(),
                        egui::Slider::new(&mut value, c.min..=c.max).show_value(false),
                    );
                    r.drag_stopped() || (r.changed() && !r.dragged())
                }
            })
            .inner;
        if changed {
            event = Some(action(&c.action, Some(value)));
        }
    }
    event
}

fn stepper(ui: &mut egui::Ui, c: &protocol::Control, value: &mut f64, text: egui::Color32) -> bool {
    ui.horizontal(|ui| {
        let minus = ui.small_button("−").clicked();
        ui.label(egui::RichText::new(format!("{value:.1}°")).color(text));
        let plus = ui.small_button("+").clicked();
        if minus {
            *value = (*value - c.step).max(c.min);
        }
        if plus {
            *value = (*value + c.step).min(c.max);
        }
        minus || plus
    })
    .inner
}

/// The icon font is its own family, so normal text never falls back into it.
fn install_icon_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        ICON_FONT.into(),
        std::sync::Arc::new(egui::FontData::from_static(icons::FONT)),
    );
    fonts.families.insert(
        egui::FontFamily::Name(ICON_FONT.into()),
        vec![ICON_FONT.into()],
    );
    ctx.set_fonts(fonts);
}

fn send(event: &Event) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", protocol::encode(event));
    let _ = out.flush();
}

fn demo() -> State {
    protocol::parse(
        r#"{"columns":3,"cards":[
            {"id":"c1","title":"Desk lamp","icon":"lightbulb-outline","state":"on","on":true,"w":2,"color":"blue",
             "control":{"stepper":false,"action":"brightness","value":60,"min":1,"max":100,"step":1}},
            {"id":"c2","title":"Fan","icon":"fan","state":"off"},
            {"id":"c3","title":"Heating","icon":"thermostat","state":"heat","on":true,"h":2,
             "control":{"stepper":true,"action":"temperature","value":21,"min":5,"max":30,"step":0.5}},
            {"id":"c4","spacer":true,"title":""},
            {"id":"c5","title":"Office","icon":"thermometer","state":"21.5 °C"}]}"#,
    )
    .expect("demo state is valid")
}

fn main() -> eframe::Result {
    let (tx, rx) = channel();
    let is_demo = std::env::args().any(|a| a == "--demo");
    if !is_demo {
        // Ends when the main app closes the pipe; bad lines are skipped, not fatal.
        std::thread::spawn(move || {
            for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                if let Ok(s) = protocol::parse(&line) {
                    let _ = tx.send(s);
                }
            }
        });
    }
    let panel = Panel {
        state: if is_demo {
            demo()
        } else {
            State {
                columns: 3,
                cards: Vec::new(),
            }
        },
        rx,
        seen_focus: false,
    };
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([WIDTH, HEIGHT])
        .with_decorations(false)
        .with_always_on_top();
    if let (Some(x), Some(y)) = (arg("--x"), arg("--y")) {
        viewport = viewport.with_position([x, y]);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "HA Companion Desktop",
        options,
        Box::new(|cc| {
            install_icon_font(&cc.egui_ctx);
            Ok(Box::new(panel))
        }),
    )
}
