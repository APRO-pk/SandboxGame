//! Chemical formulas: "H2O", "Ca(OH)2", "CuSO4·5H2O", "CH3COOH". A formula
//! parses to element counts, which give the molar mass and let equations be
//! balanced.

use crate::elements::{ELEMENTS, by_symbol};
use std::collections::BTreeMap;

/// Element counts, keyed by atomic number: sorted, so it hashes and prints
/// the same everywhere.
pub type Counts = BTreeMap<u8, u32>;

/// Why a formula did not parse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormulaError {
    Empty,
    UnknownElement(String),
    Unbalanced,
    Unexpected(char),
    TooBig,
}

impl core::fmt::Display for FormulaError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            FormulaError::Empty => f.write_str("the formula is empty"),
            FormulaError::UnknownElement(s) => write!(f, "there is no element {s}"),
            FormulaError::Unbalanced => f.write_str("the brackets in the formula do not match"),
            FormulaError::Unexpected(c) => {
                write!(f, "the formula has a character it cannot read: {c}")
            }
            FormulaError::TooBig => f.write_str("the formula is too big"),
        }
    }
}

/// Parses a formula. A state in brackets at the end, "(g)", "(l)", "(s)" or
/// "(aq)", is ignored; so is a charge such as "^2+".
pub fn parse(formula: &str) -> Result<Counts, FormulaError> {
    let mut s: String = formula.chars().filter(|c| !c.is_whitespace()).collect();
    for state in ["(g)", "(l)", "(s)", "(aq)"] {
        if let Some(rest) = s.strip_suffix(state) {
            s = rest.to_owned();
        }
    }
    if let Some(i) = s.find('^') {
        s.truncate(i);
    }
    if s.is_empty() {
        return Err(FormulaError::Empty);
    }
    let mut total = Counts::new();
    for part in s.split(['·', '.', '*']) {
        let chars: Vec<char> = part.chars().collect();
        let (lead, mut at) = number(&chars, 0);
        let mut pos = 0;
        let counts = group(&chars, &mut at, &mut pos)?;
        if at != chars.len() {
            return Err(if chars[at] == ')' {
                FormulaError::Unbalanced
            } else {
                FormulaError::Unexpected(chars[at])
            });
        }
        let lead = lead.unwrap_or(1);
        for (z, n) in counts {
            let add = n.checked_mul(lead).ok_or(FormulaError::TooBig)?;
            let slot = total.entry(z).or_insert(0);
            *slot = slot.checked_add(add).ok_or(FormulaError::TooBig)?;
        }
    }
    Ok(total)
}

fn number(chars: &[char], mut at: usize) -> (Option<u32>, usize) {
    let start = at;
    let mut n: u32 = 0;
    while at < chars.len() && chars[at].is_ascii_digit() {
        n = n
            .saturating_mul(10)
            .saturating_add(chars[at].to_digit(10).unwrap_or(0));
        at += 1;
    }
    ((at > start).then_some(n), at)
}

fn group(chars: &[char], at: &mut usize, depth: &mut usize) -> Result<Counts, FormulaError> {
    let mut counts = Counts::new();
    while *at < chars.len() {
        let c = chars[*at];
        let inner = if c == '(' || c == '[' {
            *at += 1;
            *depth += 1;
            let inner = group(chars, at, depth)?;
            if *at >= chars.len() || !(chars[*at] == ')' || chars[*at] == ']') {
                return Err(FormulaError::Unbalanced);
            }
            *at += 1;
            *depth -= 1;
            inner
        } else if c == ')' || c == ']' {
            if *depth == 0 {
                return Err(FormulaError::Unbalanced);
            }
            return Ok(counts);
        } else if c.is_ascii_uppercase() {
            let mut sym = c.to_string();
            *at += 1;
            if *at < chars.len() && chars[*at].is_ascii_lowercase() {
                sym.push(chars[*at]);
                *at += 1;
            }
            let el = by_symbol(&sym).ok_or(FormulaError::UnknownElement(sym))?;
            Counts::from([(el.z, 1)])
        } else {
            return Err(FormulaError::Unexpected(c));
        };
        let (n, next) = number(chars, *at);
        *at = next;
        let n = n.unwrap_or(1);
        for (z, k) in inner {
            let add = k.checked_mul(n).ok_or(FormulaError::TooBig)?;
            let slot = counts.entry(z).or_insert(0);
            *slot = slot.checked_add(add).ok_or(FormulaError::TooBig)?;
        }
    }
    if *depth > 0 {
        return Err(FormulaError::Unbalanced);
    }
    Ok(counts)
}

/// Molar mass, g/mol.
#[must_use]
pub fn molar_mass(counts: &Counts) -> f64 {
    counts
        .iter()
        .map(|(&z, &n)| ELEMENTS[usize::from(z) - 1].mass * f64::from(n))
        .sum()
}

/// The formula in Hill order (C first, then H, then the rest by symbol;
/// with no carbon, all by symbol), as a canonical name.
#[must_use]
pub fn hill(counts: &Counts) -> String {
    let sym = |z: u8| ELEMENTS[usize::from(z) - 1].symbol;
    let mut items: Vec<(&str, u32)> = counts.iter().map(|(&z, &n)| (sym(z), n)).collect();
    let has_c = counts.contains_key(&6);
    items.sort_by(|a, b| {
        let rank = |s: &str| match (has_c, s) {
            (true, "C") => 0,
            (true, "H") => 1,
            _ => 2,
        };
        rank(a.0).cmp(&rank(b.0)).then(a.0.cmp(b.0))
    });
    items
        .iter()
        .map(|(s, n)| {
            if *n == 1 {
                (*s).to_owned()
            } else {
                format!("{s}{n}")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mm(f: &str) -> f64 {
        molar_mass(&parse(f).unwrap())
    }

    #[test]
    fn simple_and_grouped_formulas() {
        assert!((mm("H2O") - 18.015).abs() < 0.01);
        assert!((mm("CO2") - 44.009).abs() < 0.01);
        assert!((mm("Ca(OH)2") - 74.092).abs() < 0.01);
        assert!((mm("CuSO4·5H2O") - 249.68).abs() < 0.02);
        assert!((mm("CH3COOH") - 60.052).abs() < 0.01);
        assert!((mm("Al2(SO4)3") - 342.15).abs() < 0.02);
        assert!((mm("K4[Fe(CN)6]") - 368.35).abs() < 0.02);
        assert!((mm("NaHCO3(s)") - 84.007).abs() < 0.01);
        assert!((mm("SO4^2-") - 96.06).abs() < 0.01);
    }

    #[test]
    fn hill_order() {
        assert_eq!(hill(&parse("CH3COOH").unwrap()), "C2H4O2");
        assert_eq!(hill(&parse("H2SO4").unwrap()), "H2O4S");
        assert_eq!(hill(&parse("NaCl").unwrap()), "ClNa");
    }

    #[test]
    fn bad_formulas_say_why() {
        assert_eq!(parse(""), Err(FormulaError::Empty));
        assert_eq!(parse("Xx2"), Err(FormulaError::UnknownElement("Xx".into())));
        assert_eq!(parse("Ca(OH2"), Err(FormulaError::Unbalanced));
        assert_eq!(parse("CaOH)2"), Err(FormulaError::Unbalanced));
        assert_eq!(parse("h2o"), Err(FormulaError::Unexpected('h')));
    }
}
