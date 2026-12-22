//! Colours of the web UI (`src/lib/theme.css`, `cardColors` in `cards.ts`), light and dark by system theme.

use crate::protocol::Card;
use eframe::egui::{self, Color32};

pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub err: Color32,
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

const LIGHT: Palette = Palette {
    bg: hex(0xf3f5f7),
    surface: hex(0xffffff),
    text: hex(0x1c1f24),
    muted: hex(0x566070),
    border: hex(0xd0d6de),
    accent: hex(0x0a6fa8),
    on_accent: hex(0xffffff),
    ok: hex(0x17702f),
    warn: hex(0x8a5a00),
    err: hex(0xb3261e),
};

const DARK: Palette = Palette {
    bg: hex(0x1b1d21),
    surface: hex(0x26292e),
    text: hex(0xe8eaed),
    muted: hex(0xa0a7b0),
    border: hex(0x3c4048),
    accent: hex(0x4fc3f7),
    on_accent: hex(0x0b1620),
    ok: hex(0x6fcf8a),
    warn: hex(0xf2c260),
    err: hex(0xf28b82),
};

pub fn palette(ctx: &egui::Context) -> &'static Palette {
    match ctx.theme() {
        egui::Theme::Light => &LIGHT,
        egui::Theme::Dark => &DARK,
    }
}

/// Fill, text and second-line colour of a card.
pub fn card_colors(p: &Palette, card: &Card) -> (Color32, Color32, Color32) {
    if card.warn {
        return (p.err, p.bg, p.bg);
    }
    if !card.on {
        return (p.surface, p.text, p.muted);
    }
    let (fill, text) = match card.color.as_str() {
        "red" => (hex(0xe5484d), Color32::WHITE),
        "orange" => (hex(0xf76b15), Color32::WHITE),
        "yellow" => (hex(0xffc53d), hex(0x1a1a1a)),
        "green" => (hex(0x30a46c), Color32::WHITE),
        "teal" => (hex(0x12a594), Color32::WHITE),
        "blue" => (hex(0x3e63dd), Color32::WHITE),
        "purple" => (hex(0x8e4ec6), Color32::WHITE),
        "pink" => (hex(0xd6409f), Color32::WHITE),
        _ => (p.accent, p.on_accent),
    };
    (fill, text, text)
}
