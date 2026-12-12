//! Slippy-map tile math for the person card mini map (Web Mercator, 256 px tiles).

use std::f64::consts::PI;
use std::ops::RangeInclusive;

pub const TILE_PX: f64 = 256.0;
/// Zooms the mini map accepts; the UI only needs street-level views.
pub const ZOOMS: RangeInclusive<u8> = 3..=17;
/// Highest latitude Web Mercator can show.
const MAX_LAT: f64 = 85.0511;

#[derive(Debug, PartialEq)]
pub struct Grid {
    /// 3x3 tiles around the point, row by row; `None` where the tile does not exist (poles).
    pub tiles: [Option<(u8, u32, u32)>; 9],
    /// Position of the point in pixels inside the 768 x 768 grid.
    pub px: (f64, f64),
}

/// The 3x3 tiles around a point and where the point sits in them. `None` for bad input.
pub fn grid(lat: f64, lon: f64, zoom: u8) -> Option<Grid> {
    if !ZOOMS.contains(&zoom) || !lat.is_finite() || !lon.is_finite() || lon.abs() > 180.0 {
        return None;
    }
    let n = f64::from(1u32 << zoom);
    let lat = lat.clamp(-MAX_LAT, MAX_LAT).to_radians();
    let xf = (lon + 180.0) / 360.0 * n;
    let yf = (1.0 - lat.tan().asinh() / PI) / 2.0 * n;
    let (cx, cy) = (xf.floor() as i64, yf.floor() as i64);
    let size = 1i64 << zoom;
    let mut tiles = [None; 9];
    for (i, tile) in tiles.iter_mut().enumerate() {
        let (x, y) = (cx + (i as i64 % 3) - 1, cy + (i as i64 / 3) - 1);
        // The world repeats sideways; above and below the poles there is nothing.
        if (0..size).contains(&y) {
            *tile = Some((zoom, x.rem_euclid(size) as u32, y as u32));
        }
    }
    Some(Grid {
        tiles,
        px: (
            (xf - (cx - 1) as f64) * TILE_PX,
            (yf - (cy - 1) as f64) * TILE_PX,
        ),
    })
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
        let g = grid(52.52, 13.405, 10).unwrap();
        assert_eq!(g.tiles[4], Some((10, 550, 335)));
        assert_eq!(g.tiles[0], Some((10, 549, 334)));
        assert!((256.0..512.0).contains(&g.px.0) && (256.0..512.0).contains(&g.px.1));
    }

    #[test]
    fn world_wraps_sideways_and_stops_at_the_poles() {
        let g = grid(0.0, -179.9, 3).unwrap();
        assert_eq!(g.tiles[3].map(|t| t.1), Some(7));
        let g = grid(85.0, 0.0, 3).unwrap();
        assert!(g.tiles[0..3].iter().all(Option::is_none));
        let g = grid(-90.0, 0.0, 3).unwrap();
        assert!(g.tiles[6..9].iter().all(Option::is_none));
    }

    #[test]
    fn bad_input_is_refused() {
        assert_eq!(grid(f64::NAN, 0.0, 10), None);
        assert_eq!(grid(0.0, 200.0, 10), None);
        assert_eq!(grid(0.0, 0.0, 2), None);
        assert_eq!(grid(0.0, 0.0, 18), None);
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
