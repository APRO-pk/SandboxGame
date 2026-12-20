//! Level 2 of the lab ("Calculate", Classes 9–10): equations, moles, the
//! limiting reagent, yield, heat of reaction and gas volume. Every result
//! carries its working as lines of text, so the panel can show how each number
//! was reached (spec: "every result shows the balanced equation and the
//! working").

use crate::balance::{BalanceError, balance};
use crate::formula::{Counts, FormulaError, hill, parse};
use crate::substances::{Database, R, State, Substance};

/// One side of an equation entry: a coefficient and a formula, with an
/// optional state such as `(g)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Term {
    pub coefficient: u32,
    pub formula: String,
    pub state: Option<State>,
    pub counts: Counts,
}

/// An equation as a student typed it.
#[derive(Clone, Debug, PartialEq)]
pub struct Equation {
    pub reactants: Vec<Term>,
    pub products: Vec<Term>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum EquationError {
    NoArrow,
    EmptySide,
    Formula(String, FormulaError),
    Balance(BalanceError),
}

impl core::fmt::Display for EquationError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            EquationError::NoArrow => write!(f, "an equation needs an arrow, such as ->"),
            EquationError::EmptySide => write!(f, "both sides of the equation need a substance"),
            EquationError::Formula(t, e) => write!(f, "{t}: {e}"),
            EquationError::Balance(e) => write!(f, "{e}"),
        }
    }
}

fn parse_term(text: &str) -> Result<Term, EquationError> {
    let t = text.trim();
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    let (coefficient, rest) = if digits > 0 {
        (
            t[..digits].parse::<u32>().unwrap_or(1).max(1),
            t[digits..].trim_start(),
        )
    } else {
        (1, t)
    };
    let (formula, state) = match rest.rfind('(') {
        Some(i) if rest.ends_with(')') => match &rest[i..] {
            "(s)" => (&rest[..i], Some(State::Solid)),
            "(l)" => (&rest[..i], Some(State::Liquid)),
            "(g)" => (&rest[..i], Some(State::Gas)),
            "(aq)" => (&rest[..i], Some(State::Aqueous)),
            _ => (rest, None),
        },
        _ => (rest, None),
    };
    let formula = formula.trim();
    let counts = parse(formula).map_err(|e| EquationError::Formula(formula.to_owned(), e))?;
    Ok(Term {
        coefficient,
        formula: formula.to_owned(),
        state,
        counts,
    })
}

impl Equation {
    /// Reads `CH4 + 2O2 -> CO2 + 2H2O`; the arrow may be `->`, `→` or `=`.
    pub fn parse(text: &str) -> Result<Self, EquationError> {
        let (l, r) = ["->", "→", "⟶", "="]
            .iter()
            .find_map(|a| text.split_once(a))
            .ok_or(EquationError::NoArrow)?;
        let side = |s: &str| -> Result<Vec<Term>, EquationError> {
            let terms: Vec<&str> = s
                .split(" + ")
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .collect();
            if terms.is_empty() {
                return Err(EquationError::EmptySide);
            }
            terms.into_iter().map(parse_term).collect()
        };
        Ok(Equation {
            reactants: side(l)?,
            products: side(r)?,
        })
    }

    fn atoms(terms: &[Term]) -> Counts {
        let mut out = Counts::new();
        for t in terms {
            for (z, n) in &t.counts {
                *out.entry(*z).or_insert(0) += n * t.coefficient;
            }
        }
        out
    }

    /// Whether atoms are conserved with the coefficients as typed.
    #[must_use]
    pub fn is_balanced(&self) -> bool {
        Self::atoms(&self.reactants) == Self::atoms(&self.products)
    }

    /// Which elements are out, as "C: 1 left, 2 right" lines. Empty when
    /// balanced.
    #[must_use]
    pub fn imbalance(&self) -> Vec<String> {
        let (l, r) = (Self::atoms(&self.reactants), Self::atoms(&self.products));
        let mut zs: Vec<u8> = l.keys().chain(r.keys()).copied().collect();
        zs.sort_unstable();
        zs.dedup();
        zs.into_iter()
            .filter(|z| l.get(z) != r.get(z))
            .map(|z| {
                let sym = crate::elements::ELEMENTS[usize::from(z) - 1].symbol;
                format!(
                    "{sym}: {} on the left, {} on the right",
                    l.get(&z).unwrap_or(&0),
                    r.get(&z).unwrap_or(&0)
                )
            })
            .collect()
    }

