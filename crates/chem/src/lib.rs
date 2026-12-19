//! Chemistry tables, built offline by `tools/tablegen` and looked up at runtime.
//!
//! Chemistry is lookup, not solve: nothing in this crate runs an equilibrium
//! solver during play. Phase 2 adds the table loader.

/// Standard gravity, used to turn exhaust speed into specific impulse, m/s².
pub const STANDARD_GRAVITY: f64 = 9.806_65;

/// Specific impulse in seconds for an effective exhaust speed in m/s.
#[must_use]
pub fn isp_from_exhaust_speed(exhaust_speed: f64) -> f64 {
    exhaust_speed / STANDARD_GRAVITY
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isp_of_a_kerosene_engine_is_in_range() {
        // 3,000 m/s is a typical kerosene and oxygen exhaust speed in vacuum.
        let isp = isp_from_exhaust_speed(3_000.0);
        assert!((280.0..350.0).contains(&isp), "isp = {isp} s");
    }
}
