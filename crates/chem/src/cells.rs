//! Electrochemical cells for level 3: standard reduction potentials and the
//! Nernst equation.

use crate::stoich::sig;
use crate::substances::R;
use sandbox_core::det_math;

/// Faraday constant, C/mol.
pub const FARADAY: f64 = 96_485.332_12;

/// A reduction half-reaction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HalfCell {
    pub id: &'static str,
    /// e.g. "Zn²⁺ + 2e⁻ → Zn".
    pub reaction: &'static str,
    /// Electrons transferred.
    pub electrons: u32,
    /// Standard reduction potential, V (CRC Handbook).
    pub e0_v: f64,
}

/// The half-cells the lab's voltmeter knows, most reducing first.
pub const HALF_CELLS: [HalfCell; 12] = [
    HalfCell {
        id: "li",
        reaction: "Li⁺ + e⁻ → Li",
        electrons: 1,
        e0_v: -3.04,
    },
    HalfCell {
        id: "mg",
        reaction: "Mg²⁺ + 2e⁻ → Mg",
        electrons: 2,
        e0_v: -2.37,
    },
    HalfCell {
        id: "al",
        reaction: "Al³⁺ + 3e⁻ → Al",
        electrons: 3,
        e0_v: -1.66,
    },
    HalfCell {
        id: "zn",
        reaction: "Zn²⁺ + 2e⁻ → Zn",
        electrons: 2,
        e0_v: -0.76,
    },
    HalfCell {
        id: "fe",
        reaction: "Fe²⁺ + 2e⁻ → Fe",
        electrons: 2,
        e0_v: -0.44,
    },
    HalfCell {
        id: "pb",
        reaction: "Pb²⁺ + 2e⁻ → Pb",
        electrons: 2,
        e0_v: -0.13,
    },
    HalfCell {
        id: "h",
        reaction: "2H⁺ + 2e⁻ → H₂",
        electrons: 2,
        e0_v: 0.0,
    },
    HalfCell {
        id: "cu",
        reaction: "Cu²⁺ + 2e⁻ → Cu",
        electrons: 2,
        e0_v: 0.34,
    },
    HalfCell {
        id: "i",
        reaction: "I₂ + 2e⁻ → 2I⁻",
        electrons: 2,
        e0_v: 0.54,
    },
    HalfCell {
        id: "ag",
        reaction: "Ag⁺ + e⁻ → Ag",
        electrons: 1,
        e0_v: 0.80,
    },
    HalfCell {
        id: "o",
        reaction: "O₂ + 4H⁺ + 4e⁻ → 2H₂O",
        electrons: 4,
        e0_v: 1.23,
    },
    HalfCell {
        id: "cl",
        reaction: "Cl₂ + 2e⁻ → 2Cl⁻",
        electrons: 2,
        e0_v: 1.36,
    },
];

#[must_use]
pub fn half_cell(id: &str) -> Option<&'static HalfCell> {
    HALF_CELLS.iter().find(|h| h.id == id)
}

/// A cell between two half-cells.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    /// The half-cell that is reduced (the positive electrode).
    pub cathode: &'static str,
    /// The half-cell that is oxidised (the negative electrode).
    pub anode: &'static str,
    pub electrons: u32,
    pub e0_v: f64,
    pub e_v: f64,
    /// ΔG = −nFE, kJ per mole of reaction.
    pub dg_kj: f64,
    pub working: Vec<String>,
}

fn lcm(a: u32, b: u32) -> u32 {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
}

/// The cell made from two half-cells. The one with the higher potential is
/// reduced. `q` is the reaction quotient (1 for standard concentrations).
#[must_use]
pub fn cell(a: &HalfCell, b: &HalfCell, q: f64, temperature_k: f64) -> Cell {
    let (cat, an) = if a.e0_v >= b.e0_v { (a, b) } else { (b, a) };
    let n = lcm(cat.electrons, an.electrons);
    let e0 = cat.e0_v - an.e0_v;
    let q = if q > 0.0 && q.is_finite() { q } else { 1.0 };
    let e = e0 - R * temperature_k / (f64::from(n) * FARADAY) * det_math::ln(q);
    let dg = -f64::from(n) * FARADAY * e / 1000.0;
    let working = vec![
        format!("Reduced (+): {}  E° = {} V", cat.reaction, sig(cat.e0_v, 3)),
        format!("Oxidised (−): {}  E° = {} V", an.reaction, sig(an.e0_v, 3)),
        format!(
            "E°cell = {} − ({}) = {} V",
            sig(cat.e0_v, 3),
            sig(an.e0_v, 3),
            sig(e0, 3)
        ),
        format!(
            "E = E° − (RT ÷ nF) ln Q = {} − ({} × {} ÷ ({} × {})) × ln {} = {} V",
            sig(e0, 3),
            sig(R, 4),
            sig(temperature_k, 4),
            n,
            sig(FARADAY, 5),
            sig(q, 3),
            sig(e, 3)
        ),
        format!(
            "ΔG = −nFE = {} kJ ({})",
            sig(dg, 3),
            if dg < 0.0 {
                "runs by itself"
            } else {
                "needs power to run"
            }
        ),
    ];
    Cell {
        cathode: cat.id,
        anode: an.id,
        electrons: n,
        e0_v: e0,
        e_v: e,
        dg_kj: dg,
        working,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_daniell_cell_gives_1_10_volts() {
        let c = cell(
            half_cell("zn").unwrap(),
            half_cell("cu").unwrap(),
            1.0,
            298.15,
        );
        assert_eq!((c.cathode, c.anode, c.electrons), ("cu", "zn", 2));
        assert!((c.e_v - 1.10).abs() < 1e-9);
        assert!((c.dg_kj + 212.3).abs() < 0.5);
        // Ten times more product ion lowers the voltage by about 0.03 V.
        let d = cell(
            half_cell("cu").unwrap(),
            half_cell("zn").unwrap(),
            10.0,
            298.15,
        );
        assert!((c.e_v - d.e_v - 0.0296).abs() < 0.001);
    }

    #[test]
    fn electron_counts_combine() {
        let c = cell(
            half_cell("al").unwrap(),
            half_cell("ag").unwrap(),
            1.0,
            298.15,
        );
        assert_eq!(c.electrons, 3);
        assert!((c.e0_v - 2.46).abs() < 1e-9);
    }
}
