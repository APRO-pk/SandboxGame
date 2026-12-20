//! Every element, with its atomic number, symbol, name and standard atomic
//! weight (IUPAC 2021 abridged values; for elements with no stable isotope,
//! the mass number of the longest-lived isotope, marked `estimated`).

/// One element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Element {
    pub z: u8,
    pub symbol: &'static str,
    pub name: &'static str,
    /// Standard atomic weight, g/mol.
    pub mass: f64,
    /// True when the mass is the longest-lived isotope's mass number.
    pub estimated: bool,
}

const fn e(z: u8, symbol: &'static str, name: &'static str, mass: f64) -> Element {
    Element {
        z,
        symbol,
        name,
        mass,
        estimated: false,
    }
}

const fn x(z: u8, symbol: &'static str, name: &'static str, mass: f64) -> Element {
    Element {
        z,
        symbol,
        name,
        mass,
        estimated: true,
    }
}

/// All 118 elements, by atomic number (index 0 is hydrogen).
pub const ELEMENTS: [Element; 118] = [
    e(1, "H", "Hydrogen", 1.008),
    e(2, "He", "Helium", 4.0026),
    e(3, "Li", "Lithium", 6.94),
    e(4, "Be", "Beryllium", 9.0122),
    e(5, "B", "Boron", 10.81),
    e(6, "C", "Carbon", 12.011),
    e(7, "N", "Nitrogen", 14.007),
    e(8, "O", "Oxygen", 15.999),
    e(9, "F", "Fluorine", 18.998),
    e(10, "Ne", "Neon", 20.180),
    e(11, "Na", "Sodium", 22.990),
    e(12, "Mg", "Magnesium", 24.305),
    e(13, "Al", "Aluminium", 26.982),
    e(14, "Si", "Silicon", 28.085),
    e(15, "P", "Phosphorus", 30.974),
    e(16, "S", "Sulfur", 32.06),
    e(17, "Cl", "Chlorine", 35.45),
    e(18, "Ar", "Argon", 39.95),
    e(19, "K", "Potassium", 39.098),
    e(20, "Ca", "Calcium", 40.078),
    e(21, "Sc", "Scandium", 44.956),
    e(22, "Ti", "Titanium", 47.867),
    e(23, "V", "Vanadium", 50.942),
    e(24, "Cr", "Chromium", 51.996),
    e(25, "Mn", "Manganese", 54.938),
    e(26, "Fe", "Iron", 55.845),
    e(27, "Co", "Cobalt", 58.933),
    e(28, "Ni", "Nickel", 58.693),
    e(29, "Cu", "Copper", 63.546),
    e(30, "Zn", "Zinc", 65.38),
    e(31, "Ga", "Gallium", 69.723),
    e(32, "Ge", "Germanium", 72.630),
    e(33, "As", "Arsenic", 74.922),
    e(34, "Se", "Selenium", 78.971),
    e(35, "Br", "Bromine", 79.904),
    e(36, "Kr", "Krypton", 83.798),
    e(37, "Rb", "Rubidium", 85.468),
    e(38, "Sr", "Strontium", 87.62),
    e(39, "Y", "Yttrium", 88.906),
    e(40, "Zr", "Zirconium", 91.224),
    e(41, "Nb", "Niobium", 92.906),
    e(42, "Mo", "Molybdenum", 95.95),
    x(43, "Tc", "Technetium", 98.0),
    e(44, "Ru", "Ruthenium", 101.07),
    e(45, "Rh", "Rhodium", 102.91),
    e(46, "Pd", "Palladium", 106.42),
    e(47, "Ag", "Silver", 107.87),
    e(48, "Cd", "Cadmium", 112.41),
    e(49, "In", "Indium", 114.82),
    e(50, "Sn", "Tin", 118.71),
    e(51, "Sb", "Antimony", 121.76),
    e(52, "Te", "Tellurium", 127.60),
    e(53, "I", "Iodine", 126.90),
    e(54, "Xe", "Xenon", 131.29),
    e(55, "Cs", "Caesium", 132.91),
    e(56, "Ba", "Barium", 137.33),
    e(57, "La", "Lanthanum", 138.91),
    e(58, "Ce", "Cerium", 140.12),
    e(59, "Pr", "Praseodymium", 140.91),
    e(60, "Nd", "Neodymium", 144.24),
    x(61, "Pm", "Promethium", 145.0),
    e(62, "Sm", "Samarium", 150.36),
    e(63, "Eu", "Europium", 151.96),
    e(64, "Gd", "Gadolinium", 157.25),
    e(65, "Tb", "Terbium", 158.93),
    e(66, "Dy", "Dysprosium", 162.50),
    e(67, "Ho", "Holmium", 164.93),
    e(68, "Er", "Erbium", 167.26),
    e(69, "Tm", "Thulium", 168.93),
    e(70, "Yb", "Ytterbium", 173.05),
    e(71, "Lu", "Lutetium", 174.97),
    e(72, "Hf", "Hafnium", 178.49),
    e(73, "Ta", "Tantalum", 180.95),
    e(74, "W", "Tungsten", 183.84),
    e(75, "Re", "Rhenium", 186.21),
    e(76, "Os", "Osmium", 190.23),
    e(77, "Ir", "Iridium", 192.22),
    e(78, "Pt", "Platinum", 195.08),
    e(79, "Au", "Gold", 196.97),
    e(80, "Hg", "Mercury", 200.59),
    e(81, "Tl", "Thallium", 204.38),
    e(82, "Pb", "Lead", 207.2),
    e(83, "Bi", "Bismuth", 208.98),
    x(84, "Po", "Polonium", 209.0),
    x(85, "At", "Astatine", 210.0),
    x(86, "Rn", "Radon", 222.0),
    x(87, "Fr", "Francium", 223.0),
    x(88, "Ra", "Radium", 226.0),
    x(89, "Ac", "Actinium", 227.0),
    e(90, "Th", "Thorium", 232.04),
    e(91, "Pa", "Protactinium", 231.04),
    e(92, "U", "Uranium", 238.03),
    x(93, "Np", "Neptunium", 237.0),
    x(94, "Pu", "Plutonium", 244.0),
    x(95, "Am", "Americium", 243.0),
    x(96, "Cm", "Curium", 247.0),
    x(97, "Bk", "Berkelium", 247.0),
    x(98, "Cf", "Californium", 251.0),
    x(99, "Es", "Einsteinium", 252.0),
    x(100, "Fm", "Fermium", 257.0),
    x(101, "Md", "Mendelevium", 258.0),
    x(102, "No", "Nobelium", 259.0),
    x(103, "Lr", "Lawrencium", 262.0),
    x(104, "Rf", "Rutherfordium", 267.0),
    x(105, "Db", "Dubnium", 268.0),
    x(106, "Sg", "Seaborgium", 269.0),
    x(107, "Bh", "Bohrium", 270.0),
    x(108, "Hs", "Hassium", 269.0),
    x(109, "Mt", "Meitnerium", 278.0),
    x(110, "Ds", "Darmstadtium", 281.0),
    x(111, "Rg", "Roentgenium", 282.0),
    x(112, "Cn", "Copernicium", 285.0),
    x(113, "Nh", "Nihonium", 286.0),
    x(114, "Fl", "Flerovium", 289.0),
    x(115, "Mc", "Moscovium", 290.0),
    x(116, "Lv", "Livermorium", 293.0),
    x(117, "Ts", "Tennessine", 294.0),
    x(118, "Og", "Oganesson", 294.0),
];

