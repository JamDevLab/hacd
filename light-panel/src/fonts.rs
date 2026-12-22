//! Text font (Segoe UI where Windows has it, else egui's own) and the icon font.

use crate::icons;
use eframe::egui::{self, FontData, FontFamily};
use std::sync::Arc;

const ICONS: &str = "mdi";

pub fn icon(size: f32) -> egui::FontId {
    egui::FontId::new(size, FontFamily::Name(ICONS.into()))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    // The icon font is its own family, so normal text never falls back into it.
    let data = FontData::from_static(icons::FONT);
    fonts.font_data.insert(ICONS.into(), Arc::new(data));
    fonts
        .families
        .insert(FontFamily::Name(ICONS.into()), vec![ICONS.into()]);
    let segoe = std::env::var_os("WINDIR")
        .and_then(|dir| std::fs::read(std::path::Path::new(&dir).join("Fonts/segoeui.ttf")).ok());
    if let Some(bytes) = segoe {
        let data = FontData::from_owned(bytes);
        fonts.font_data.insert("segoe".into(), Arc::new(data));
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            family.insert(0, "segoe".into());
        }
    }
    ctx.set_fonts(fonts);
}
