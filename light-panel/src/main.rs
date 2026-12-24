//! Light quick panel: reads panel state as JSON lines on stdin, shows a card grid, prints what
//! the user did as JSON lines on stdout. `--demo` shows sample cards (`--light`: light theme).
// No console window on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod camera;
mod chart;
mod content;
mod detail;
mod fonts;
mod icons;
mod input;
mod layout;
mod map;
mod notes;
mod protocol;
mod theme;
mod tile;
mod window;

use content::Contents;
use detail::Detail;
use eframe::egui::{self, vec2};
use input::Message;
use map::Map;
use protocol::{Event, State};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::Write;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use theme::Palette;
use tile::{Input, Local};
use window::{Place, Window};

/// Height of one grid row (the web panel uses 76 px).
const ROW: f32 = 76.0;
const GAP: f32 = 8.0;
const MARGIN: f32 = 12.0;
const HEADER: f32 = 34.0;
/// Without a new value from HA the chosen one is dropped after this time.
const HOLD: Duration = Duration::from_secs(4);

fn flag(name: &str) -> bool {
    std::env::args().any(|a| a == name)
}

/// `--place JSON`
fn place_arg() -> Place {
    let json = std::env::args().skip_while(|a| a != "--place").nth(1);
    json.and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default()
}

fn grid_height(rows: usize) -> f32 {
    rows as f32 * (ROW + GAP) - if rows > 0 { GAP } else { 0.0 }
}

/// Window height for all cards and notifications.
fn window_height(state: &State) -> f32 {
    let rows = layout::rows(&place(state)).max(1);
    2.0 * MARGIN + HEADER + GAP + grid_height(rows) + notes::height(state)
}

fn place(state: &State) -> Vec<(usize, usize, usize, usize)> {
    let sizes: Vec<_> = state.cards.iter().map(|c| (c.w, c.h)).collect();
    layout::place(protocol::columns(state), &sizes)
}

struct Panel {
    state: State,
    /// `None` in the demo.
    rx: Option<Receiver<Message>>,
    /// Hide instead of exit, and wait for `show`.
    keep: bool,
    shown: bool,
    seen_focus: bool,
    /// Per card id: what the user did, and when. Dropped when the card changes or after `HOLD`.
    local: HashMap<String, (Local, Instant)>,
    detail: Option<Detail>,
    contents: Contents,
    /// While the map of a person is open.
    map: Option<Map>,
    window: Window,
}

impl Panel {
    fn take(&mut self, new: State) {
        for card in &new.cards {
            if !self.state.cards.contains(card) {
                self.local.remove(&card.id);
                if let Some(d) = self.detail.as_mut().filter(|d| d.card == card.id) {
                    d.card_changed();
                }
            }
        }
        self.state = new;
        self.window.grid = window_height(&self.state);
    }

    fn show(&mut self, ctx: &egui::Context, place: Place) {
        self.window = Window::new(place, window_height(&self.state));
        self.window.show(ctx);
        (self.shown, self.seen_focus) = (true, false);
        ctx.request_repaint();
    }