/// The element with this symbol.
#[must_use]
pub fn by_symbol(symbol: &str) -> Option<&'static Element> {
    ELEMENTS.iter().find(|e| e.symbol == symbol)
}

/// Period (row) and group (column, 1 to 18) in the periodic table. The
/// lanthanides and actinides get group 3, as in the IUPAC table.
#[must_use]
pub fn position(z: u8) -> (u8, u8) {
    const STARTS: [u8; 7] = [1, 3, 11, 19, 37, 55, 87];
    let period = STARTS
        .iter()
        .rposition(|&s| z >= s)
        .map_or(1, |i| i as u8 + 1);
    let k = z - STARTS[usize::from(period - 1)];
    let group = match period {
        1 => {
            if z == 1 {
                1
            } else {
                18
            }
        }
        2 | 3 => {
            if k < 2 {
                k + 1
            } else {
                k + 11
            }
        }
        4 | 5 => k + 1,
        _ => {
            if k < 2 {
                k + 1
            } else if k < 17 {
                3
            } else {
                k - 13
            }
        }
    };
    (period, group)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_118_in_order_with_rising_numbers() {
        for (i, el) in ELEMENTS.iter().enumerate() {
            assert_eq!(usize::from(el.z), i + 1, "{}", el.symbol);
        }
        let mut symbols: Vec<_> = ELEMENTS.iter().map(|e| e.symbol).collect();
        symbols.sort_unstable();
        symbols.dedup();
        assert_eq!(symbols.len(), 118);
    }

    #[test]
    fn masses_mostly_rise_with_number() {
        // Known inversions only: Ar/K, Co/Ni, Te/I, Th/Pa, U/Np, Pu/Am, Hs, Ts/Og
        let mut drops = Vec::new();
        for w in ELEMENTS.windows(2) {
            if w[1].mass < w[0].mass {
                drops.push(w[1].symbol);
            }
        }
        assert_eq!(drops, ["K", "Ni", "I", "Pa", "Np", "Am", "Hs"]);
    }

    #[test]
    fn table_positions() {
        assert_eq!(position(1), (1, 1));
        assert_eq!(position(2), (1, 18));
        assert_eq!(position(6), (2, 14));
        assert_eq!(position(11), (3, 1));
        assert_eq!(position(26), (4, 8));
        assert_eq!(position(36), (4, 18));
        assert_eq!(position(57), (6, 3));
        assert_eq!(position(79), (6, 11));
        assert_eq!(position(86), (6, 18));
        assert_eq!(position(92), (7, 3));
        assert_eq!(position(118), (7, 18));
    }
}
