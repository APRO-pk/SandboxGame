//! Balancing chemical equations. The element counts make a matrix (one row
//! per element, one column per substance, products negative); the smallest
//! whole-number vector in its null space is the set of coefficients. The
//! elimination is exact (whole numbers in i128), so the answer is the same on
//! every machine and never has rounding error.

use crate::formula::{Counts, parse};

/// Why an equation could not be balanced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BalanceError {
    Formula(String, String),
    /// An element appears on one side only.
    OneSided(String),
    /// No set of positive coefficients works.
    Impossible,
    /// More than one independent way to balance it: it is two reactions.
    Ambiguous,
}

impl core::fmt::Display for BalanceError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BalanceError::Formula(s, e) => write!(f, "{s}: {e}"),
            BalanceError::OneSided(el) => write!(f, "{el} is on only one side of the equation"),
            BalanceError::Impossible => f.write_str("no whole numbers balance this equation"),
            BalanceError::Ambiguous => {
                f.write_str("this equation balances in more than one way: it is two reactions")
            }
        }
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Balances `reactants -> products` and returns the coefficients in order
/// (reactants first), smallest whole numbers.
pub fn balance(reactants: &[&str], products: &[&str]) -> Result<Vec<u32>, BalanceError> {
    let mut all: Vec<Counts> = Vec::new();
    for f in reactants.iter().chain(products) {
        all.push(parse(f).map_err(|e| BalanceError::Formula((*f).to_owned(), e.to_string()))?);
    }
    let r = reactants.len();
    let mut elements: Vec<u8> = all.iter().flat_map(|c| c.keys().copied()).collect();
    elements.sort_unstable();
    elements.dedup();
    for &z in &elements {
        let left = all[..r].iter().any(|c| c.contains_key(&z));
        let right = all[r..].iter().any(|c| c.contains_key(&z));
        if left != right {
            let sym = crate::elements::ELEMENTS[usize::from(z) - 1].symbol;
            return Err(BalanceError::OneSided(sym.to_owned()));
        }
    }
    let cols = all.len();
    let mut m: Vec<Vec<i128>> = elements
        .iter()
        .map(|z| {
            all.iter()
                .enumerate()
                .map(|(j, c)| {
                    let n = i128::from(*c.get(z).unwrap_or(&0));
                    if j < r { n } else { -n }
                })
                .collect()
        })
        .collect();
    // Row-reduce with whole numbers.
    let mut pivots = Vec::new();
    let mut row = 0;
    for col in 0..cols {
        let Some(p) = (row..m.len()).find(|&i| m[i][col] != 0) else {
            continue;
        };
        m.swap(row, p);
        for i in 0..m.len() {
            if i != row && m[i][col] != 0 {
                let (a, b) = (m[row][col], m[i][col]);
                let pivot = m[row].clone();
                for (v, p) in m[i].iter_mut().zip(&pivot) {
                    *v = *v * a - p * b;
                }
                let g = m[i].iter().fold(0, |g, &v| gcd(g, v));
                if g > 1 {
                    m[i].iter_mut().for_each(|v| *v /= g);
                }
            }
        }
        pivots.push(col);
        row += 1;
        if row == m.len() {
            break;
        }
    }
    let free: Vec<usize> = (0..cols).filter(|c| !pivots.contains(c)).collect();
    if free.len() != 1 {
        return Err(if free.is_empty() {
            BalanceError::Impossible
        } else {
            BalanceError::Ambiguous
        });
    }
    let f = free[0];
    // Set the free variable to the product of the pivots, solve the rest.
    let scale: i128 = pivots.iter().enumerate().fold(1, |acc, (i, &c)| {
        let p = m[i][c].abs();
        acc / gcd(acc, p) * p
    });
    let mut x = vec![0i128; cols];
    x[f] = scale;
    for (i, &c) in pivots.iter().enumerate() {
        x[c] = -m[i][f] * scale / m[i][c];
    }
    let g = x.iter().fold(0, |g, &v| gcd(g, v));
    let sign = if x[f] < 0 { -1 } else { 1 };
    let x: Vec<i128> = x.iter().map(|v| v / g * sign).collect();
    if x.iter().any(|&v| v <= 0) {
        return Err(BalanceError::Impossible);
    }
    x.iter()
        .map(|&v| u32::try_from(v).map_err(|_| BalanceError::Impossible))
        .collect()
}

/// Whether `coefficients` balance the equation exactly.
#[must_use]
pub fn is_balanced(reactants: &[&str], products: &[&str], coefficients: &[u32]) -> bool {
    let mut net: std::collections::BTreeMap<u8, i64> = std::collections::BTreeMap::new();
    for (i, f) in reactants.iter().chain(products).enumerate() {
        let Ok(c) = parse(f) else { return false };
        let k = i64::from(*coefficients.get(i).unwrap_or(&0));
        let sign = if i < reactants.len() { 1 } else { -1 };
        for (z, n) in c {
            *net.entry(z).or_insert(0) += sign * k * i64::from(n);
        }
    }
    coefficients.len() == reactants.len() + products.len() && net.values().all(|&v| v == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classroom_equations() {
        assert_eq!(
            balance(&["CH4", "O2"], &["CO2", "H2O"]),
            Ok(vec![1, 2, 1, 2])
        );
        assert_eq!(balance(&["H2", "O2"], &["H2O"]), Ok(vec![2, 1, 2]));
        assert_eq!(balance(&["H2O"], &["H2", "O2"]), Ok(vec![2, 2, 1]));
        assert_eq!(
            balance(&["NaHCO3", "CH3COOH"], &["CH3COONa", "H2O", "CO2"]),
            Ok(vec![1, 1, 1, 1, 1])
        );
        assert_eq!(balance(&["Al", "O2"], &["Al2O3"]), Ok(vec![4, 3, 2]));
        assert_eq!(
            balance(&["C12H23", "O2"], &["CO2", "H2O"]),
            Ok(vec![4, 71, 48, 46])
        );
        assert_eq!(
            balance(&["C2H5OH", "O2"], &["CO2", "H2O"]),
            Ok(vec![1, 3, 2, 3])
        );
        assert_eq!(
            balance(&["Zn", "HCl"], &["ZnCl2", "H2"]),
            Ok(vec![1, 2, 1, 1])
        );
        assert_eq!(
            balance(&["KMnO4", "HCl"], &["KCl", "MnCl2", "H2O", "Cl2"]),
            Ok(vec![2, 16, 2, 2, 8, 5])
        );
        assert_eq!(
            balance(&["Fe2O3", "Al"], &["Al2O3", "Fe"]),
            Ok(vec![1, 2, 1, 2])
        );
    }

    #[test]
    fn checks_a_student_equation() {
        assert!(is_balanced(&["CH4", "O2"], &["CO2", "H2O"], &[1, 2, 1, 2]));
        assert!(!is_balanced(&["CH4", "O2"], &["CO2", "H2O"], &[1, 1, 1, 1]));
    }

    #[test]
    fn says_why_it_cannot() {
        assert_eq!(
            balance(&["H2"], &["H2O"]),
            Err(BalanceError::OneSided("O".into()))
        );
        assert_eq!(
            balance(&["CO", "O2"], &["CO2", "C"]),
            Err(BalanceError::Ambiguous)
        );
        assert!(matches!(
            balance(&["Hx"], &["H"]),
            Err(BalanceError::Formula(..))
        ));
    }
}
