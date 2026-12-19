//! Rails orbits: closed-form Kepler orbits for bodies and vessels far from the player.
//!
//! Phase 2 builds the solver. Phase 0 fixes the constants the reference tests use.

/// Earth's standard gravitational parameter, m³/s² (IERS value).
pub const EARTH_MU: f64 = 3.986_004_418e14;

/// Earth's mean radius in metres (NASA Earth fact sheet: 6,371 km).
pub const EARTH_MEAN_RADIUS_M: f64 = 6_371_000.0;

/// Speed of a circular orbit of radius `r` metres around a body with parameter `mu`.
#[must_use]
pub fn circular_speed(mu: f64, r: f64) -> f64 {
    (mu / r).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference from the stack doc: a 300 km orbit is about 7.7 km/s.
    #[test]
    fn low_earth_orbit_speed() {
        let v = circular_speed(EARTH_MU, EARTH_MEAN_RADIUS_M + 300_000.0);
        assert!((7_700.0..7_800.0).contains(&v), "v = {v} m/s");
    }
}
