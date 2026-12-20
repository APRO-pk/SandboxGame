//! The planet editor: build a world from layers of material and see what it
//! would be like to stand on and fly from.
//!
//! Each layer has the typical density of that material *inside* a planet,
//! where it is squeezed by the layers above (iron in Earth's core is about
//! 11 000 kg/m³, not the 7 870 of a steel bar). Earth built from the preset
//! comes within 1 % of Earth's real mass. Small planets squeeze their rock
//! less, so Mars built the same way comes out about a quarter too heavy.

use sandbox_core::det_math;
use serde::{Deserialize, Serialize};

/// The gravitational constant, m³/(kg·s²).
pub const G: f64 = 6.674_30e-11;
const EARTH_G: f64 = 9.806_65;
const SEA_LEVEL_AIR: f64 = 1.225;
const GAS_R: f64 = 8.314_462;
const SURFACE_K: f64 = 288.0;
const UPPER_AIR_K: f64 = 1000.0;
const MAX_LAYERS: usize = 8;
const MAX_RADIUS_KM: f64 = 100_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Material {
    Iron,
    Rock,
    Water,
    Ice,
    Gas,
}

impl Material {
    pub const ALL: [Material; 5] = [
        Material::Iron,
        Material::Rock,
        Material::Water,
        Material::Ice,
        Material::Gas,
    ];