    fn hide(&mut self, ctx: &egui::Context) {
        if let Some(size) = self.window.new_size(true) {
            send(&Event::Size(size));
        }
        if !self.keep {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        (self.detail, self.map) = (None, None);
        self.window.shrink(ctx);
        self.local.clear();
        self.shown = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        send(&Event::Hidden);
    }

    fn header(&self, ui: &mut egui::Ui, p: &Palette) {
        let (area, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), HEADER), egui::Sense::hover());
        let paint = ui.painter();
        let title = fonts::strong(15.0);
        let left = egui::Align2::LEFT_TOP;
        paint.text(area.min, left, "HA Companion Desktop", title, p.text);
        let dot = match self.state.status.as_str() {
            "ok" => p.ok,
            "pending" => p.warn,
            "error" => p.err,
            _ => p.muted,
        };
        paint.circle_filled(area.min + vec2(4.0, 26.0), 3.5, dot);
        let small = egui::FontId::proportional(12.0);
        let at = area.min + vec2(13.0, 19.0);
        let mut buttons = vec![("cog", &self.state.settings_label, Event::Settings)];
        if !self.state.dashboard_label.is_empty() {
            let label = &self.state.dashboard_label;
            buttons.push(("view-dashboard", label, Event::Dashboard));
        }
        let taken = buttons.len() as f32 * 36.0 + 4.0;
        let clip = egui::Rect::from_min_max(area.min, area.max - vec2(taken, 0.0));
        paint
            .with_clip_rect(clip)
            .text(at, left, &self.state.status_text, small, p.muted);
        // From the right edge to the left.
        for (i, (icon, label, event)) in buttons.iter().enumerate() {
            let at = egui::pos2(area.max.x - 30.0 - i as f32 * 36.0, area.min.y);
            let place = egui::Rect::from_min_size(at, vec2(30.0, 30.0));
            let glyph = icons::glyph(icon).unwrap_or('…');
            let glyph = egui::RichText::new(glyph).font(fonts::icon(18.0));
            let button = ui.put(place, egui::Button::new(glyph));
            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, *label));
            if button.on_hover_text(*label).clicked() {
                send(event);
            }
        }
    }

    fn grid(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let cols = protocol::columns(&self.state) as f32;
        let side = (ui.available_width() - GAP * (cols - 1.0)) / cols;
        let placed = place(&self.state);
        let total = vec2(ui.available_width(), grid_height(layout::rows(&placed)));
        let (area, _) = ui.allocate_exact_size(total, egui::Sense::hover());
        for (card, &(c, r, w, h)) in self.state.cards.iter().zip(&placed) {
            if card.spacer {
                continue;
            }
            let (c, r, w, h) = (c as f32, r as f32, w as f32, h as f32);
            let min = area.min + vec2(c * (side + GAP), r * (ROW + GAP));
            let size = vec2(w * (side + GAP) - GAP, h * (ROW + GAP) - GAP);
            let rect = egui::Rect::from_min_size(min, size);
            self.contents.want(card, false);
            let known = self.local.get(&card.id).filter(|(_, t)| t.elapsed() < HOLD);
            let local = known.map(|(l, _)| *l).unwrap_or_default();
            let Some(input) = tile::draw(ui, card, local, &self.contents, p, rect) else {
                continue;
            };
            let (keep, action) = match input {
                Input::Ask => (
                    Local {
                        asking: true,
                        ..local
                    },
                    None,
                ),
                Input::Detail => {
                    // Before the window grows: a size just dragged would be lost.
                    if let Some(size) = self.window.new_size(true) {
                        send(&Event::Size(size));
                    }
                    self.detail = Some(Detail::new(card.id.clone()));
                    // Else the view waits for the next poll or mouse move.
                    ui.ctx().request_repaint();
                    continue;
                }
                Input::Run(name) => (Local::default(), Some((name, Value::Null))),
                Input::Drag(_, v) => (
                    Local {
                        value: Some(v),
                        ..local
                    },
                    None,
                ),
                Input::Set(name, v) => (
                    Local {
                        value: Some(v),
                        ..local
                    },
                    Some((name, json!(v))),
                ),
            };
            self.local.insert(card.id.clone(), (keep, Instant::now()));
            if let Some((name, value)) = action {
                let id = card.id.clone();
                send(&Event::Action { id, name, value });
            }
        }
    }

    /// False: no detail view is open (or its card is gone), show the grid.
    fn show_detail(&mut self, ui: &mut egui::Ui, p: &Palette) -> bool {
        let Some(detail) = &mut self.detail else {
            return false;
        };
        let card = self.state.cards.iter().find(|c| c.id == detail.card);
        let Some(card) = card.filter(|c| c.opens() || !c.detail.is_empty()) else {
            self.detail = None;
            return false;
        };
        self.contents.want(card, card.is_live());
        let picture = self.contents.picture(&card.id);
        if card.is_camera() {
            if camera::show(ui, card, &self.state, picture, &mut self.window, p) {
                self.detail = None;
                ui.ctx().request_repaint();
            }
            return true;
        }
        let back = detail::title(ui, card, &self.state.back_label, p);
        let (sent, height) = if card.graph {
            chart::show(ui, self.contents.history(&card.id), &card.unit, p);
            (None, chart::HEIGHT)
        } else if let Some(at) = card.map.as_ref().filter(|_| card.opens()) {
            let map = self.map.get_or_insert_with(Map::new);
            map.show(ui, card, at, picture, p);
            (None, map::HEIGHT)
        } else {
            let shown = egui::ScrollArea::vertical().show(ui, |ui| {
                if let Some(picture) = picture {
                    detail::picture(ui, picture, if card.popup { 220.0 } else { 150.0 });
                }
                detail.show(ui, card, p)
            });
            (shown.inner, shown.content_size.y)
        };
        let height = detail::window_height(height);
        self.window.fit(ui.ctx(), Some(height));
        if let Some((name, value)) = sent {
            let id = card.id.clone();
            send(&Event::Action { id, name, value });
        }
        if back {
            self.detail = None;
            ui.ctx().request_repaint();
        }
        true
    }
}

