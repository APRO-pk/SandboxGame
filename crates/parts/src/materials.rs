//! Structural materials and propellant densities.
//!
//! Numbers are rounded handbook values for a typical grade of each material:
//! 6061-T6 aluminium, a mild structural steel, Ti-6Al-4V titanium and a
//! carbon-fibre laminate. Composite's "melting point" is where its resin
//! softens. Cost is a game unit per kilogram, chosen so the ordering is right.

/// One material's numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub id: &'static str,
    pub name: &'static str,
    pub density_kg_m3: f64,
    /// Stress at which it yields, Pa. Zero for thermal protection, which
    /// carries no load.
    pub yield_pa: f64,
    pub melting_k: f64,
    pub cost_per_kg: f64,
    /// Young's modulus, Pa: how stiff it is, which sets when a thin wall buckles.
    pub youngs_pa: f64,
}

/// The six materials a craft file can name, in `formats::craft::MATERIALS` order.
pub const MATERIALS: [Material; 6] = [
    Material {
        id: "aluminium",
        name: "Aluminium",
        density_kg_m3: 2_700.0,
        yield_pa: 276e6,
        melting_k: 933.0,
        cost_per_kg: 4.0,
        youngs_pa: 69e9,
    },
    Material {
        id: "steel",
        name: "Steel",
        density_kg_m3: 7_850.0,
        yield_pa: 350e6,
        melting_k: 1_700.0,
        cost_per_kg: 1.0,
        youngs_pa: 200e9,
    },
    Material {
        id: "titanium",
        name: "Titanium",
        density_kg_m3: 4_430.0,
        yield_pa: 880e6,
        melting_k: 1_941.0,
        cost_per_kg: 30.0,
        youngs_pa: 114e9,
    },
    Material {
        id: "composite",
        name: "Composite",
        density_kg_m3: 1_600.0,
        yield_pa: 600e6,
        melting_k: 450.0,
        cost_per_kg: 20.0,
        youngs_pa: 70e9,
    },
    Material {
        id: "ceramic_tile",
        name: "Ceramic tile",
        density_kg_m3: 300.0,
        yield_pa: 0.0,
        melting_k: 1_900.0,
        cost_per_kg: 40.0,
        youngs_pa: 0.0,
    },
    Material {
        id: "ablative",
        name: "Ablative",
        density_kg_m3: 1_400.0,
        yield_pa: 0.0,
        melting_k: 3_000.0,
        cost_per_kg: 25.0,
        youngs_pa: 0.0,
    },
];

/// The four materials the builder's picker offers for structure.
pub const STRUCTURAL: [&str; 4] = ["aluminium", "steel", "titanium", "composite"];

#[must_use]
pub fn material(id: &str) -> Option<&'static Material> {
    MATERIALS.iter().find(|m| m.id == id)
}

/// A propellant pair's liquids and the mixture ratio tanks are filled at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Propellant {
    pub pair: &'static str,
    pub oxidiser_kg_m3: f64,
    pub fuel_kg_m3: f64,
    /// Oxidiser mass over fuel mass in a full tank.
    pub mixture_ratio: f64,
}

impl Propellant {
    /// Mass of propellant one cubic metre of tank holds at the fill mixture, kg/m^3.
    #[must_use]
    pub fn bulk_density_kg_m3(&self) -> f64 {
        let of = self.mixture_ratio;
        (1.0 + of) / (of / self.oxidiser_kg_m3 + 1.0 / self.fuel_kg_m3)
    }
}

/// Liquid densities at their storage temperatures, kg/m^3: liquid oxygen
/// 1141, liquid hydrogen 70.85, liquid methane 422.6, kerosene (RP-1) 810,
/// nitrogen tetroxide 1443, hydrazine 1004.
pub const PROPELLANTS: [Propellant; 4] = [
    Propellant {
        pair: "lox_lh2",
        oxidiser_kg_m3: 1_141.0,
        fuel_kg_m3: 70.85,
        mixture_ratio: 5.5,
    },
    Propellant {
        pair: "lox_methane",
        oxidiser_kg_m3: 1_141.0,
        fuel_kg_m3: 422.6,
        mixture_ratio: 3.5,
    },
    Propellant {
        pair: "lox_kerosene",
        oxidiser_kg_m3: 1_141.0,
        fuel_kg_m3: 810.0,
        mixture_ratio: 2.6,
    },
    Propellant {
        pair: "n2o4_hydrazine",
        oxidiser_kg_m3: 1_443.0,
        fuel_kg_m3: 1_004.0,
        mixture_ratio: 1.3,
    },
];

#[must_use]
pub fn propellant(pair: &str) -> Option<&'static Propellant> {
    PROPELLANTS.iter().find(|p| p.pair == pair)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_craft_material_is_here_in_order() {
        let ids: Vec<&str> = MATERIALS.iter().map(|m| m.id).collect();
        assert_eq!(ids, sandbox_formats::craft::MATERIALS);
        for s in STRUCTURAL {
            assert!(material(s).is_some_and(|m| m.yield_pa > 0.0), "{s}");
        }
    }

    #[test]
    fn bulk_densities_are_sensible() {
        // Kerolox about 1030 kg/m^3, hydrolox about 360.
        let k = propellant("lox_kerosene").map(Propellant::bulk_density_kg_m3);
        let h = propellant("lox_lh2").map(Propellant::bulk_density_kg_m3);
        assert!(k.is_some_and(|d| (1_000.0..1_060.0).contains(&d)), "{k:?}");
        assert!(h.is_some_and(|d| (330.0..380.0).contains(&d)), "{h:?}");
    }

    #[test]
    fn every_table_pair_has_liquids() {
        let t = sandbox_chem::Tables::builtin().expect("tables");
        for p in &t.pairs {
            assert!(propellant(&p.id).is_some(), "{}", p.id);
        }
    }
}