    /// The same equation with the smallest whole-number coefficients that
    /// balance it.
    pub fn balanced(&self) -> Result<Equation, EquationError> {
        let f = |ts: &[Term]| ts.iter().map(|t| t.formula.clone()).collect::<Vec<_>>();
        let (lf, rf) = (f(&self.reactants), f(&self.products));
        let lr: Vec<&str> = lf.iter().map(String::as_str).collect();
        let rr: Vec<&str> = rf.iter().map(String::as_str).collect();
        let c = balance(&lr, &rr).map_err(EquationError::Balance)?;
        let mut out = self.clone();
        for (t, k) in out
            .reactants
            .iter_mut()
            .chain(out.products.iter_mut())
            .zip(c)
        {
            t.coefficient = k;
        }
        Ok(out)
    }

    /// The equation written out, e.g. `CH4 + 2 O2 → CO2 + 2 H2O`.
    #[must_use]
    pub fn text(&self) -> String {
        let side = |ts: &[Term]| {
            ts.iter()
                .map(|t| {
                    let s = t
                        .state
                        .map(|s| format!("({})", s.symbol()))
                        .unwrap_or_default();
                    if t.coefficient == 1 {
                        format!("{}{s}", t.formula)
                    } else {
                        format!("{} {}{s}", t.coefficient, t.formula)
                    }
                })
                .collect::<Vec<_>>()
                .join(" + ")
        };
        format!("{} → {}", side(&self.reactants), side(&self.products))
    }
}

/// Finds the database entry for a term: same formula (in Hill order), the
/// typed state if given, else the state at 25 °C.
#[must_use]
pub fn lookup<'a>(db: &'a Database, term: &Term) -> Option<&'a Substance> {
    let h = hill(&term.counts);
    let mut matches = db.substances.iter().filter(|s| s.hill() == h);
    match term.state {
        Some(st) => db
            .substances
            .iter()
            .filter(|s| s.hill() == h)
            .find(|s| s.record.state == st),
        None => matches.next(),
    }
}

/// Rounds for display to `sig` significant figures without trig or logs that
/// differ by machine.
#[must_use]
pub fn sig(x: f64, sig: usize) -> String {
    if x == 0.0 || !x.is_finite() {
        return format!("{x}");
    }
    let mut mag = 0i32;
    let mut a = x.abs();
    while a >= 10.0 {
        a /= 10.0;
        mag += 1;
    }
    while a < 1.0 {
        a *= 10.0;
        mag -= 1;
    }
    let decimals = (i32::try_from(sig).unwrap_or(3) - 1 - mag).max(0);
    format!("{x:.*}", usize::try_from(decimals).unwrap_or(0))
}

/// One reactant or product in a worked result.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub formula: String,
    pub mol: f64,
    pub grams: f64,
    /// Litres at the reaction's temperature and pressure, for gases.
    pub litres: Option<f64>,
}

/// A worked level 2 result.
#[derive(Clone, Debug, PartialEq)]
pub struct Worked {
    pub equation: String,
    /// Index of the limiting reactant.
    pub limiting: usize,
    /// Moles of reaction ("extent"): how many times the equation runs.
    pub extent_mol: f64,
    pub used: Vec<Line>,
    pub left_over: Vec<Line>,
    pub made: Vec<Line>,
    /// Heat of reaction per mole of equation, kJ (negative gives out heat).
    pub dh_kj_per_mol: Option<f64>,
    /// Heat for the amounts used, kJ.
    pub heat_kj: Option<f64>,
    /// Actual yield as a fraction of the theoretical, when given.
    pub yield_fraction: Option<f64>,
    pub working: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WorkError {
    Equation(EquationError),
    NotBalanced(Vec<String>),
    Amounts,
}

impl core::fmt::Display for WorkError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            WorkError::Equation(e) => write!(f, "{e}"),
            WorkError::NotBalanced(v) => {
                write!(f, "the equation is not balanced ({})", v.join("; "))
            }
            WorkError::Amounts => write!(f, "give a positive mass for every reactant"),
        }
    }
}

