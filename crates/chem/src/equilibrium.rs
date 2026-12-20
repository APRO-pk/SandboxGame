//! Level 3 of the lab ("Model", Classes 11–12): gas-phase equilibrium and
//! reaction rate.
//!
//! K comes from ΔG = ΔH − TΔS with ΔH and S at 25 °C taken as constant (the
//! usual school approximation, said on the panel). The equilibrium extent is
//! found by bisection on ln Q, which rises steadily with the extent, so the
//! answer is the same on every machine.

use crate::stoich::{Equation, Term, lookup, sig};
use crate::substances::{Database, P_STANDARD, R, State};
use sandbox_core::det_math;

#[derive(Clone, Debug, PartialEq)]
pub enum EquilibriumError {
    NotBalanced,
    /// A substance is missing, or has no entropy in the database.
    Unknown(String),
    /// Every substance must be a gas for this model.
    NotGas(String),
    Amounts,
}

impl core::fmt::Display for EquilibriumError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            EquilibriumError::NotBalanced => write!(f, "the equation is not balanced"),
            EquilibriumError::Unknown(s) => {
                write!(f, "{s} has no enthalpy or entropy in the database")
            }
            EquilibriumError::NotGas(s) => {
                write!(f, "{s} is not a gas; this model is for gas reactions")
            }
            EquilibriumError::Amounts => write!(
                f,
                "give amounts that are zero or more, with something to react"
            ),
        }
    }
}

/// The result at equilibrium.
#[derive(Clone, Debug, PartialEq)]
pub struct Equilibrium {
    pub dh_kj: f64,
    pub ds_j_k: f64,
    pub dg_kj: f64,
    /// ln Kp (Kp itself can overflow for very one-sided reactions).
    pub ln_k: f64,
    /// Moles of reaction at equilibrium (negative: it ran backwards).
    pub extent_mol: f64,
    /// Moles of each substance at equilibrium, reactants then products.
    pub moles: Vec<f64>,
    pub mole_fractions: Vec<f64>,
    pub working: Vec<String>,
}

fn entry(db: &Database, t: &Term) -> Result<(f64, f64), EquilibriumError> {
    if t.state.is_some_and(|s| s != State::Gas) {
        return Err(EquilibriumError::NotGas(t.formula.clone()));
    }
    let gas = Term {
        state: Some(State::Gas),
        ..t.clone()
    };
    let s = lookup(db, &gas).ok_or_else(|| EquilibriumError::Unknown(t.formula.clone()))?;
    let entropy = s
        .record
        .entropy_j_mol_k
        .ok_or_else(|| EquilibriumError::Unknown(t.formula.clone()))?;
    Ok((s.record.dhf_kj_mol, entropy))
}

/// Finds equilibrium for a gas reaction at `temperature_k` and total pressure
/// `pressure_pa`, starting from `initial` moles (reactants then products).
pub fn solve(
    db: &Database,
    eq: &Equation,
    initial: &[f64],
    temperature_k: f64,
    pressure_pa: f64,
) -> Result<Equilibrium, EquilibriumError> {
    if !eq.is_balanced() {
        return Err(EquilibriumError::NotBalanced);
    }
    let terms: Vec<&Term> = eq.reactants.iter().chain(&eq.products).collect();
    if initial.len() != terms.len()
        || initial.iter().any(|n| !(n.is_finite() && *n >= 0.0))
        || !(temperature_k > 0.0 && pressure_pa > 0.0)
    {
        return Err(EquilibriumError::Amounts);
    }
    // Signed coefficients: reactants used up, products made.
    let nu: Vec<f64> = eq
        .reactants
        .iter()
        .map(|t| -f64::from(t.coefficient))
        .chain(eq.products.iter().map(|t| f64::from(t.coefficient)))
        .collect();
    let mut dh = 0.0;
    let mut ds = 0.0;
    for (t, v) in terms.iter().zip(&nu) {
        let (h, s) = entry(db, t)?;
        dh += v * h;
        ds += v * s;
    }
    let dg = dh - temperature_k * ds / 1000.0;
    let ln_k = -dg * 1000.0 / (R * temperature_k);
    // Extent limits: no amount may go below zero.
    let mut lo = f64::NEG_INFINITY;
    let mut hi = f64::INFINITY;
    for (n0, v) in initial.iter().zip(&nu) {
        let limit = -n0 / v;
        if *v < 0.0 {
            hi = hi.min(limit);
        } else {
            lo = lo.max(limit);
        }
    }
    if !(lo.is_finite() && hi.is_finite()) || hi - lo <= 0.0 {
        return Err(EquilibriumError::Amounts);
    }
    let dnu: f64 = nu.iter().sum();
    let ln_q = |x: f64| -> f64 {
        let n: Vec<f64> = initial
            .iter()
            .zip(&nu)
            .map(|(n0, v)| (n0 + v * x).max(1e-300))
            .collect();
        let total: f64 = n.iter().sum();
        n.iter()
            .zip(&nu)
            .map(|(ni, v)| v * det_math::ln(*ni))
            .sum::<f64>()
            + dnu * det_math::ln(pressure_pa / P_STANDARD / total)
    };
    let (mut a, mut b) = (lo, hi);
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if ln_q(m) < ln_k {
            a = m;
        } else {
            b = m;
        }
    }
    let x = 0.5 * (a + b);
    let moles: Vec<f64> = initial
        .iter()
        .zip(&nu)
        .map(|(n0, v)| (n0 + v * x).max(0.0))
        .collect();
    let total: f64 = moles.iter().sum();
    let mole_fractions = moles.iter().map(|n| n / total).collect();
    let mut working = vec![
        format!("Equation: {}", eq.text()),
        format!(
            "ΔH = {} kJ, ΔS = {} J/K (25 °C values, taken as constant)",
            sig(dh, 4),
            sig(ds, 4)
        ),
        format!(
            "ΔG = ΔH − TΔS = {} − {} × {} ÷ 1000 = {} kJ",
            sig(dh, 4),
            sig(temperature_k, 4),
            sig(ds, 4),
            sig(dg, 4)
        ),
        format!("ln K = −ΔG ÷ RT = {}", sig(ln_k, 4)),
    ];
    if ln_k.abs() < 690.0 {
        working.push(format!("K = {}", sig(det_math::exp(ln_k), 3)));
    }
    working.push(format!(
        "At equilibrium the reaction has run {} mol {}.",
        sig(x.abs(), 4),
        if x >= 0.0 { "forwards" } else { "backwards" }
    ));
    for (t, n) in terms.iter().zip(&moles) {
        working.push(format!("{}: {} mol", t.formula, sig(*n, 4)));
    }
    Ok(Equilibrium {
        dh_kj: dh,
        ds_j_k: ds,
        dg_kj: dg,
        ln_k,
        extent_mol: x,
        moles,
        mole_fractions,
        working,
    })
}

