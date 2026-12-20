//! What can be in a bench cell.
//!
//! Every cell that is not air, water or a wall holds one packet of a
//! substance: `PACKET_MOL` moles, whatever the substance. Reactions run in
//! whole packets by the balanced equation, so atoms and mass are conserved
//! exactly, and the instruments read true moles from packet counts.
//!
//! Soot is smoke: fine carbon carried by the gas, a little heavier than air,
//! so it drifts and slowly settles.
//!
//! Water is counted, not packeted: a water or ice cell holds 0.1 mL, and a
//! solution cell is one packet of solute in 0.1 mL of water (about 1 M).
//! Water a reaction forms joins the solution. A gas packet is drawn in one
//! cell, far smaller than the 2.4 mL it would fill; the panel says so.

/// Moles in one packet.
pub const PACKET_MOL: f64 = 1e-4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Walls, heaters and electrodes: never move.
    Static,
    Powder,
    Liquid,
    Gas,
}

/// A kind of cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Species {
    pub id: &'static str,
    pub name: &'static str,
    /// The substance in the database, for molar mass and enthalpy.
    pub substance: Option<&'static str>,
    pub phase: Phase,
    /// Molar heat capacity, J/(mol K).
    pub cp: f64,
    /// kg/m³ for liquids and powders; for gases, kg/m³ at 25 °C and 1 atm.
    pub density: f64,
    /// Share of a temperature difference that crosses to a neighbour per
    /// tick (stable below 0.25).
    pub conduct: f64,
    /// Colour ramp from the shared tokens.
    pub ramp: &'static str,
}

macro_rules! species {
    ($($konst:ident = $i:expr => $id:expr, $name:expr, $sub:expr, $phase:ident, $cp:expr, $rho:expr, $k:expr, $ramp:expr;)*) => {
        $(pub const $konst: u8 = $i;)*
        /// Every species, indexed by the constants above.
        pub const SPECIES: &[Species] = &[$(Species {
            id: $id,
            name: $name,
            substance: $sub,
            phase: Phase::$phase,
            cp: $cp,
            density: $rho,
            conduct: $k,
            ramp: $ramp,
        }),*];
    };
}