/// Conditions for gas volumes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conditions {
    pub temperature_k: f64,
    pub pressure_pa: f64,
}

impl Default for Conditions {
    fn default() -> Self {
        Conditions {
            temperature_k: 298.15,
            pressure_pa: 101_325.0,
        }
    }
}

fn is_gas(db: &Database, t: &Term) -> bool {
    t.state == Some(State::Gas)
        || (t.state.is_none() && lookup(db, t).is_some_and(|s| s.record.state == State::Gas))
}

/// Works a balanced equation for the given reactant masses (grams, in the
/// order of the reactants). `actual_g` is the mass of the first product a
/// student measured, for percentage yield.
pub fn work(
    db: &Database,
    eq: &Equation,
    grams: &[f64],
    cond: Conditions,
    actual_g: Option<f64>,
) -> Result<Worked, WorkError> {
    if !eq.is_balanced() {
        return Err(WorkError::NotBalanced(eq.imbalance()));
    }
    if grams.len() != eq.reactants.len() || grams.iter().any(|g| !(g.is_finite() && *g > 0.0)) {
        return Err(WorkError::Amounts);
    }
    let mut working = vec![format!("Equation: {}", eq.text())];
    let mm = |t: &Term| crate::formula::molar_mass(&t.counts);
    let mut limiting = 0;
    let mut extent = f64::INFINITY;
    for (i, (t, g)) in eq.reactants.iter().zip(grams).enumerate() {
        let m = mm(t);
        let n = g / m;
        let runs = n / f64::from(t.coefficient);
        working.push(format!(
            "{}: {} g ÷ {} g/mol = {} mol; ÷ {} = {} runs of the equation",
            t.formula,
            sig(*g, 4),
            sig(m, 5),
            sig(n, 4),
            t.coefficient,
            sig(runs, 4)
        ));
        if runs < extent {
            extent = runs;
            limiting = i;
        }
    }
    working.push(format!(
        "Limiting reagent: {}, the fewest runs ({} mol of reaction).",
        eq.reactants[limiting].formula,
        sig(extent, 4)
    ));
    let vol = |n: f64| n * R * cond.temperature_k / cond.pressure_pa * 1000.0;
    let line = |t: &Term, n: f64| Line {
        formula: t.formula.clone(),
        mol: n,
        grams: n * mm(t),
        litres: is_gas(db, t).then(|| vol(n)),
    };
    let mut used = Vec::new();
    let mut left_over = Vec::new();
    for (t, g) in eq.reactants.iter().zip(grams) {
        let n_used = extent * f64::from(t.coefficient);
        used.push(line(t, n_used));
        let n_left = g / mm(t) - n_used;
        if n_left > 1e-12 {
            left_over.push(line(t, n_left));
            working.push(format!(
                "{} left over: {} mol = {} g",
                t.formula,
                sig(n_left, 4),
                sig(n_left * mm(t), 4)
            ));
        }
    }
    let mut made = Vec::new();
    for t in &eq.products {
        let l = line(t, extent * f64::from(t.coefficient));
        let mut s = format!(
            "{} made: {} × {} = {} mol = {} g",
            t.formula,
            t.coefficient,
            sig(extent, 4),
            sig(l.mol, 4),
            sig(l.grams, 4)
        );
        if let Some(v) = l.litres {
            s += &format!(
                "; as gas at {} K and {} kPa, V = nRT/p = {} L",
                sig(cond.temperature_k, 4),
                sig(cond.pressure_pa / 1000.0, 4),
                sig(v, 4)
            );
        }
        working.push(s);
        made.push(l);
    }
    // Heat from enthalpies of formation, if every substance is known.
    let hf = |ts: &[Term]| -> Option<f64> {
        ts.iter()
            .map(|t| lookup(db, t).map(|s| f64::from(t.coefficient) * s.record.dhf_kj_mol))
            .sum()
    };
    let dh = match (hf(&eq.products), hf(&eq.reactants)) {
        (Some(p), Some(r)) => Some(p - r),
        _ => None,
    };
    let heat = dh.map(|d| d * extent);
    match (dh, heat) {
        (Some(d), Some(q)) => working.push(format!(
            "ΔH = ΣΔHf(products) − ΣΔHf(reactants) = {} kJ per mole of reaction; × {} mol = {} kJ ({})",
            sig(d, 4),
            sig(extent, 4),
            sig(q, 4),
            if q < 0.0 { "heat given out" } else { "heat taken in" }
        )),
        _ => working.push("ΔH: a substance is missing from the database, so the heat is not worked out.".into()),
    }
    let yield_fraction = match (actual_g, made.first()) {
        (Some(a), Some(p)) if p.grams > 0.0 => {
            let y = a / p.grams;
            working.push(format!(
                "Yield: {} g measured ÷ {} g expected = {} %",
                sig(a, 4),
                sig(p.grams, 4),
                sig(y * 100.0, 3)
            ));
            Some(y)
        }
        _ => None,
    };
    Ok(Worked {
        equation: eq.text(),
        limiting,
        extent_mol: extent,
        used,
        left_over,
        made,
        dh_kj_per_mol: dh,
        heat_kj: heat,
        yield_fraction,
        working,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Database {
        Database::builtin().unwrap()
    }

    #[test]
    fn parses_writes_and_balances() {
        let e = Equation::parse("CH4 + O2 -> CO2 + H2O").unwrap();
        assert!(!e.is_balanced());
        assert_eq!(
            e.imbalance(),
            vec![
                "H: 4 on the left, 2 on the right",
                "O: 2 on the left, 3 on the right"
            ]
        );
        let b = e.balanced().unwrap();
        assert_eq!(b.text(), "CH4 + 2 O2 → CO2 + 2 H2O");
        assert!(b.is_balanced());
        let s = Equation::parse("2H2(g) + O2(g) = 2H2O(l)").unwrap();
        assert!(s.is_balanced());
        assert_eq!(s.text(), "2 H2(g) + O2(g) → 2 H2O(l)");
        assert_eq!(Equation::parse("CH4 + O2"), Err(EquationError::NoArrow));
    }

    #[test]
    fn methane_burning_is_worked_out() {
        let db = db();
        let e = Equation::parse("CH4(g) + 2 O2(g) -> CO2(g) + 2 H2O(l)").unwrap();
        // 16 g methane with 100 g oxygen: methane runs out first.
        let w = work(&db, &e, &[16.0, 100.0], Conditions::default(), Some(40.0)).unwrap();
        assert_eq!(w.limiting, 0);
        assert!((w.extent_mol - 0.9973).abs() < 1e-3, "{}", w.extent_mol);
        assert!((w.made[0].grams - 43.89).abs() < 0.05);
        assert!(w.made[0].litres.is_some() && w.made[1].litres.is_none());
        // CO2 at 25 °C, 1 atm: about 24.5 L/mol.
        assert!((w.made[0].litres.unwrap() / w.made[0].mol - 24.47).abs() < 0.05);
        // ΔH = -393.5 + 2(-285.8) - (-74.6) ≈ -890 kJ/mol.
        let dh = w.dh_kj_per_mol.unwrap();
        assert!((dh + 890.4).abs() < 1.5, "{dh}");
        assert!(w.left_over.len() == 1 && w.left_over[0].formula == "O2");
        assert!((w.yield_fraction.unwrap() - 0.911).abs() < 0.002);
        assert!(
            w.working
                .iter()
                .any(|l| l.starts_with("Limiting reagent: CH4"))
        );
    }

    #[test]
    fn a_wrong_equation_is_refused_with_what_is_out() {
        let e = Equation::parse("H2 + O2 -> H2O").unwrap();
        match work(&db(), &e, &[1.0, 1.0], Conditions::default(), None) {
            Err(WorkError::NotBalanced(v)) => {
                assert_eq!(v, vec!["O: 2 on the left, 1 on the right"])
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn rounding_for_display() {
        assert_eq!(sig(43.886, 4), "43.89");
        assert_eq!(sig(0.012345, 3), "0.0123");
        assert_eq!(sig(1234.0, 3), "1234");
    }
}
