//! Text font (the system's if found, else egui's own, which is very thin) and the icon font.

use crate::icons;
use eframe::egui::{self, FontData, FontFamily, FontId};
use egui::epaint::text::VariationCoords;
use std::path::PathBuf;
use std::sync::Arc;

const ICONS: &str = "mdi";
const STRONG: &str = "strong";

pub fn icon(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(ICONS.into()))
}

/// Semibold, for names and headings like in the web panel.
pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(STRONG.into()))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    // The icon font is its own family, so normal text never falls back into it.
    let data = FontData::from_static(icons::FONT);
    fonts.font_data.insert(ICONS.into(), Arc::new(data));
    fonts
        .families
        .insert(FontFamily::Name(ICONS.into()), vec![ICONS.into()]);
    let mut normal = fonts.families[&FontFamily::Proportional].clone();
    let mut strong = normal.clone();
    if let Some((regular, semibold)) = system_fonts() {
        for (name, bytes, weight, family) in [
            ("system", regular, 400.0, &mut normal),
            ("system-strong", semibold, 600.0, &mut strong),
        ] {
            let data = Arc::new(text_font(bytes, weight));
            fonts.font_data.insert(name.into(), data);
            family.insert(0, name.into());
        }
    }
    fonts.families.insert(FontFamily::Proportional, normal);
    fonts
        .families
        .insert(FontFamily::Name(STRONG.into()), strong);
    ctx.set_fonts(fonts);
}

fn text_font(bytes: &'static [u8], weight: f32) -> FontData {
    let mut data = FontData::from_static(bytes);
    // Hinting is made for ClearType; with plain grey smoothing it looks jagged at these sizes.
    data.tweak.hinting = Some(false);
    // Only variable fonts have these axes. Small optical size: sturdier shapes, made for this size.
    data.tweak.coords = VariationCoords::new([(b"wght", weight), (b"opsz", 12.0)]);
    data
}

/// Normal and semibold of the first font found: Windows 11, Windows 10, then what Ubuntu, Fedora
/// and Debian install. A variable font is both. They stay in memory as long as the panel runs.
fn system_fonts() -> Option<(&'static [u8], &'static [u8])> {
    let windows = std::env::var_os("WINDIR").map(|dir| PathBuf::from(dir).join("Fonts"));
    let linux = PathBuf::from("/usr/share/fonts");
    let windows = windows.iter().flat_map(|dir| {
        [
            ("SegUIVar.ttf", "SegUIVar.ttf"),
            ("segoeui.ttf", "seguisb.ttf"),
        ]
        .map(|(a, b)| (dir.join(a), dir.join(b)))
    });
    let linux = [
        (
            "truetype/ubuntu/UbuntuSans[wdth,wght].ttf",
            "truetype/ubuntu/UbuntuSans[wdth,wght].ttf",
        ),
        (
            "truetype/ubuntu/Ubuntu[wdth,wght].ttf",
            "truetype/ubuntu/Ubuntu[wdth,wght].ttf",
        ),
        (
            "truetype/ubuntu/Ubuntu-R.ttf",
            "truetype/ubuntu/Ubuntu-M.ttf",
        ),
        (
            "google-noto-vf/NotoSans[wght].ttf",
            "google-noto-vf/NotoSans[wght].ttf",
        ),
        (
            "truetype/noto/NotoSans-Regular.ttf",
            "truetype/noto/NotoSans-Bold.ttf",
        ),
        (
            "truetype/dejavu/DejaVuSans.ttf",
            "truetype/dejavu/DejaVuSans-Bold.ttf",
        ),
    ]
    .map(|(a, b)| (linux.join(a), linux.join(b)));
    windows.chain(linux).find_map(|(regular, semibold)| {
        let read = |path| Some(&*std::fs::read(path).ok()?.leak());
        let normal: &'static [u8] = read(&regular)?;
        let strong = (semibold != regular).then(|| read(&semibold)).flatten();
        Some((normal, strong.unwrap_or(normal)))
    })
}
