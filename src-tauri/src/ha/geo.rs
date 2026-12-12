//! Great-circle distance for the person card ("distance to home").

const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// Haversine distance in metres between two (latitude, longitude) points in degrees.
pub fn distance_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (la, lb) = (a.0.to_radians(), b.0.to_radians());
    let h = ((lb - la) / 2.0).sin().powi(2)
        + la.cos() * lb.cos() * ((b.1 - a.1).to_radians() / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().asin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_point_is_zero() {
        assert_eq!(distance_m((52.5, 13.4), (52.5, 13.4)), 0.0);
    }

    #[test]
    fn berlin_to_hamburg_is_about_255_km() {
        let d = distance_m((52.52, 13.405), (53.551, 9.994));
        assert!((250_000.0..260_000.0).contains(&d), "{d}");
    }
}
