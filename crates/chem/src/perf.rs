//! The substance editor's propellant estimator: what a fuel and oxidiser give
//! in a rocket engine, from their formulas and enthalpies of formation alone.
//!
//! This is a classroom approximation, and the panel says so:
//! - products follow a fixed rule (N → N₂, Al → Al₂O₃, Cl → HCl, then O goes
//!   to C as CO, then to H as H₂O, then CO → CO₂, the rest stays O₂; spare H
//!   is H₂ and spare C is soot);
//! - the flame temperature is where the products' enthalpy equals the
//!   reactants' (no heat lost), from NIST-JANAF enthalpy tables;
//! - the gas expands with the heat capacity it has in the chamber ("frozen").
//!
//! The built-in engine tables come from a full equilibrium code (Cantera); the
//! tests hold this estimate to those within stated tolerances.

use crate::stoich::sig;
use crate::substances::{R, Substance};
use crate::{ChemError, Exit, Pair, Performance, Point, STANDARD_GRAVITY, Tables};
use sandbox_core::det_math;

/// Temperatures of the enthalpy tables, K.
const TEMPS: [f64; 11] = [
    298.15, 500.0, 1000.0, 1500.0, 2000.0, 2500.0, 3000.0, 3500.0, 4000.0, 5000.0, 6000.0,
];

/// A combustion product.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Product {
    pub formula: &'static str,
    /// Enthalpy of formation, kJ/mol.
    pub hf: f64,
    /// g/mol.
    pub molar_mass: f64,
    /// A solid or liquid in the exhaust: it carries mass but no gas pressure.
    pub condensed: bool,
    /// H(T) − H(298.15 K), kJ/mol, at `TEMPS` (NIST-JANAF; Al₂O₃ includes
    /// melting at 2327 K, soot is graphite).
    pub dh: [f64; 11],
}

pub const H2O: Product = Product {
    formula: "H2O",
    hf: -241.826,
    molar_mass: 18.015,
    condensed: false,
    dh: [
        0.0, 6.925, 26.000, 48.151, 72.689, 98.964, 126.549, 154.768, 184.0, 241.9, 300.6,
    ],
};
pub const CO2: Product = Product {
    formula: "CO2",
    hf: -393.522,
    molar_mass: 44.009,
    condensed: false,
    dh: [
        0.0, 8.305, 33.397, 61.705, 91.439, 121.926, 152.853, 184.0, 215.0, 277.7, 341.0,
    ],
};
pub const CO: Product = Product {
    formula: "CO",
    hf: -110.527,
    molar_mass: 28.010,
    condensed: false,
    dh: [
        0.0, 5.931, 21.686, 38.850, 56.744, 74.985, 93.504, 112.2, 130.9, 168.8, 207.0,
    ],
};
pub const N2: Product = Product {
    formula: "N2",
    hf: 0.0,
    molar_mass: 28.014,
    condensed: false,
    dh: [
        0.0, 5.912, 21.460, 38.404, 56.137, 74.296, 92.715, 111.3, 130.0, 167.7, 205.7,
    ],
};
pub const H2: Product = Product {
    formula: "H2",
    hf: 0.0,
    molar_mass: 2.016,
    condensed: false,
    dh: [
        0.0, 5.883, 20.680, 36.290, 52.951, 70.596, 88.743, 107.4, 126.6, 166.2, 207.0,
    ],
};
pub const O2: Product = Product {
    formula: "O2",
    hf: 0.0,
    molar_mass: 31.998,
    condensed: false,
    dh: [
        0.0, 6.084, 22.707, 40.600, 59.199, 78.437, 98.098, 118.4, 138.9, 181.4, 225.0,
    ],
};
pub const HCL: Product = Product {
    formula: "HCl",
    hf: -92.31,
    molar_mass: 36.461,
    condensed: false,
    dh: [
        0.0, 5.9, 21.5, 38.7, 56.6, 75.0, 93.6, 112.3, 131.0, 169.0, 207.0,
    ],
};
pub const AL2O3: Product = Product {
    formula: "Al2O3",
    hf: -1675.7,
    molar_mass: 101.961,
    condensed: true,
    dh: [
        0.0, 19.0, 77.0, 142.0, 211.0, 401.0, 497.0, 593.0, 689.0, 881.0, 1073.0,
    ],
};
pub const SOOT: Product = Product {
    formula: "C",
    hf: 0.0,
    molar_mass: 12.011,
    condensed: true,
    dh: [
        0.0, 2.4, 11.8, 23.4, 35.5, 47.7, 60.0, 72.5, 85.0, 110.0, 135.0,
    ],
};

