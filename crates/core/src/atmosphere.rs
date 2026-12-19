//! Earth's air: the US Standard Atmosphere 1976 up to 86 km, then an
//! exponential tail. Pressure, density, temperature and the speed of sound
//! at a geometric altitude.
//!
//! Source: U.S. Standard Atmosphere, 1976 (NOAA-S/T 76-1562), table 4 layers
//! and equations 23, 33a and 33b.

use crate::det_math;

/// Sea-level pressure, Pa.
pub const SEA_LEVEL_PRESSURE_PA: f64 = 101_325.0;
/// Specific gas constant of dry air, J/(kg K).
pub const AIR_GAS_CONSTANT: f64 = 287.053;
/// Ratio of specific heats of air.
const GAMMA: f64 = 1.4;
/// Effective Earth radius for geopotential altitude, m.
const R0: f64 = 6_356_766.0;
/// g0 M / R*, K/m: the hydrostatic constant.
const HYDROSTATIC: f64 = 0.034_163_195;

/// Base geopotential altitude (m), base temperature (K), lapse rate (K/m)
/// and base pressure (Pa) of each layer.
const LAYERS: [(f64, f64, f64, f64); 7] = [
    (0.0, 288.15, -0.0065, 101_325.0),
    (11_000.0, 216.65, 0.0, 22_632.06),
    (20_000.0, 216.65, 0.001, 5_474.889),
    (32_000.0, 228.65, 0.0028, 868.0187),
    (47_000.0, 270.65, 0.0, 110.9063),
    (51_000.0, 270.65, -0.0028, 66.938_87),
    (71_000.0, 214.65, -0.002, 3.956_420),
];
/// Top of the standard layers (86 km geometric), geopotential m.
const TOP_H: f64 = 84_852.0;
const TOP_T: f64 = 186.946;
const TOP_P: f64 = 0.373_388_9;
/// Scale height of the thin air above 86 km, m.
const TAIL_SCALE_M: f64 = 6_000.0;

/// The air at one altitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    pub pressure_pa: f64,
    pub density_kg_m3: f64,
    pub temperature_k: f64,
    pub speed_of_sound_m_s: f64,
}

/// The air at geometric altitude `z_m` above mean sea level.
#[must_use]
pub fn air(z_m: f64) -> Air {
    let z = z_m.max(0.0);
    let h = R0 * z / (R0 + z);
    let (t, p) = if h >= TOP_H {
        (TOP_T, TOP_P * det_math::exp(-(h - TOP_H) / TAIL_SCALE_M))
    } else {
        let mut layer = LAYERS[0];
        for l in LAYERS {
            if h >= l.0 {
                layer = l;
            }
        }
        let (hb, tb, lapse, pb) = layer;
        let t = tb + lapse * (h - hb);
        let p = if lapse == 0.0 {
            pb * det_math::exp(-HYDROSTATIC * (h - hb) / tb)
        } else {
            pb * det_math::pow(tb / t, HYDROSTATIC / lapse)
        };
        (t, p)
    };
    Air {
        pressure_pa: p,
        density_kg_m3: p / (AIR_GAS_CONSTANT * t),
        temperature_k: t,
        speed_of_sound_m_s: (GAMMA * AIR_GAS_CONSTANT * t).sqrt(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, rel: f64) -> bool {
        (a - b).abs() <= rel * b.abs()
    }

    #[test]
    fn matches_the_standard_table() {
        // Geometric altitude, pressure (Pa), density (kg/m^3), temperature (K)
        // from the 1976 standard's tables.
        let table = [
            (0.0, 101_325.0, 1.2250, 288.15),
            (5_000.0, 54_048.0, 0.736_43, 255.68),
            (11_000.0, 22_700.0, 0.364_92, 216.77),
            (20_000.0, 5_529.3, 0.088_91, 216.65),
            (32_000.0, 889.06, 0.013_555, 228.49),
            (50_000.0, 79.779, 0.001_027_0, 270.65),
            (80_000.0, 1.0524, 1.846e-5, 198.64),
        ];
        for (z, p, rho, t) in table {
            let a = air(z);
            assert!(
                close(a.pressure_pa, p, 0.004),
                "p at {z}: {}",
                a.pressure_pa
            );
            assert!(
                close(a.density_kg_m3, rho, 0.004),
                "rho at {z}: {}",
                a.density_kg_m3
            );
            assert!(
                close(a.temperature_k, t, 0.002),
                "T at {z}: {}",
                a.temperature_k
            );
        }
        assert!(close(air(0.0).speed_of_sound_m_s, 340.29, 0.001));
    }

    #[test]
    fn thins_smoothly_to_space() {
        let mut last = f64::INFINITY;
        for km in 0..400 {
            let p = air(f64::from(km) * 1_000.0).pressure_pa;
            assert!(p < last && p > 0.0, "{km} km");
            last = p;
        }
        assert!(air(300_000.0).density_kg_m3 < 1e-15);
        // No jump at the top of the standard layers.
        let below = air(85_999.0).pressure_pa;
        let above = air(86_001.0).pressure_pa;
        assert!(close(below, above, 0.001));
    }
}
