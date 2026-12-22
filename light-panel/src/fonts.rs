//! Text font (the system's if found, else egui's own, which is very thin) and the icon font.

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
    if let Some(bytes) = system_font() {
        let mut data = FontData::from_owned(bytes);
        // Hinting is made for ClearType; with plain grey smoothing it looks jagged at these sizes.
        data.tweak.hinting = Some(false);
        fonts.font_data.insert("system".into(), Arc::new(data));
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            family.insert(0, "system".into());
        }
    }
    ctx.set_fonts(fonts);
}

/// The first font found: Windows, then what Ubuntu, Fedora and Debian install.
fn system_font() -> Option<Vec<u8>> {
    let windows =
        std::env::var_os("WINDIR").map(|dir| std::path::Path::new(&dir).join("Fonts/segoeui.ttf"));
    let linux = [
        "truetype/ubuntu/UbuntuSans[wdth,wght].ttf",
        "truetype/ubuntu/Ubuntu[wdth,wght].ttf",
        "truetype/ubuntu/Ubuntu-R.ttf",
        "google-noto-vf/NotoSans[wght].ttf",
        "truetype/noto/NotoSans-Regular.ttf",
        "truetype/dejavu/DejaVuSans.ttf",
    ]
    .map(|f| std::path::Path::new("/usr/share/fonts").join(f));
    windows
        .into_iter()
        .chain(linux)
        .find_map(|path| std::fs::read(path).ok())
}