impl Product {
    fn segment(t: f64) -> usize {
        let mut i = 0;
        while i + 2 < TEMPS.len() && TEMPS[i + 1] <= t {
            i += 1;
        }
        i
    }

    /// H(T) − H(298), kJ/mol.
    #[must_use]
    pub fn sensible(&self, t: f64) -> f64 {
        let i = Self::segment(t);
        let f = (t - TEMPS[i]) / (TEMPS[i + 1] - TEMPS[i]);
        self.dh[i] + (self.dh[i + 1] - self.dh[i]) * f
    }

    /// Heat capacity, J/(mol K), as the slope of the table.
    #[must_use]
    pub fn cp(&self, t: f64) -> f64 {
        let i = Self::segment(t);
        (self.dh[i + 1] - self.dh[i]) * 1000.0 / (TEMPS[i + 1] - TEMPS[i])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PerfError {
    /// The estimator knows C, H, O, N, Al and Cl only.
    Element(&'static str),
    NoHeat,
    Range(&'static str),
}

impl core::fmt::Display for PerfError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PerfError::Element(s) => write!(
                f,
                "the estimator works with C, H, O, N, Al and Cl only, not {s}"
            ),
            PerfError::NoHeat => write!(
                f,
                "these substances give out no heat together, so they cannot drive an engine"
            ),
            PerfError::Range(what) => write!(f, "the {what} is out of range"),
        }
    }
}

/// Element moles for 1 kg of propellant.
fn elements(
    fuel: &Substance,
    oxidiser: Option<&Substance>,
    of: f64,
) -> Result<([f64; 6], f64), PerfError> {
    // C, H, O, N, Al, Cl by atomic number.
    const Z: [u8; 6] = [6, 1, 8, 7, 13, 17];
    let mut e = [0.0; 6];
    let mut h_react = 0.0;
    let mut add = |s: &Substance, kg: f64| -> Result<(), PerfError> {
        let n = kg * 1000.0 / s.molar_mass;
        h_react += n * s.record.dhf_kj_mol;
        for (z, count) in &s.counts {
            let Some(i) = Z.iter().position(|x| x == z) else {
                return Err(PerfError::Element(
                    crate::elements::ELEMENTS[usize::from(*z) - 1].symbol,
                ));
            };
            e[i] += n * f64::from(*count);
        }
        Ok(())
    };
    match oxidiser {
        Some(o) => {
            add(fuel, 1.0 / (1.0 + of))?;
            add(o, of / (1.0 + of))?;
        }
        None => add(fuel, 1.0)?,
    }
    Ok((e, h_react))
}

/// The products by the classroom rule, mol per kg.
fn products(e: [f64; 6]) -> Vec<(Product, f64)> {
    let [c, mut h, mut o, n, al, cl] = e;
    let mut out = Vec::new();
    let mut push = |p: Product, x: f64| {
        if x > 1e-12 {
            out.push((p, x));
        }
    };
    push(N2, n / 2.0);
    let hcl = cl.min(h);
    push(HCL, hcl);
    h -= hcl;
    let al2o3 = (al / 2.0).min(o / 3.0);
    push(AL2O3, al2o3);
    o -= 3.0 * al2o3;
    let co = c.min(o);
    o -= co;
    let h2o = (h / 2.0).min(o);
    o -= h2o;
    h -= 2.0 * h2o;
    let co2 = co.min(o);
    o -= co2;
    push(CO, co - co2);
    push(CO2, co2);
    push(H2O, h2o);
    push(H2, h / 2.0);
    push(O2, o / 2.0);
    push(SOOT, c - co);
    out
}

/// The estimate for one propellant mix.
#[derive(Clone, Debug, PartialEq)]
pub struct Estimate {
    pub flame_temperature_k: f64,
    /// Products, mol per kg of propellant.
    pub products: Vec<(&'static str, f64)>,
    /// Mean molar mass of the exhaust (condensed mass included), g/mol.
    pub molar_mass: f64,
    pub gamma: f64,
    pub c_star_m_s: f64,
    pub isp_vacuum_s: f64,
    pub exit_pressure_ratio: f64,
    pub isp_sea_level_optimum_s: f64,
    pub working: Vec<String>,
}

/// Mach number for an area ratio on the supersonic side, by bisection.
fn exit_mach(gamma: f64, area_ratio: f64) -> f64 {
    let g1 = (gamma + 1.0) / (2.0 * (gamma - 1.0));
    let ratio = |m: f64| {
        det_math::pow(
            2.0 / (gamma + 1.0) * (1.0 + 0.5 * (gamma - 1.0) * m * m),
            g1,
        ) / m
    };
    let (mut a, mut b) = (1.0, 60.0);
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if ratio(m) < area_ratio {
            a = m;
        } else {
            b = m;
        }
    }
    0.5 * (a + b)
}

/// Estimates a propellant at mixture ratio `of` (oxidiser to fuel by mass;
/// ignored without an oxidiser), chamber pressure `pc` (Pa) and nozzle area
/// ratio `area_ratio`.
pub fn estimate(
    fuel: &Substance,
    oxidiser: Option<&Substance>,
    of: f64,
    pc: f64,
    area_ratio: f64,
) -> Result<Estimate, PerfError> {
    if oxidiser.is_some() && !(of.is_finite() && of > 0.0 && of < 100.0) {
        return Err(PerfError::Range("mixture ratio"));
    }
    if !(pc > 101_325.0 && pc < 1e8) {
        return Err(PerfError::Range("chamber pressure"));
    }
    if !(1.5..=1000.0).contains(&area_ratio) {
        return Err(PerfError::Range("area ratio"));
    }
    let (e, h_react) = elements(fuel, oxidiser, of)?;
    let prods = products(e);
    let enthalpy = |t: f64| -> f64 { prods.iter().map(|(p, n)| n * (p.hf + p.sensible(t))).sum() };
    if enthalpy(298.15) >= h_react {
        return Err(PerfError::NoHeat);
    }
    let (mut a, mut b) = (298.15, 6000.0);
    for _ in 0..100 {
        let m = 0.5 * (a + b);
        if enthalpy(m) < h_react {
            a = m;
        } else {
            b = m;
        }
    }
    let tc = 0.5 * (a + b);
    let gas_mol: f64 = prods
        .iter()
        .filter(|(p, _)| !p.condensed)
        .map(|(_, n)| n)
        .sum();
    // Per kg: gas constant of the mixture and its heat capacity.
    let r_mass = R * gas_mol;
    let cp_mass: f64 = prods.iter().map(|(p, n)| n * p.cp(tc)).sum();
    let gamma = cp_mass / (cp_mass - r_mass);
    let big_gamma =
        gamma.sqrt() * det_math::pow(2.0 / (gamma + 1.0), (gamma + 1.0) / (2.0 * (gamma - 1.0)));
    let c_star = (r_mass * tc).sqrt() / big_gamma;
    let k = (gamma - 1.0) / gamma;
    let speed = |pressure_ratio: f64| {
        (2.0 / k * r_mass * tc * (1.0 - det_math::pow(pressure_ratio, k))).sqrt()
    };
    let me = exit_mach(gamma, area_ratio);
    let pe = det_math::pow(1.0 + 0.5 * (gamma - 1.0) * me * me, -1.0 / k);
    let isp_vac = (speed(pe) + pe * area_ratio * c_star) / STANDARD_GRAVITY;
    let isp_sl = speed(101_325.0 / pc) / STANDARD_GRAVITY;
    let molar_mass = 1000.0 / gas_mol;
    let mut working = vec![
        format!("Reactants: {} kJ per kg (from ΔHf)", sig(h_react, 4)),
        format!(
            "Products per kg: {}",
            prods
                .iter()
                .map(|(p, n)| format!("{} mol {}", sig(*n, 3), p.formula))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        format!("Flame temperature, no heat lost: {} K", sig(tc, 4)),
        format!(
            "Exhaust: {} g per mol of gas, γ = {}",
            sig(molar_mass, 4),
            sig(gamma, 4)
        ),
        format!("c* = √(RT/M) ÷ Γ(γ) = {} m/s", sig(c_star, 4)),
        format!(
            "Nozzle area ratio {}: exit Mach {}, exit pressure {} of chamber",
            sig(area_ratio, 3),
            sig(me, 3),
            sig(pe, 3)
        ),
        format!(
            "Isp in vacuum = {} s; at sea level, best nozzle = {} s",
            sig(isp_vac, 4),
            sig(isp_sl, 4)
        ),
    ];
    if tc > 3_300.0 {
        working.push(
            "Above about 3,300 K real exhaust splits apart and takes back heat; this estimate leaves that out, so it reads high."
                .into(),
        );
    }
    Ok(Estimate {
        flame_temperature_k: tc,
        products: prods.iter().map(|(p, n)| (p.formula, *n)).collect(),
        molar_mass,
        gamma,
        c_star_m_s: c_star,
        isp_vacuum_s: isp_vac,
        exit_pressure_ratio: pe,
        isp_sea_level_optimum_s: isp_sl,
        working,
    })
}

/// Oxidiser-to-fuel mass ratio that burns everything to CO₂, H₂O, N₂, Al₂O₃
/// and HCl with nothing left over.
pub fn stoichiometric_ratio(fuel: &Substance, oxidiser: &Substance) -> Result<f64, PerfError> {
    let (f, _) = elements(fuel, None, 0.0)?;
    let (o, _) = elements(oxidiser, None, 0.0)?;
    // Oxygen needed minus oxygen held, per kg.
    let need = |e: [f64; 6]| 2.0 * e[0] + 0.5 * (e[1] - e[5]) + 1.5 * e[4] - e[2];
    let (nf, no) = (need(f), need(o));
    if nf <= 0.0 || no >= 0.0 {
        return Err(PerfError::NoHeat);
    }
    Ok(nf / -no)
}

impl Tables {
    /// A table for a propellant made in the lab, built by the estimator on
    /// the same pressure and area-ratio grid as the built-in pairs, from half
    /// to just over the stoichiometric mixture.
    pub fn custom_pair(
        &self,
        id: &str,
        name: &str,
        fuel: &Substance,
        oxidiser: &Substance,
    ) -> Result<Pair, PerfError> {
        let st = stoichiometric_ratio(fuel, oxidiser)?;
        let mixture_ratios: Vec<f64> = [0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1]
            .iter()
            .map(|k| k * st)
            .collect();
        let mut points = Vec::new();
        for of in &mixture_ratios {
            for pc in &self.chamber_pressures_pa {
                let mut exits = Vec::new();
                let mut base = None;
                for eps in &self.area_ratios {
                    let e = estimate(fuel, Some(oxidiser), *of, *pc, *eps)?;
                    exits.push(Exit {
                        area_ratio: *eps,
                        exit_pressure_ratio: e.exit_pressure_ratio,
                        isp_vacuum_s: e.isp_vacuum_s,
                    });
                    base.get_or_insert(e);
                }
                let e = base.ok_or(PerfError::Range("area ratio"))?;
                points.push(Point {
                    mixture_ratio: *of,
                    chamber_pressure_pa: *pc,
                    chamber_temperature_k: e.flame_temperature_k,
                    molar_mass_kg_per_kmol: e.molar_mass,
                    c_star_m_s: e.c_star_m_s,
                    isp_sea_level_optimum_s: e.isp_sea_level_optimum_s,
                    exits,
                });
            }
        }
        Ok(Pair {
            id: id.into(),
            name: name.into(),
            mixture_ratios,
            points,
        })
    }

    /// These tables with one more pair. The content hash changes with it, so
    /// a replay records which chemistry it flew.
    pub fn with_pair(&self, pair: Pair) -> Result<Tables, ChemError> {
        if self.pair(&pair.id).is_some() {
            return Err(ChemError::Malformed(format!("{} already exists", pair.id)));
        }
        let mut h = sandbox_core::hash::StateHasher::default();
        h.u64(self.content_hash);
        h.bytes(pair.id.as_bytes());
        for p in &pair.points {
            for v in [
                p.mixture_ratio,
                p.chamber_pressure_pa,
                p.chamber_temperature_k,
                p.c_star_m_s,
            ] {
                h.f64(v);
            }
            for e in &p.exits {
                h.f64(e.isp_vacuum_s);
            }
        }
        let mut t = self.clone();
        t.pairs.push(pair);
        t.content_hash = h.finish();
        Ok(t)
    }
}

/// The estimate as an engine `Performance`, for the side-by-side panel.
impl From<(&Estimate, f64, f64)> for Performance {
    fn from((e, pc, area_ratio): (&Estimate, f64, f64)) -> Self {
        Performance {
            chamber_temperature_k: e.flame_temperature_k,
            molar_mass_kg_per_kmol: e.molar_mass,
            c_star_m_s: e.c_star_m_s,
            isp_vacuum_s: e.isp_vacuum_s,
            exit_pressure_ratio: e.exit_pressure_ratio,
            isp_sea_level_optimum_s: e.isp_sea_level_optimum_s,
            chamber_pressure_pa: pc,
            area_ratio,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::substances::Database;

    fn worst(pair: &str, fuel: &str, ox: &str) -> (f64, f64, f64) {
        let db = Database::builtin().unwrap();
        let t = Tables::builtin().unwrap();
        let (f, o) = (db.get(fuel).unwrap(), db.get(ox).unwrap());
        let (mut isp, mut cs, mut sl) = (0.0f64, 0.0f64, 0.0f64);
        for of in t.pair(pair).unwrap().mixture_ratios.clone() {
            for pc in [2e6, 6.895e6, 2e7] {
                for eps in [5.0, 25.0, 100.0] {
                    let e = estimate(f, Some(o), of, pc, eps).unwrap();
                    let r = t.engine(pair, of, pc, eps).unwrap();
                    isp = isp.max((e.isp_vacuum_s / r.isp_vacuum_s - 1.0).abs());
                    cs = cs.max((e.c_star_m_s / r.c_star_m_s - 1.0).abs());
                    sl =
                        sl.max((e.isp_sea_level_optimum_s / r.isp_sea_level_optimum_s - 1.0).abs());
                    assert!(
                        e.flame_temperature_k >= r.chamber_temperature_k - 1.0,
                        "{pair} {of}: reads low"
                    );
                }
            }
        }
        (isp, cs, sl)
    }

    /// The estimate against the equilibrium tables over every mixture ratio,
    /// three pressures and three nozzles. The panel states these limits.
    #[test]
    fn stays_close_to_the_equilibrium_tables() {
        for (pair, fuel, ox) in [
            ("lox_lh2", "liquid_hydrogen", "liquid_oxygen"),
            ("lox_methane", "liquid_methane", "liquid_oxygen"),
            ("lox_kerosene", "kerosene", "liquid_oxygen"),
            ("n2o4_hydrazine", "hydrazine", "nto_liquid"),
        ] {
            let (isp, cs, sl) = worst(pair, fuel, ox);
            assert!(
                isp < 0.10 && sl < 0.10 && cs < 0.12,
                "{pair}: Isp {isp}, c* {cs}, sea level {sl}"
            );
        }
    }

    /// At the mixtures real engines run, within 3 %.
    #[test]
    fn close_at_working_mixtures() {
        let db = Database::builtin().unwrap();
        let t = Tables::builtin().unwrap();
        for (pair, fuel, ox, of) in [
            ("lox_lh2", "liquid_hydrogen", "liquid_oxygen", 6.0),
            ("lox_methane", "liquid_methane", "liquid_oxygen", 3.4),
            ("lox_kerosene", "kerosene", "liquid_oxygen", 2.56),
            ("n2o4_hydrazine", "hydrazine", "nto_liquid", 1.36),
        ] {
            let e = estimate(db.get(fuel).unwrap(), db.get(ox), of, 6.895e6, 50.0).unwrap();
            let r = t.engine(pair, of, 6.895e6, 50.0).unwrap();
            let d = (e.isp_vacuum_s / r.isp_vacuum_s - 1.0).abs();
            assert!(d < 0.03, "{pair}: {d}");
        }
    }

    #[test]
    fn stoichiometric_ratios_are_the_textbook_ones() {
        let db = Database::builtin().unwrap();
        let lox = db.get("liquid_oxygen").unwrap();
        let st = |f: &str| stoichiometric_ratio(db.get(f).unwrap(), lox).unwrap();
        assert!((st("liquid_hydrogen") - 7.94).abs() < 0.01);
        assert!((st("liquid_methane") - 3.99).abs() < 0.01);
        assert!((st("kerosene") - 3.40).abs() < 0.01, "{}", st("kerosene"));
    }

    #[test]
    fn a_lab_propellant_flies_through_the_same_lookup() {
        let db = Database::builtin().unwrap();
        let t = Tables::builtin().unwrap();
        let pair = t
            .custom_pair(
                "lab_ethanol_lox",
                "Ethanol and oxygen",
                db.get("ethanol").unwrap(),
                db.get("liquid_oxygen").unwrap(),
            )
            .unwrap();
        let t2 = t.with_pair(pair).unwrap();
        assert_ne!(t2.content_hash(), t.content_hash());
        let of = 1.5;
        let p = t2.engine("lab_ethanol_lox", of, 6.895e6, 25.0).unwrap();
        // Ethanol and oxygen, like the V-2's fuel: about 280 s at sea level
        // and 320–350 s in vacuum.
        assert!(
            (260.0..300.0).contains(&p.isp_sea_level_optimum_s),
            "{}",
            p.isp_sea_level_optimum_s
        );
        assert!(
            (310.0..360.0).contains(&p.isp_vacuum_s),
            "{}",
            p.isp_vacuum_s
        );
        assert!(
            t2.with_pair(t2.pair("lab_ethanol_lox").unwrap().clone())
                .is_err()
        );
    }

    #[test]
    fn refuses_what_it_cannot_do() {
        let db = Database::builtin().unwrap();
        let lox = db.get("liquid_oxygen");
        let xe = db.get("xenon").unwrap();
        assert_eq!(
            estimate(xe, lox, 1.0, 7e6, 50.0),
            Err(PerfError::Element("Xe"))
        );
        let water = db.get("water").unwrap();
        assert_eq!(estimate(water, lox, 1.0, 7e6, 50.0), Err(PerfError::NoHeat));
        // Aluminium makes solid alumina in the exhaust.
        let ap = db.get("ammonium_perchlorate").unwrap();
        let e = estimate(db.get("aluminium").unwrap(), Some(ap), 4.0, 7e6, 25.0).unwrap();
        assert!(e.products.iter().any(|(f, _)| *f == "Al2O3"));
    }
}