impl eframe::App for Panel {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let messages: Vec<_> = self.rx.iter().flat_map(Receiver::try_iter).collect();
        let mut just_shown = false;
        for message in messages {
            match message {
                Message::State(s) => self.take(*s),
                Message::Picture(id, i) => self.contents.picture_came(ctx, &id, i),
                Message::History(id, h) => self.contents.history_came(&id, h),
                Message::Tiles(zoom, tiles) => {
                    if let Some(map) = &mut self.map {
                        map.tiles_came(ctx, zoom, tiles);
                    }
                }
                Message::Show(place) => {
                    self.show(ctx, place);
                    just_shown = true;
                }
                Message::Hide if self.shown => self.hide(ctx),
                Message::Hide => {}
            }
        }
        // Then focus and keys are still those of the last shown frame.
        if !self.shown || just_shown {
            return;
        }
        // For pictures that are due and chosen values that expire.
        ctx.request_repaint_after(Duration::from_millis(250));
        if let Some(size) = self.window.new_size(false) {
            send(&Event::Size(size));
        }
        // Closes like the web panel: Escape or focus loss (not before it had focus once).
        let focused = ctx.input(|i| i.focused);
        self.seen_focus |= focused;
        // Escape leaves the full screen first, then the detail view.
        let mut escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if escape && self.window.full {
            self.window.set_full(ctx, false);
            escape = false;
        }
        escape = escape && self.detail.take().is_none();
        if escape || (self.seen_focus && !focused) {
            self.hide(ctx);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let p = theme::palette(ui.ctx());
        input::BIG.store(self.window.is_big(), Ordering::Relaxed);
        self.window.edges(ui.ctx());
        // Tooltips cannot leave the window.
        let tooltip = ui.ctx().content_rect().width() - 40.0;
        if ui.spacing().tooltip_width != tooltip {
            ui.ctx()
                .all_styles_mut(|s| s.spacing.tooltip_width = tooltip);
        }
        let frame = egui::Frame::new()
            .fill(p.bg)
            .stroke(egui::Stroke::new(1.0, p.border))
            .inner_margin(MARGIN - 1.0);
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(GAP, GAP);
            if self.show_detail(ui, p) {
                return;
            }
            self.map = None;
            self.window.fit(ui.ctx(), None);
            self.header(ui, p);
            if self.state.cards.is_empty() {
                ui.label(egui::RichText::new(&self.state.empty).color(p.muted));
            }
            // Only the cards scroll, the notifications stay in view.
            let cards = ui.available_height() - notes::height(&self.state);
            egui::ScrollArea::vertical()
                .max_height(cards)
                .auto_shrink(false)
                .show(ui, |ui| self.grid(ui, p));
            if !self.state.notifications.is_empty() {
                notes::draw(ui, &self.state, p);
            }
        });
    }
}

fn send(event: &Event) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", protocol::encode(event));
    let _ = out.flush();
}

fn main() -> eframe::Result {
    let (state, rx) = if flag("--demo") {
        let demo = protocol::parse(include_str!("demo.json"));
        (demo.expect("demo state is valid"), None)
    } else {
        let Some((state, rx)) = input::read() else {
            return Ok(());
        };
        (state, Some(rx))
    };
    let window = Window::new(place_arg(), window_height(&state));
    let viewport = window.viewport();
    // shortcut: Wayland windows cannot be hidden, they start again each time.
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
    let panel = Panel {
        state,
        rx,
        keep: flag("--keep") && !wayland,
        shown: true,
        seen_focus: false,
        local: HashMap::new(),
        detail: None,
        contents: Contents::default(),
        map: None,
        window,
    };
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "HA Companion Desktop",
        options,
        Box::new(|cc| {
            fonts::install(&cc.egui_ctx);
            input::wake(&cc.egui_ctx);
            // Else the system decides; for screenshots.
            if flag("--light") {
                cc.egui_ctx.set_theme(egui::Theme::Light);
            }
            Ok(Box::new(panel))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo() -> State {
        protocol::parse(include_str!("demo.json")).unwrap()
    }

    #[test]
    fn height_follows_the_rows() {
        let mut s = demo();
        let full = window_height(&s);
        s.cards.pop();
        s.cards.pop();
        s.cards.pop();
        assert_eq!(full - window_height(&s), ROW + GAP);
        let before = window_height(&s);
        s.notifications.pop();
        assert!(window_height(&s) < before);
        s.cards.clear();
        assert!(window_height(&s) > ROW);
    }

    #[test]
    fn chosen_value_is_kept_until_the_card_changes() {
        let mut p = Panel {
            state: demo(),
            rx: None,
            keep: false,
            shown: true,
            seen_focus: false,
            local: HashMap::new(),
            detail: None,
            contents: Contents::default(),
            map: None,
            window: Window::new(Place::default(), 300.0),
        };
        let chosen = Local {
            value: Some(80.0),
            asking: false,
        };
        p.local.insert("c1".into(), (chosen, Instant::now()));
        let mut next = demo();
        next.cards[1].on = true;
        p.take(next.clone());
        assert!(p.local.contains_key("c1"));
        next.cards[0].state = "an · 80 %".into();
        p.take(next);
        assert!(!p.local.contains_key("c1"));
    }
}
