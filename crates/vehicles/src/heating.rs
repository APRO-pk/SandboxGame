//! Heat from the air on a fast craft, for the heat overlay.
//!
//! At the nose the air is brought to rest and its temperature soars: the
//! heat flowing into a rounded nose of radius `rn` goes as
//! k * sqrt(rho / rn) * v^3 (Sutton and Graves, k = 1.7415e-4 for air in SI
//! units). Further back, the flow runs along the side and heats it far less;
//! the share falls with distance from the nose. The overlay reads these
//! figures from the flight; they never change it.

use sandbox_core::atmosphere;

/// Sutton-Graves constant for Earth's air, kg^0.5 / m.
pub const SUTTON_GRAVES: f64 = 1.7415e-4;

/// Heat flux into a rounded nose of radius `nose_m` at `speed_m_s` and
/// `altitude_m`, W/m^2.
#[must_use]
pub fn stagnation_w_m2(altitude_m: f64, speed_m_s: f64, nose_m: f64) -> f64 {
    let rho = atmosphere::air(altitude_m).density_kg_m3;
    SUTTON_GRAVES * (rho / nose_m.max(0.01)).sqrt() * speed_m_s * speed_m_s * speed_m_s
}

/// Share of the nose's heat flux that reaches a point `from_nose_m` back
/// along a craft of radius `radius_m`: falls off as 1/sqrt of the distance
/// in body radii, and never below a tenth.
#[must_use]
pub fn share_back(from_nose_m: f64, radius_m: f64) -> f64 {
    let s = from_nose_m / radius_m.max(0.1);
    if s <= 1.0 {
        1.0
    } else {
        (1.0 / s.sqrt()).max(0.1)
    }
}

/// The temperature a surface settles at when it radiates away the heat
/// flowing in, K: the "radiative equilibrium" temperature, a fair guide to
/// how hot the skin gets.
#[must_use]
pub fn equilibrium_k(flux_w_m2: f64, emissivity: f64) -> f64 {
    let t4 = flux_w_m2 / (emissivity * crate::satellite::STEFAN_BOLTZMANN)
        + 300.0_f64 * 300.0 * 300.0 * 300.0;
    t4.sqrt().sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heating_soars_with_speed_and_vanishes_in_space() {
        let slow = stagnation_w_m2(20_000.0, 500.0, 0.5);
        let fast = stagnation_w_m2(20_000.0, 1000.0, 0.5);
        assert!((fast / slow - 8.0).abs() < 1e-9);
        assert!(stagnation_w_m2(300_000.0, 7700.0, 0.5) < 1000.0);
    }

    #[test]
    fn a_returning_capsule_meets_megawatts() {
        // About 7.5 km/s at 65 km with a 3 m nose radius: of order 1 MW/m^2.
        let q = stagnation_w_m2(65_000.0, 7500.0, 3.0);
        assert!(q > 3e5 && q < 3e6, "{q}");
        let t = equilibrium_k(q, 0.85);
        assert!(t > 1500.0 && t < 3500.0, "{t}");
    }

    #[test]
    fn the_nose_takes_most_of_the_heat() {
        assert_eq!(share_back(0.5, 1.0), 1.0);
        assert!(share_back(16.0, 1.0) < 0.3);
        assert!(share_back(1000.0, 1.0) >= 0.1);
    }
}
