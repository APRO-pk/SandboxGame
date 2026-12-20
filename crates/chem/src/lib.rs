//! Chemistry tables, built offline by `tools/tablegen/tablegen.py` and looked
//! up at runtime.
//!
//! Chemistry is lookup, not solve: nothing in this crate runs an equilibrium
//! solver during play. The tables give, for each propellant pair, mixture
//! ratio and chamber pressure, the characteristic velocity c* and the vacuum
//! specific impulse at several nozzle area ratios. Everything between grid
//! points is interpolated with plain arithmetic and `det_math`, so the same
//! engine gives the same numbers on every machine.

pub mod balance;
pub mod cells;
pub mod elements;
pub mod equilibrium;
pub mod formula;
pub mod perf;
pub mod stoich;
pub mod substances;

use sandbox_core::det_math;
use sandbox_core::hash::StateHasher;
use serde::Deserialize;

/// Standard gravity, used to turn exhaust speed into specific impulse, m/s².
pub const STANDARD_GRAVITY: f64 = 9.806_65;

/// The tables shipped with the game.
pub const BUILTIN_JSON: &str = include_str!("../../../assets/chem/propellants.json");

/// Specific impulse in seconds for an effective exhaust speed in m/s.
#[must_use]
pub fn isp_from_exhaust_speed(exhaust_speed: f64) -> f64 {
    exhaust_speed / STANDARD_GRAVITY
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct Exit {
    area_ratio: f64,
    exit_pressure_ratio: f64,
    isp_vacuum_s: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct Point {
    mixture_ratio: f64,
    chamber_pressure_pa: f64,
    chamber_temperature_k: f64,
    molar_mass_kg_per_kmol: f64,
    c_star_m_s: f64,
    isp_sea_level_optimum_s: f64,
    exits: Vec<Exit>,
}

/// One propellant pair's table.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Pair {
    pub id: String,
    pub name: String,
    pub mixture_ratios: Vec<f64>,
    points: Vec<Point>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct File {
    format: String,
    schema: u32,
    chamber_pressures_pa: Vec<f64>,
    area_ratios: Vec<f64>,
    pairs: Vec<Pair>,
}

/// All the propellant tables.
#[derive(Clone, Debug, PartialEq)]
pub struct Tables {
    chamber_pressures_pa: Vec<f64>,
    area_ratios: Vec<f64>,
    pub pairs: Vec<Pair>,
    content_hash: u64,
}

/// What an engine of one design gives, from the tables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Performance {
    pub chamber_temperature_k: f64,
    pub molar_mass_kg_per_kmol: f64,
    pub c_star_m_s: f64,
    pub isp_vacuum_s: f64,
    pub exit_pressure_ratio: f64,
    /// Ideal sea-level specific impulse of a nozzle sized for 1 atm, s.
    pub isp_sea_level_optimum_s: f64,
    chamber_pressure_pa: f64,
    area_ratio: f64,
}

impl Performance {
    /// Specific impulse at an ambient pressure, s: the vacuum value minus the
    /// pressure the air pushes back on the nozzle exit. Exit area per unit
    /// mass flow is area_ratio * c* / chamber pressure.
    #[must_use]
    pub fn isp_at(&self, ambient_pa: f64) -> f64 {
        let back = self.area_ratio * self.c_star_m_s * ambient_pa
            / (self.chamber_pressure_pa * STANDARD_GRAVITY);
        (self.isp_vacuum_s - back).max(0.0)
    }

    /// Exit pressure, Pa.
    #[must_use]
    pub fn exit_pressure_pa(&self) -> f64 {
        self.exit_pressure_ratio * self.chamber_pressure_pa
    }
}

/// Why a table or a lookup was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChemError {
    Malformed(String),
    UnknownPair(String),
    OutOfRange(&'static str),
}

/// Index below `x` in a sorted axis and the fraction towards the next, clamped.
fn locate(axis: &[f64], x: f64) -> (usize, f64) {
    let n = axis.len();
    if n < 2 || x <= axis[0] {
        return (0, 0.0);
    }
    if x >= axis[n - 1] {
        return (n - 2, 1.0);
    }
    let mut i = 0;
    while i + 2 < n && axis[i + 1] <= x {
        i += 1;
    }
    (i, (x - axis[i]) / (axis[i + 1] - axis[i]))
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

impl Tables {
    /// The tables built into the game.
    pub fn builtin() -> Result<Self, ChemError> {
        Self::parse(BUILTIN_JSON)
    }

    /// Reads and checks a table file.
    pub fn parse(json: &str) -> Result<Self, ChemError> {
        let f: File =
            serde_json::from_str(json).map_err(|e| ChemError::Malformed(e.to_string()))?;
        if f.format != "sandbox-propellants" || f.schema != 1 {
            return Err(ChemError::Malformed(format!(
                "{} schema {}",
                f.format, f.schema
            )));
        }
        let sorted = |v: &[f64]| v.windows(2).all(|w| w[0] < w[1]);
        if !sorted(&f.chamber_pressures_pa) || !sorted(&f.area_ratios) {
            return Err(ChemError::Malformed("axes must increase".into()));
        }
        for p in &f.pairs {
            if !sorted(&p.mixture_ratios)
                || p.points.len() != p.mixture_ratios.len() * f.chamber_pressures_pa.len()
            {
                return Err(ChemError::Malformed(format!("{}: grid", p.id)));
            }
            for (k, pt) in p.points.iter().enumerate() {
                let (i, j) = (
                    k / f.chamber_pressures_pa.len(),
                    k % f.chamber_pressures_pa.len(),
                );
                let finite = [
                    pt.c_star_m_s,
                    pt.chamber_temperature_k,
                    pt.isp_sea_level_optimum_s,
                ]
                .iter()
                .all(|v| v.is_finite() && *v > 0.0);
                if pt.mixture_ratio != p.mixture_ratios[i]
                    || pt.chamber_pressure_pa != f.chamber_pressures_pa[j]
                    || pt.exits.len() != f.area_ratios.len()
                    || !finite
                    || pt.exits.iter().zip(&f.area_ratios).any(|(e, a)| {
                        e.area_ratio != *a || !(e.isp_vacuum_s.is_finite() && e.isp_vacuum_s > 0.0)
                    })
                {
                    return Err(ChemError::Malformed(format!("{}: point {k}", p.id)));
                }
            }
        }
        let mut h = StateHasher::default();
        h.bytes(json.as_bytes());
        Ok(Tables {
            chamber_pressures_pa: f.chamber_pressures_pa,
            area_ratios: f.area_ratios,
            pairs: f.pairs,
            content_hash: h.finish(),
        })
    }

    /// Hash of the table file, stored in replays so a run is never re-checked
    /// against different chemistry.
    #[must_use]
    pub fn content_hash(&self) -> u64 {
        self.content_hash
    }

    /// The pair with this id.
    #[must_use]
    pub fn pair(&self, id: &str) -> Option<&Pair> {
        self.pairs.iter().find(|p| p.id == id)
    }

    /// Performance of an engine burning `pair` at mixture ratio `of`, chamber
    /// pressure `pc` (Pa) and nozzle area ratio `area_ratio`. Values outside
    /// the table are refused rather than extrapolated.
    pub fn engine(
        &self,
        pair: &str,
        of: f64,
        pc: f64,
        area_ratio: f64,
    ) -> Result<Performance, ChemError> {
        let p = self
            .pair(pair)
            .ok_or_else(|| ChemError::UnknownPair(pair.into()))?;
        let within = |axis: &[f64], x: f64| {
            axis.first().is_some_and(|a| x >= *a) && axis.last().is_some_and(|b| x <= *b)
        };
        if !within(&p.mixture_ratios, of) {
            return Err(ChemError::OutOfRange("mixture ratio"));
        }
        if !within(&self.chamber_pressures_pa, pc) {
            return Err(ChemError::OutOfRange("chamber pressure"));
        }
        if !within(&self.area_ratios, area_ratio) {
            return Err(ChemError::OutOfRange("area ratio"));
        }
        let (i, ti) = locate(&p.mixture_ratios, of);
        // Pressure and area ratio interpolate in logarithms: the gas behaves
        // smoothly in ln p, not in p.
        let ln_pc: Vec<f64> = self
            .chamber_pressures_pa
            .iter()
            .map(|v| det_math::ln(*v))
            .collect();
        let (j, tj) = locate(&ln_pc, det_math::ln(pc));
        let ln_eps: Vec<f64> = self.area_ratios.iter().map(|v| det_math::ln(*v)).collect();
        let (k, tk) = locate(&ln_eps, det_math::ln(area_ratio));
        let np = self.chamber_pressures_pa.len();
        let at = |a: usize, b: usize| &p.points[a * np + b];
        let bilinear = |f: &dyn Fn(&Point) -> f64| {
            let lo = lerp(f(at(i, j)), f(at(i, j + 1)), tj);
            let hi = lerp(f(at(i + 1, j)), f(at(i + 1, j + 1)), tj);
            lerp(lo, hi, ti)
        };
        let exit = |f: &dyn Fn(&Exit) -> f64| {
            bilinear(&|pt: &Point| lerp(f(&pt.exits[k]), f(&pt.exits[k + 1]), tk))
        };
        Ok(Performance {
            chamber_temperature_k: bilinear(&|pt| pt.chamber_temperature_k),
            molar_mass_kg_per_kmol: bilinear(&|pt| pt.molar_mass_kg_per_kmol),
            c_star_m_s: bilinear(&|pt| pt.c_star_m_s),
            isp_sea_level_optimum_s: bilinear(&|pt| pt.isp_sea_level_optimum_s),
            isp_vacuum_s: exit(&|e| e.isp_vacuum_s),
            // Exit pressure falls steeply with area ratio: interpolate its logarithm.
            exit_pressure_ratio: det_math::exp(exit(&|e| det_math::ln(e.exit_pressure_ratio))),
            chamber_pressure_pa: pc,
            area_ratio,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables() -> Tables {
        Tables::builtin().expect("built-in tables parse")
    }

    #[test]
    fn isp_of_a_kerosene_engine_is_in_range() {
        // 3,000 m/s is a typical kerosene and oxygen exhaust speed in vacuum.
        let isp = isp_from_exhaust_speed(3_000.0);
        assert!((280.0..350.0).contains(&isp), "isp = {isp} s");
    }

    /// Theoretical sea-level specific impulse at 1,000 psia (6.895 MPa),
    /// optimum expansion, shifting equilibrium: Sutton and Biblarz, Rocket
    /// Propulsion Elements, table 5-5. Within 1.5 %.
    #[test]
    fn matches_the_textbook_at_1000_psia() {
        let t = tables();
        for (pair, of, isp, tc) in [
            ("lox_lh2", 4.0, 391.0, 2_999.0),
            ("lox_methane", 3.2, 311.0, 3_526.0),
            ("lox_kerosene", 2.56, 300.0, 3_676.0),
            ("n2o4_hydrazine", 1.36, 292.0, 3_258.0),
        ] {
            let p = t.engine(pair, of, 6.895e6, 10.0).unwrap();
            let got = p.isp_sea_level_optimum_s;
            assert!(
                (got - isp).abs() / isp < 0.015,
                "{pair}: {got:.1} s against {isp} s"
            );
            assert!(
                (p.chamber_temperature_k - tc).abs() / tc < 0.03,
                "{pair}: Tc {:.0} K against {tc} K",
                p.chamber_temperature_k
            );
        }
    }

    #[test]
    fn hydrogen_beats_methane_beats_kerosene_in_vacuum() {
        let t = tables();
        let isp = |pair, of| t.engine(pair, of, 7.0e6, 50.0).unwrap().isp_vacuum_s;
        let (h, m, k) = (
            isp("lox_lh2", 5.5),
            isp("lox_methane", 3.4),
            isp("lox_kerosene", 2.6),
        );
        assert!(h > m && m > k, "{h} {m} {k}");
        assert!(
            (420.0..480.0).contains(&h)
                && (340.0..390.0).contains(&m)
                && (320.0..370.0).contains(&k)
        );
    }

    #[test]
    fn a_bigger_nozzle_helps_in_vacuum_and_hurts_at_sea_level() {
        let t = tables();
        let small = t.engine("lox_kerosene", 2.4, 10.0e6, 10.0).unwrap();
        let big = t.engine("lox_kerosene", 2.4, 10.0e6, 100.0).unwrap();
        assert!(big.isp_vacuum_s > small.isp_vacuum_s);
        assert!(big.isp_at(101_325.0) < small.isp_at(101_325.0));
        assert!(big.exit_pressure_pa() < small.exit_pressure_pa());
        // In vacuum nothing pushes back on the exit.
        assert!(small.isp_at(0.0) == small.isp_vacuum_s);
    }

    #[test]
    fn grid_points_come_back_exactly() {
        let t = tables();
        let p = t.engine("lox_methane", 3.0, 10.0e6, 25.0).unwrap();
        let raw = &t.pair("lox_methane").unwrap().points[2 * 5 + 3];
        assert_eq!(p.c_star_m_s, raw.c_star_m_s);
        assert_eq!(p.isp_vacuum_s, raw.exits[2].isp_vacuum_s);
    }

    #[test]
    fn outside_the_table_is_refused() {
        let t = tables();
        assert_eq!(
            t.engine("lox_lh2", 9.0, 7.0e6, 50.0),
            Err(ChemError::OutOfRange("mixture ratio"))
        );
        assert_eq!(
            t.engine("lox_lh2", 5.0, 1.0e5, 50.0),
            Err(ChemError::OutOfRange("chamber pressure"))
        );
        assert_eq!(
            t.engine("lox_lh2", 5.0, 7.0e6, 500.0),
            Err(ChemError::OutOfRange("area ratio"))
        );
        assert_eq!(
            t.engine("unobtainium", 5.0, 7.0e6, 50.0),
            Err(ChemError::UnknownPair("unobtainium".into()))
        );
    }

    #[test]
    fn a_broken_file_is_refused() {
        assert!(matches!(Tables::parse("{}"), Err(ChemError::Malformed(_))));
        let bad = BUILTIN_JSON.replacen("\"schema\": 1", "\"schema\": 9", 1);
        assert!(matches!(Tables::parse(&bad), Err(ChemError::Malformed(_))));
    }

    /// Pinned to the bit. These changed in the last bit of c* when JSON
    /// floats started being parsed exactly (serde_json `float_roundtrip`):
    /// the table's numbers are now read as the nearest double, as written.
    #[test]
    fn lookups_are_pinned() {
        let t = tables();
        let p = t.engine("lox_kerosene", 2.33, 8.1e6, 33.0).unwrap();
        let bits = [p.c_star_m_s, p.isp_vacuum_s, p.isp_at(50_000.0)].map(f64::to_bits);
        assert_eq!(
            bits,
            [
                0x409c_30a5_b2d1_b0fd,
                0x4075_c2c7_19ed_c96e,
                0x4073_6b29_39f2_95fe
            ],
            "{bits:#018x?}"
        );
    }
}
