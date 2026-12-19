//! Light quick panel: reads panel state as JSON lines on stdin, shows a card grid,
//! prints `{"toggle": id}` on stdout when a card is clicked. `--demo` shows sample cards.
// No console window on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod protocol;

use eframe::egui;
use protocol::{Card, Event, State};
use std::io::{BufRead, Write};
use std::sync::mpsc::{Receiver, channel};

const WIDTH: f32 = 340.0;
const HEIGHT: f32 = 400.0;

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
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for card in &self.state.cards {
                        if card.spacer {
                            ui.allocate_space(egui::vec2(side, side * 0.8));
                        } else if tile(ui, card, side).clicked() {
                            send(&Event::Toggle(card.id.clone()));
                        }
                    }
                });
            });
        });
    }
}

fn tile(ui: &mut egui::Ui, card: &Card, side: f32) -> egui::Response {
    let fill = if card.on {
        egui::Color32::from_rgb(0xf5, 0xc2, 0x42)
    } else {
        ui.visuals().widgets.inactive.bg_fill
    };
    let text = if card.on {
        egui::Color32::BLACK
    } else {
        ui.visuals().text_color()
    };
    let label = format!("{}\n{}", card.title, card.state);
    ui.add_sized(
        [side, side * 0.8],
        egui::Button::new(egui::RichText::new(label).color(text))
            .fill(fill)
            .wrap(),
    )
}

fn send(event: &Event) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", protocol::encode(event));
    let _ = out.flush();
}

fn demo() -> State {
    protocol::parse(
        r#"{"columns":3,"cards":[
            {"id":"light.desk","title":"Desk lamp","state":"on","on":true},
            {"id":"switch.fan","title":"Fan","state":"off"},
            {"id":"sensor.temp","title":"Office","state":"21.5 °C"}]}"#,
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
        Box::new(|_| Ok(Box::new(panel))),
    )
}