/// Which way a change pushes the equilibrium, from two solved states: the
/// change in moles of the first product.
#[must_use]
pub fn shift(before: &Equilibrium, after: &Equilibrium, first_product: usize) -> &'static str {
    let d = after.moles[first_product] - before.moles[first_product];
    let scale = before.moles.iter().sum::<f64>().max(1e-12);
    if d.abs() < 1e-6 * scale {
        "no shift"
    } else if d > 0.0 {
        "shifts towards the products"
    } else {
        "shifts towards the reactants"
    }
}

/// Arrhenius rate constant: k = A e^(−Ea/RT).
#[must_use]
pub fn arrhenius(a: f64, ea_j_mol: f64, temperature_k: f64) -> f64 {
    a * det_math::exp(-ea_j_mol / (R * temperature_k))
}

/// How many times faster a reaction runs at `t2` than at `t1`.
#[must_use]
pub fn rate_ratio(ea_j_mol: f64, t1_k: f64, t2_k: f64) -> f64 {
    det_math::exp(ea_j_mol / R * (1.0 / t1_k - 1.0 / t2_k))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Database {
        Database::builtin().unwrap()
    }

    #[test]
    fn haber_ammonia_favours_low_temperature_and_high_pressure() {
        let db = db();
        let e = Equation::parse("N2(g) + 3 H2(g) -> 2 NH3(g)").unwrap();
        let a = solve(&db, &e, &[1.0, 3.0, 0.0], 298.15, 100_000.0).unwrap();
        // ΔH ≈ −91.9 kJ, ΔS ≈ −198 J/K, ΔG ≈ −32.8 kJ at 25 °C.
        assert!((a.dh_kj + 91.9).abs() < 0.5, "{}", a.dh_kj);
        assert!((a.ds_j_k + 198.1).abs() < 1.0, "{}", a.ds_j_k);
        assert!((a.dg_kj + 32.8).abs() < 0.5, "{}", a.dg_kj);
        let hot = solve(&db, &e, &[1.0, 3.0, 0.0], 723.0, 100_000.0).unwrap();
        let hot_squeezed = solve(&db, &e, &[1.0, 3.0, 0.0], 723.0, 20_000_000.0).unwrap();
        assert!(hot.moles[2] < a.moles[2]);
        assert!(hot_squeezed.moles[2] > hot.moles[2]);
        assert_eq!(shift(&hot, &hot_squeezed, 2), "shifts towards the products");
        // Atoms are conserved.
        let n_atoms = 2.0 * hot_squeezed.moles[0] + hot_squeezed.moles[2];
        assert!((n_atoms - 2.0).abs() < 1e-9);
    }

    #[test]
    fn nitrogen_dioxide_dimer_is_brown_when_hot() {
        let db = db();
        let e = Equation::parse("2 NO2(g) -> N2O4(g)").unwrap();
        let cold = solve(&db, &e, &[1.0, 0.0], 273.15, 101_325.0).unwrap();
        let hot = solve(&db, &e, &[1.0, 0.0], 373.15, 101_325.0).unwrap();
        // More brown NO2 when hot.
        assert!(hot.mole_fractions[0] > cold.mole_fractions[0]);
        // Starting from the product side reaches the same state.
        let back = solve(&db, &e, &[0.0, 0.5], 373.15, 101_325.0).unwrap();
        assert!((back.mole_fractions[0] - hot.mole_fractions[0]).abs() < 1e-9);
        assert!(back.extent_mol < 0.0);
    }

    #[test]
    fn rate_roughly_doubles_every_ten_degrees_for_a_typical_reaction() {
        let r = rate_ratio(50_000.0, 298.15, 308.15);
        assert!((1.8..2.0).contains(&r), "{r}");
        assert!(arrhenius(1e10, 50_000.0, 310.0) > arrhenius(1e10, 50_000.0, 300.0));
    }

    #[test]
    fn refuses_liquids_and_unknowns() {
        let db = db();
        let e = Equation::parse("2 H2(g) + O2(g) -> 2 H2O(l)").unwrap();
        assert_eq!(
            solve(&db, &e, &[2.0, 1.0, 0.0], 298.15, 1e5),
            Err(EquilibriumError::NotGas("H2O".into()))
        );
    }
}
