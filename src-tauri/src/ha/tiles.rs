//! Slippy-map math for the person card map (Web Mercator, 256 px tiles).

use std::f64::consts::PI;
use std::ops::RangeInclusive;

pub const TILE_PX: f64 = 256.0;
/// Zooms the mini map accepts; the UI only needs street-level views.
pub const ZOOMS: RangeInclusive<u8> = 3..=17;
/// Highest latitude Web Mercator can show.
const MAX_LAT: f64 = 85.0511;

/// A point as fractions of the whole world map (0..1 from the top left); the UI multiplies by
/// `256 * 2^zoom` to get pixels at any zoom. `None` for bad input.
pub fn world(lat: f64, lon: f64) -> Option<(f64, f64)> {
    if !lat.is_finite() || !lon.is_finite() || lon.abs() > 180.0 {
        return None;
    }
    let lat = lat.clamp(-MAX_LAT, MAX_LAT).to_radians();
    Some(((lon + 180.0) / 360.0, (1.0 - lat.tan().asinh() / PI) / 2.0))
}

/// A tile that exists at this zoom, ready to fetch.
pub fn tile(zoom: u8, x: u32, y: u32) -> Option<(u8, u32, u32)> {
    let size = 1u32 << zoom;
    (ZOOMS.contains(&zoom) && x < size && y < size).then_some((zoom, x, y))
}

/// The one tile URL we ever fetch (HTTPS, exactly as the OSM tile policy asks).
pub fn url((z, x, y): (u8, u32, u32)) -> String {
    format!("https://tile.openstreetmap.org/{z}/{x}/{y}.png")
}

pub fn is_png(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_point_lands_in_the_known_tile() {
        // Zoom 10 tile of Berlin (52.52, 13.405) is 550/335 (OSM slippy map table).
        let (x, y) = world(52.52, 13.405).unwrap();
        let n = f64::from(1u32 << 10);
        assert_eq!(((x * n) as u32, (y * n) as u32), (550, 335));
    }

    #[test]
    fn corners_and_bad_input() {
        assert_eq!(world(0.0, -180.0).map(|p| p.0), Some(0.0));
        assert_eq!(world(0.0, 0.0), Some((0.5, 0.5)));
        assert!(world(90.0, 0.0).unwrap().1 > 0.0, "poles are clamped");
        assert_eq!(world(f64::NAN, 0.0), None);
        assert_eq!(world(0.0, 200.0), None);
    }

    #[test]
    fn only_existing_tiles_in_the_zoom_range() {
        assert_eq!(tile(10, 550, 335), Some((10, 550, 335)));
        assert_eq!(tile(3, 8, 0), None);
        assert_eq!(tile(3, 0, 8), None);
        assert_eq!(tile(2, 0, 0), None);
        assert_eq!(tile(18, 0, 0), None);
    }

    #[test]
    fn url_is_fixed_https_host() {
        assert_eq!(
            url((10, 550, 335)),
            "https://tile.openstreetmap.org/10/550/335.png"
        );
        assert!(is_png(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0]));
        assert!(!is_png(b"<html>"));
    }
}
