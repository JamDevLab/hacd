//! A sensor value as a tray icon: shortens it to about three characters and draws it. Pure.

use serde::{Deserialize, Serialize};

pub const MAX_VALUES: usize = 3;

/// One extra tray icon that shows the state of an entity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrayValue {
    pub entity_id: String,
    /// Background, `#rrggbb`.
    pub color: String,
}

pub fn check(values: &[TrayValue]) -> Result<(), String> {
    if values.len() > MAX_VALUES {
        return Err(format!("at most {MAX_VALUES} values in the tray"));
    }
    for v in values {
        if !is_candidate(&v.entity_id) {
            return Err(format!("\"{}\" is not a sensor or number", v.entity_id));
        }
        if rgb(&v.color).is_none() {
            return Err(format!("\"{}\" is not a color", v.color));
        }
    }
    Ok(())
}

pub fn is_candidate(entity_id: &str) -> bool {
    entity_id
        .split_once('.')
        .is_some_and(|(d, id)| ["sensor", "number", "input_number"].contains(&d) && !id.is_empty())
}

fn rgb(color: &str) -> Option<[u8; 3]> {
    let hex = color.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let [_, r, g, b] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
    Some([r, g, b])
}

/// Three digits are the limit of a 16 px icon; the tooltip has the exact value. No number = `-`.
pub fn short(state: &str) -> String {
    let Some(v) = state.parse::<f64>().ok().filter(|v| v.is_finite()) else {
        return "-".into();
    };
    let one_decimal = |v: f64| {
        let text = format!("{v:.1}");
        text.strip_suffix(".0").map(String::from).unwrap_or(text)
    };
    let text = match v.abs() {
        a if a < 9.95 => one_decimal(v),
        a if a < 999.5 => format!("{v:.0}"),
        // Keeps the ".0", so 4000 differs from 4.
        a if a < 9_950.0 => format!("{:.1}", v / 1e3),
        a if a < 999_500.0 => format!("{:.0}k", v / 1e3),
        a if a < 1e9 => format!("{:.0}M", v / 1e6),
        _ => "-".into(),
    };
    if text == "-0" { "0".into() } else { text }
}

type Stroke = &'static [(f32, f32)];

/// Lines of a character in a 1x1 box, y down. Drawn instead of using a font, so the icon is sharp at every size.
fn strokes(c: char) -> &'static [Stroke] {
    match c {
        '0' => &[&[
            (0.2, 0.0),
            (0.8, 0.0),
            (1.0, 0.2),
            (1.0, 0.8),
            (0.8, 1.0),
            (0.2, 1.0),
            (0.0, 0.8),
            (0.0, 0.2),
            (0.2, 0.0),
        ]],
        '1' => &[&[(0.1, 0.25), (0.6, 0.0), (0.6, 1.0)]],
        '2' => &[&[
            (0.0, 0.2),
            (0.2, 0.0),
            (0.8, 0.0),
            (1.0, 0.2),
            (1.0, 0.4),
            (0.0, 1.0),
            (1.0, 1.0),
        ]],
        '3' => &[
            &[
                (0.0, 0.1),
                (0.2, 0.0),
                (0.8, 0.0),
                (1.0, 0.15),
                (1.0, 0.33),
                (0.8, 0.47),
                (0.4, 0.47),
            ],
            &[
                (0.8, 0.47),
                (1.0, 0.62),
                (1.0, 0.85),
                (0.8, 1.0),
                (0.2, 1.0),
                (0.0, 0.9),
            ],
        ],
        '4' => &[&[(0.75, 1.0), (0.75, 0.0), (0.0, 0.7), (1.0, 0.7)]],
        '5' => &[&[
            (1.0, 0.0),
            (0.05, 0.0),
            (0.05, 0.42),
            (0.8, 0.42),
            (1.0, 0.57),
            (1.0, 0.85),
            (0.8, 1.0),
            (0.2, 1.0),
            (0.0, 0.9),
        ]],
        '6' => &[&[
            (0.9, 0.0),
            (0.4, 0.0),
            (0.0, 0.35),
            (0.0, 0.8),
            (0.2, 1.0),
            (0.8, 1.0),
            (1.0, 0.8),
            (1.0, 0.6),
            (0.8, 0.43),
            (0.0, 0.43),
        ]],
        '7' => &[&[(0.0, 0.0), (1.0, 0.0), (0.35, 1.0)]],
        '8' => &[&[
            (0.2, 0.47),
            (0.0, 0.33),
            (0.0, 0.15),
            (0.2, 0.0),
            (0.8, 0.0),
            (1.0, 0.15),
            (1.0, 0.33),
            (0.8, 0.47),
            (0.2, 0.47),
            (0.0, 0.62),
            (0.0, 0.85),
            (0.2, 1.0),
            (0.8, 1.0),
            (1.0, 0.85),
            (1.0, 0.62),
            (0.8, 0.47),
        ]],
        '9' => &[&[
            (0.1, 1.0),
            (0.6, 1.0),
            (1.0, 0.65),
            (1.0, 0.2),
            (0.8, 0.0),
            (0.2, 0.0),
            (0.0, 0.2),
            (0.0, 0.4),
            (0.2, 0.57),
            (1.0, 0.57),
        ]],
        '.' => &[&[(0.0, 1.0), (0.0, 1.0)]],
        'k' => &[
            &[(0.0, 0.0), (0.0, 1.0)],
            &[(0.9, 0.35), (0.0, 0.72)],
            &[(0.4, 0.56), (1.0, 1.0)],
        ],
        'M' => &[&[(0.0, 1.0), (0.0, 0.0), (0.5, 0.6), (1.0, 0.0), (1.0, 1.0)]],
        _ => &[&[(0.0, 0.5), (1.0, 0.5)]],
    }
}