species! {
    AIR = 0 => "air", "Air", None, Gas, 29.1, 1.18, 0.02, "bench_air";
    GLASS = 1 => "glass", "Glass", None, Static, 50.0, 2500.0, 0.05, "bench_glass";
    STEEL = 2 => "steel", "Steel", None, Static, 25.0, 7850.0, 0.24, "steel";
    HEATER = 3 => "heater", "Heater", None, Static, 25.0, 7850.0, 0.24, "bench_heater";
    CATHODE = 4 => "cathode", "Negative electrode", None, Static, 25.0, 2260.0, 0.2, "bench_electrode";
    ANODE = 5 => "anode", "Positive electrode", None, Static, 25.0, 2260.0, 0.2, "bench_electrode";
    WATER = 6 => "water", "Water", Some("water"), Liquid, 75.3, 997.0, 0.12, "bench_water";
    ICE = 7 => "ice", "Ice", Some("ice"), Powder, 38.0, 917.0, 0.15, "bench_ice";
    STEAM = 8 => "steam", "Steam", Some("steam"), Gas, 33.6, 0.74, 0.03, "bench_steam";
    VINEGAR = 9 => "vinegar", "Vinegar", Some("vinegar"), Liquid, 75.0, 1010.0, 0.12, "bench_acid";
    BAKING_SODA = 10 => "baking_soda", "Baking soda", Some("sodium_hydrogencarbonate"), Powder, 87.6, 2200.0, 0.05, "bench_powder_white";
    ACETATE = 11 => "acetate", "Sodium ethanoate solution", Some("sodium_acetate_solution"), Liquid, 75.0, 1030.0, 0.12, "bench_water";
    CO2 = 12 => "co2", "Carbon dioxide", Some("carbon_dioxide"), Gas, 37.1, 1.80, 0.02, "bench_gas_clear";
    ZINC = 13 => "zinc", "Zinc", Some("zinc"), Powder, 25.4, 7140.0, 0.2, "bench_metal";
    HCL = 14 => "hcl", "Hydrochloric acid", Some("hydrochloric_acid"), Liquid, 75.0, 1020.0, 0.12, "bench_acid";
    ZNCL2 = 15 => "zncl2", "Zinc chloride solution", Some("zinc_chloride_solution"), Liquid, 75.0, 1050.0, 0.12, "bench_water";
    H2 = 16 => "h2", "Hydrogen", Some("hydrogen"), Gas, 28.8, 0.082, 0.04, "bench_gas_clear";
    O2 = 17 => "o2", "Oxygen", Some("oxygen"), Gas, 29.4, 1.31, 0.02, "bench_gas_clear";
    METHANE = 18 => "methane", "Methane", Some("methane"), Gas, 35.7, 0.66, 0.03, "bench_gas_clear";
    ETHANOL = 19 => "ethanol", "Ethanol", Some("ethanol"), Liquid, 112.4, 789.0, 0.1, "bench_ethanol";
    CO = 20 => "co", "Carbon monoxide", Some("carbon_monoxide"), Gas, 29.1, 1.15, 0.02, "bench_gas_clear";
    SOOT = 21 => "soot", "Soot (smoke)", Some("carbon"), Gas, 8.5, 1.25, 0.02, "bench_soot";
    ALUMINIUM = 22 => "aluminium", "Aluminium powder", Some("aluminium"), Powder, 24.2, 2700.0, 0.2, "aluminium";
    ALUMINA = 23 => "alumina", "Aluminium oxide", Some("alumina"), Powder, 79.0, 3950.0, 0.05, "bench_powder_white";
    LIMEWATER = 24 => "limewater", "Limewater", Some("limewater"), Liquid, 75.0, 1000.0, 0.12, "bench_water";
    CHALK = 25 => "chalk", "Calcium carbonate", Some("calcium_carbonate"), Powder, 83.5, 2710.0, 0.05, "bench_powder_white";
    CACL2 = 26 => "cacl2", "Calcium chloride solution", Some("calcium_chloride_solution"), Liquid, 75.0, 1040.0, 0.12, "bench_water";
    NAOH = 27 => "naoh", "Sodium hydroxide solution", Some("sodium_hydroxide_solution"), Liquid, 75.0, 1040.0, 0.12, "bench_alkali";
    SALT = 28 => "salt", "Salt water", Some("salt_solution"), Liquid, 75.0, 1030.0, 0.12, "bench_water";
    NO2 = 29 => "no2", "Nitrogen dioxide", Some("nitrogen_dioxide"), Gas, 37.2, 1.88, 0.02, "bench_no2";
    N2O4 = 30 => "n2o4", "Dinitrogen tetroxide", Some("dinitrogen_tetroxide"), Gas, 79.2, 3.76, 0.02, "bench_n2o4";
    ETHANOL_VAPOUR = 31 => "ethanol_vapour", "Ethanol vapour", Some("ethanol_vapour"), Gas, 65.6, 1.88, 0.02, "bench_gas_clear";
    WICK = 32 => "wick", "Wick", None, Static, 30.0, 1500.0, 0.03, "bench_wick";
}

/// The species with this id.
#[must_use]
pub fn by_id(id: &str) -> Option<u8> {
    SPECIES
        .iter()
        .position(|s| s.id == id)
        .and_then(|i| u8::try_from(i).ok())
}

#[must_use]
pub fn get(s: u8) -> &'static Species {
    &SPECIES[usize::from(s)]
}

/// Cells whose whole content is water (water and ice).
#[must_use]
pub const fn is_packet(s: u8) -> bool {
    !matches!(s, WATER | ICE) && s != AIR && !matches!(SPECIES[s as usize].phase, Phase::Static)
}

/// Cells that hold water: water, ice and every solution.
#[must_use]
pub const fn holds_water(s: u8) -> bool {
    matches!(s, WATER | ICE) || matches!(SPECIES[s as usize].phase, Phase::Liquid) && s != ETHANOL
}