    /// Typical density inside a planet, kg/m³.
    #[must_use]
    pub fn density(self) -> f64 {
        match self {
            Material::Iron => 11_000.0,
            Material::Rock => 4_400.0,
            Material::Water => 1_050.0,
            Material::Ice => 1_200.0,
            Material::Gas => 600.0,
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Material::Iron => "Iron",
            Material::Rock => "Rock",
            Material::Water => "Water",
            Material::Ice => "Ice",
            Material::Gas => "Hydrogen and helium",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Air {
    Nitrogen,
    CarbonDioxide,
    Hydrogen,
}

impl Air {
    /// Molar mass, kg/mol.
    #[must_use]
    pub fn molar_mass(self) -> f64 {
        match self {
            Air::Nitrogen => 0.028_96,
            Air::CarbonDioxide => 0.044_01,
            Air::Hydrogen => 0.002_3,
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Air::Nitrogen => "Nitrogen and oxygen",
            Air::CarbonDioxide => "Carbon dioxide",
            Air::Hydrogen => "Hydrogen",
        }
    }
}

/// One shell, from the centre outwards.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub material: Material,
    pub thickness_km: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Design {
    pub name: String,
    /// Centre outwards.
    pub layers: Vec<Layer>,
    pub day_hours: f64,
    /// Air pressure at the surface; 0 for none.
    pub air_bar: f64,
    pub air: Air,
}

/// What the design works out to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub radius_km: f64,
    pub mass_kg: f64,
    pub mass_earths: f64,
    pub density_kg_m3: f64,
    pub gravity_m_s2: f64,
    pub gravity_g: f64,
    pub escape_km_s: f64,
    /// Speed for a circular orbit just above the surface (or the air).
    pub orbit_km_s: f64,
    /// Height of an orbit that keeps pace with the spin; none if it would be
    /// inside the planet.
    pub stationary_km: Option<f64>,
    pub air_density_kg_m3: f64,
    /// Could the planet hold on to its air at 15 °C?
    pub keeps_air: bool,
    /// The flight laws to fly there.
    pub gravity_scale: f64,
    pub air_density_scale: f64,
    /// Each layer's share of the mass, centre outwards.
    pub layer_mass_share: Vec<f64>,
    /// Plain-language notes.
    pub notes: Vec<String>,
}

fn sphere(r_m: f64) -> f64 {
    4.0 / 3.0 * std::f64::consts::PI * r_m * r_m * r_m
}

impl Design {
    /// Checks the numbers are sensible.
    ///
    /// # Errors
    /// Names the first problem.
    pub fn check(&self) -> Result<(), String> {
        if self.layers.is_empty() {
            return Err("add at least one layer".into());
        }
        if self.layers.len() > MAX_LAYERS {
            return Err(format!("a planet has at most {MAX_LAYERS} layers"));
        }
        for (i, l) in self.layers.iter().enumerate() {
            if !(l.thickness_km.is_finite() && l.thickness_km >= 1.0) {
                return Err(format!("layer {} must be at least 1 km thick", i + 1));
            }
        }
        let r: f64 = self.layers.iter().map(|l| l.thickness_km).sum();
        if r > MAX_RADIUS_KM {
            return Err(format!(
                "a planet is at most {MAX_RADIUS_KM:.0} km from centre to surface"
            ));
        }
        if !(self.day_hours.is_finite() && (1.0..=10_000.0).contains(&self.day_hours)) {
            return Err("a day lasts from 1 to 10 000 hours".into());
        }
        if !(self.air_bar.is_finite() && (0.0..=100.0).contains(&self.air_bar)) {
            return Err("air pressure is from 0 to 100 bar".into());
        }
        Ok(())
    }

    /// Works the planet out.
    ///
    /// # Errors
    /// The design fails [`Design::check`].
    pub fn report(&self) -> Result<Report, String> {
        self.check()?;
        let mut inner = 0.0_f64;
        let mut masses = Vec::with_capacity(self.layers.len());
        for l in &self.layers {
            let outer = inner + l.thickness_km * 1000.0;
            masses.push((sphere(outer) - sphere(inner)) * l.material.density());
            inner = outer;
        }
        let r = inner;
        let mass: f64 = masses.iter().sum();
        let mu = G * mass;
        let g = mu / (r * r);
        let escape = (2.0 * mu / r).sqrt();
        let air_density = if self.air_bar > 0.0 {
            self.air_bar * 100_000.0 * self.air.molar_mass() / (GAS_R * SURFACE_K)
        } else {
            0.0
        };
        // Air reaches roughly ten scale heights up.
        let scale_h = if self.air_bar > 0.0 {
            GAS_R * SURFACE_K / (self.air.molar_mass() * g)
        } else {
            0.0
        };
        let orbit_r = r + (10.0 * scale_h).max(10_000.0);
        let orbit = (mu / orbit_r).sqrt();
        let day_s = self.day_hours * 3600.0;
        let stat_r = det_math::cbrt(
            mu * day_s * day_s / (4.0 * std::f64::consts::PI * std::f64::consts::PI),
        );
        let stationary_km = (stat_r > r).then(|| (stat_r - r) / 1000.0);
        // Jeans: a gas stays for billions of years if the escape speed is
        // more than about six times its molecules' typical speed in the
        // thin, hot top of the air (about 1000 K on Earth).
        let thermal = (3.0 * GAS_R * UPPER_AIR_K / self.air.molar_mass()).sqrt();
        let keeps_air = escape > 6.0 * thermal;
        let mut notes = Vec::new();
        if self.air_bar > 0.0 && !keeps_air {
            notes.push(format!(
                "{} leaks away: its molecules move at about {:.1} km/s and this planet's escape speed is only {:.1} km/s.",
                self.air.name(),
                thermal / 1000.0,
                escape / 1000.0
            ));
        }
        if stationary_km.is_none() {
            notes.push("The planet spins so fast that an orbit keeping pace with it would be inside the planet.".into());
        }
        let g_scale = g / EARTH_G;
        if g_scale > 3.0 {
            notes.push(
                "More than three times Earth's gravity: most rockets from the kit cannot lift off."
                    .into(),
            );
        }
        notes.push("Flying there keeps Earth's size and spin and changes gravity and air, so orbit speed in the flight differs from the figure above.".into());
        let layer_mass_share = masses.iter().map(|m| m / mass).collect();
        Ok(Report {
            radius_km: r / 1000.0,
            mass_kg: mass,
            mass_earths: mass / 5.972e24,
            density_kg_m3: mass / sphere(r),
            gravity_m_s2: g,
            gravity_g: g_scale,
            escape_km_s: escape / 1000.0,
            orbit_km_s: orbit / 1000.0,
            stationary_km,
            air_density_kg_m3: air_density,
            keeps_air,
            gravity_scale: g_scale.clamp(0.05, 5.0),
            air_density_scale: (air_density / SEA_LEVEL_AIR).clamp(0.0, 100.0),
            layer_mass_share,
            notes,
        })
    }
}

fn design(
    name: &str,
    layers: &[(Material, f64)],
    day_hours: f64,
    air_bar: f64,
    air: Air,
) -> Design {
    Design {
        name: name.into(),
        layers: layers
            .iter()
            .map(|&(material, thickness_km)| Layer {
                material,
                thickness_km,
            })
            .collect(),
        day_hours,
        air_bar,
        air,
    }
}

/// Starting points, including the material planets: a world made mostly of
/// one thing.
#[must_use]
pub fn presets() -> Vec<(&'static str, Design)> {
    use Material::{Gas, Ice, Iron, Rock, Water};
    vec![
        (
            "earth",
            design(
                "Earth",
                &[(Iron, 3_480.0), (Rock, 2_891.0)],
                23.934,
                1.013,
                Air::Nitrogen,
            ),
        ),
        (
            "mars",
            design(
                "Mars",
                &[(Iron, 1_830.0), (Rock, 1_560.0)],
                24.62,
                0.006,
                Air::CarbonDioxide,
            ),
        ),
        (
            "iron_world",
            design("Iron world", &[(Iron, 4_000.0)], 30.0, 1.0, Air::Nitrogen),
        ),
        (
            "water_world",
            design(
                "Water world",
                &[(Rock, 4_000.0), (Water, 3_000.0)],
                18.0,
                2.0,
                Air::Nitrogen,
            ),
        ),
        (
            "ice_moon",
            design(
                "Ice moon",
                &[(Rock, 900.0), (Ice, 700.0)],
                80.0,
                0.0,
                Air::Nitrogen,
            ),
        ),
        (
            "gas_dwarf",
            design(
                "Gas dwarf",
                &[(Rock, 12_000.0), (Gas, 12_000.0)],
                16.0,
                10.0,
                Air::Hydrogen,
            ),
        ),
    ]
}

#[must_use]
pub fn preset(id: &str) -> Option<Design> {
    presets()
        .into_iter()
        .find(|(i, _)| *i == id)
        .map(|(_, d)| d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earth_comes_out_as_earth() {
        let r = preset("earth").expect("earth").report().expect("ok");
        assert!((r.mass_earths - 1.0).abs() < 0.01, "{}", r.mass_earths);
        assert!((r.gravity_m_s2 - 9.82).abs() < 0.1, "{}", r.gravity_m_s2);
        assert!((r.escape_km_s - 11.19).abs() < 0.1, "{}", r.escape_km_s);
        let s = r.stationary_km.expect("geo");
        assert!((s - 35_786.0).abs() < 400.0, "{s}");
        assert!((r.air_density_kg_m3 - 1.225).abs() < 0.03);
        assert!(r.keeps_air);
        assert!((r.gravity_scale - 1.0).abs() < 0.01);
    }

    #[test]
    fn mars_is_lighter_and_thin_aired() {
        let r = preset("mars").expect("mars").report().expect("ok");
        assert!((3.5..5.5).contains(&r.gravity_m_s2), "{}", r.gravity_m_s2);
        assert!((5.0..6.5).contains(&r.escape_km_s), "{}", r.escape_km_s);
        assert!(r.keeps_air, "Mars keeps a thin carbon dioxide air");
        assert!(r.air_density_scale < 0.02);
    }

    #[test]
    fn a_small_moon_loses_its_air() {
        let mut d = preset("ice_moon").expect("moon");
        d.air_bar = 1.0;
        let r = d.report().expect("ok");
        assert!(!r.keeps_air);
        assert!(r.notes[0].contains("leaks away"));
    }

    #[test]
    fn hydrogen_needs_a_heavy_planet() {
        let mut d = preset("earth").expect("earth");
        d.air = Air::Hydrogen;
        assert!(!d.report().expect("ok").keeps_air);
    }

    #[test]
    fn every_preset_works_out_and_shares_add_up() {
        for (id, d) in presets() {
            let r = d.report().unwrap_or_else(|e| panic!("{id}: {e}"));
            let s: f64 = r.layer_mass_share.iter().sum();
            assert!((s - 1.0).abs() < 1e-9, "{id}");
            assert!(r.gravity_scale > 0.0 && r.gravity_scale <= 5.0, "{id}");
        }
    }

    #[test]
    fn bad_designs_are_named() {
        let mut d = preset("earth").expect("earth");
        d.layers.clear();
        assert_eq!(d.check(), Err("add at least one layer".into()));
        let mut d = preset("earth").expect("earth");
        d.layers[1].thickness_km = 0.0;
        assert_eq!(d.check(), Err("layer 2 must be at least 1 km thick".into()));
        let mut d = preset("earth").expect("earth");
        d.day_hours = 0.1;
        assert!(d.check().is_err());
    }
}