fn distance((px, py): (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 {
        0.0
    } else {
        (((px - a.0) * dx + (py - a.1) * dy) / len2).clamp(0.0, 1.0)
    };
    (px - a.0 - t * dx).hypot(py - a.1 - t * dy)
}

/// `size` x `size` RGBA pixels: `text` in black or white on a rounded tile.
pub fn render(text: &str, color: &str, size: u32) -> Vec<u8> {
    let tile = rgb(color).unwrap_or([0x03, 0x66, 0x9c]);
    let [r, g, b] = tile.map(f32::from);
    let ink = if 0.299 * r + 0.587 * g + 0.114 * b > 150.0 {
        0.0
    } else {
        255.0
    };
    let s = size as f32;
    let (line, height, gap) = (s * 0.105, s * 0.6, s * 0.18);
    let wide = text.chars().filter(|c| *c != '.').count() as f32;
    let gaps = gap * (text.chars().count().saturating_sub(1)) as f32;
    let width = ((s * 0.92 - line - gaps) / wide).clamp(s * 0.05, height * 0.6);
    let mut x = (s - width * wide - gaps) / 2.0;
    let y = (s - height) / 2.0;
    let mut lines = Vec::new();
    for c in text.chars() {
        let at = |p: (f32, f32)| (x + p.0 * width, y + p.1 * height);
        for stroke in strokes(c) {
            lines.extend(stroke.windows(2).map(|w| (at(w[0]), at(w[1]))));
        }
        x += gap + if c == '.' { 0.0 } else { width };
    }
    let radius = s * 0.18;
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for i in 0..size * size {
        let p = ((i % size) as f32 + 0.5, (i / size) as f32 + 0.5);
        let near = lines
            .iter()
            .map(|(a, b)| distance(p, *a, *b))
            .fold(f32::MAX, f32::min);
        let on = (line / 2.0 - near + 0.5).clamp(0.0, 1.0);
        let corner = |v: f32| (radius - v.min(s - v)).max(0.0);
        let inside = (radius - corner(p.0).hypot(corner(p.1)) + 0.5).clamp(0.0, 1.0);
        pixels.extend([r, g, b].map(|c| (c + (ink - c) * on).round() as u8));
        pixels.push((inside * 255.0).round() as u8);
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_to_what_fits_an_icon() {
        for (state, want) in [
            ("4.23", "4.2"),
            ("5.0", "5"),
            ("9.96", "10"),
            ("63.4", "63"),
            ("-3.27", "-3.3"),
            ("-0.01", "0"),
            ("421.7", "422"),
            ("999.7", "1.0"),
            ("4235", "4.2"),
            ("12800", "13k"),
            ("1500000", "2M"),
            ("unavailable", "-"),
            ("on", "-"),
            ("NaN", "-"),
        ] {
            assert_eq!(short(state), want, "{state}");
        }
    }

    #[test]
    fn check_takes_three_sensors_with_a_color() {
        let v = |id: &str, color: &str| TrayValue {
            entity_id: id.into(),
            color: color.into(),
        };
        let good = v("sensor.pv", "#03669c");
        assert!(check(&[good.clone(), good.clone(), good.clone()]).is_ok());
        assert!(check(&vec![good; 4]).is_err());
        assert!(check(&[v("light.a", "#03669c")]).is_err());
        assert!(check(&[v("sensor.", "#03669c")]).is_err());
        assert!(check(&[v("sensor.a", "blue")]).is_err());
        assert!(check(&[v("sensor.a", "#+3669c")]).is_err());
    }

    #[test]
    fn draws_every_size_with_readable_ink() {
        for size in [16, 20, 24, 32, 64] {
            let dark = render("4.2", "#03669c", size);
            assert_eq!(dark.len(), (size * size * 4) as usize);
            assert!(dark.chunks(4).any(|p| p[0] > 200), "white on dark, {size}");
            let light = render("4.2", "#ffd54f", size);
            assert!(
                light.chunks(4).any(|p| p[0] < 60 && p[3] == 255),
                "black on light, {size}"
            );
        }
    }

    /// `HACD_ICON_DIR=... cargo test tray_value -- --ignored` writes a sheet (binary PPM) to look at.
    #[test]
    #[ignore]
    fn writes_a_sample_sheet() {
        let texts = [
            "63", "4.2", "422", "13k", "-3.3", "-", "0", "1", "589", "76",
        ];
        let (cell, sizes) = (40u32, [16u32, 24, 32]);
        let (w, h) = (cell * texts.len() as u32, cell * sizes.len() as u32);
        let mut sheet = vec![40u8; (w * h * 3) as usize];
        for (row, size) in sizes.into_iter().enumerate() {
            for (col, text) in texts.iter().enumerate() {
                let color = ["#03669c", "#b3261e", "#ffd54f"][col % 3];
                for (i, p) in render(text, color, size).chunks(4).enumerate() {
                    let x = col as u32 * cell + 4 + i as u32 % size;
                    let y = row as u32 * cell + 4 + i as u32 / size;
                    if p[3] > 127 {
                        let at = ((y * w + x) * 3) as usize;
                        sheet[at..at + 3].copy_from_slice(&p[..3]);
                    }
                }
            }
        }
        let dir = std::env::var("HACD_ICON_DIR").expect("HACD_ICON_DIR");
        let mut file = format!("P6 {w} {h} 255\n").into_bytes();
        file.extend(sheet);
        std::fs::write(std::path::Path::new(&dir).join("tray.ppm"), file).unwrap();
    }
}
