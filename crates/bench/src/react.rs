//! Reactions on the bench, in whole packets by their balanced equations.
//!
//! A reaction needs its first substance, its partner packets among the eight
//! neighbours, and for burning enough oxygen within four cells (oxygen
//! packets first, then the oxygen in the air). It runs with a chance per
//! tick that rises with temperature (Arrhenius). Energy is conserved: the
//! products, and the air the oxygen came from, share the reactants' heat
//! plus the heat of reaction, worked out from the database's enthalpies of
//! formation. Burning falls back to carbon monoxide, then soot, when oxygen
//! runs short.

use crate::species::{self as sp, AIR, PACKET_MOL, Phase, get};
use crate::{AIR_O2, Bench, CELL_WATER_MOL, Cell, N4, N8, W};
use sandbox_chem::substances::{Database, R};
use sandbox_core::det_math;

/// How fast a reaction goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rate {
    /// Chance per tick at 298 K and activation energy, J/mol.
    Arrhenius { p: f64, ea: f64 },
    /// Runs above an ignition temperature with this chance per tick.
    Ignites { at_k: f64, p: f64 },
    /// One side of an equilibrium: chance `p` shared between the two
    /// directions by K(T) from ΔH (kJ) and ΔS (J/K) of the forward reaction.
    Equilibrium {
        p: f64,
        dh: f64,
        ds: f64,
        forward: bool,
    },
}

/// One reaction.
#[derive(Clone, Debug, PartialEq)]
pub struct Reaction {
    pub name: &'static str,
    pub equation: &'static str,
    pub a: u8,
    /// Partner species and how many packets.
    pub b: Option<(u8, u8)>,
    /// Oxygen needed, thousandths of a packet.
    pub o2: u16,
    pub products: &'static [u8],
    /// Liquid water formed per run, packets: it joins the solution.
    pub water_formed: u8,
    pub rate: Rate,
    /// Heat of reaction for one run (one packet of `a`), kJ per mole of `a`.
    pub dh_kj: f64,
}

/// Ticks a burning reaction's gases show as flame (0.4 s).
pub const FLAME_TICKS: u8 = 24;

const fn rx(
    name: &'static str,
    equation: &'static str,
    a: u8,
    b: Option<(u8, u8)>,
    o2: u16,
    products: &'static [u8],
    rate: Rate,
) -> Reaction {
    Reaction {
        name,
        equation,
        a,
        b,
        o2,
        products,
        water_formed: 0,
        rate,
        dh_kj: 0.0,
    }
}

const fn wet(mut r: Reaction, n: u8) -> Reaction {
    r.water_formed = n;
    r
}

/// The reaction table, in order of preference for each first substance.
#[must_use]
pub fn table(db: &Database) -> Vec<Reaction> {
    use sp::*;
    let fizz = Rate::Arrhenius {
        p: 0.15,
        ea: 20_000.0,
    };
    let acid_metal = Rate::Arrhenius {
        p: 0.012,
        ea: 45_000.0,
    };
    let quick = Rate::Arrhenius { p: 0.4, ea: 0.0 };
    // 2 NO2 ⇌ N2O4: ΔH and ΔS from the database.
    let hf = |id: &str| db.get(id).map_or(0.0, |s| s.record.dhf_kj_mol);
    let s0 = |id: &str| {
        db.get(id)
            .and_then(|s| s.record.entropy_j_mol_k)
            .unwrap_or(0.0)
    };
    let (dh_dimer, ds_dimer) = (
        hf("dinitrogen_tetroxide") - 2.0 * hf("nitrogen_dioxide"),
        s0("dinitrogen_tetroxide") - 2.0 * s0("nitrogen_dioxide"),
    );
    let mut t = vec![
        wet(
            rx(
                "baking_soda_vinegar",
                "NaHCO3 + CH3COOH → CH3COONa + H2O + CO2",
                BAKING_SODA,
                Some((VINEGAR, 1)),
                0,
                &[ACETATE, CO2],
                fizz,
            ),
            1,
        ),
        rx(
            "zinc_acid",
            "Zn + 2 HCl → ZnCl2 + H2",
            ZINC,
            Some((HCL, 2)),
            0,
            &[ZNCL2, H2],
            acid_metal,
        ),
        wet(
            rx(
                "chalk_acid",
                "CaCO3 + 2 HCl → CaCl2 + H2O + CO2",
                CHALK,
                Some((HCL, 2)),
                0,
                &[CACL2, CO2],
                acid_metal,
            ),
            1,
        ),
        wet(
            rx(
                "limewater_co2",
                "Ca(OH)2 + CO2 → CaCO3 + H2O",
                LIMEWATER,
                Some((CO2, 1)),
                0,
                &[CHALK],
                Rate::Arrhenius { p: 0.1, ea: 0.0 },
            ),
            1,
        ),
        wet(
            rx(
                "neutralise",
                "HCl + NaOH → NaCl + H2O",
                HCL,
                Some((NAOH, 1)),
                0,
                &[SALT],
                quick,
            ),
            1,
        ),
        wet(
            rx(
                "neutralise_vinegar",
                "CH3COOH + NaOH → CH3COONa + H2O",
                VINEGAR,
                Some((NAOH, 1)),
                0,
                &[ACETATE],
                quick,
            ),
            1,
        ),
        rx(
            "methane_burns",
            "CH4 + 2 O2 → CO2 + 2 H2O",
            METHANE,
            None,
            2000,
            &[CO2, STEAM, STEAM],
            Rate::Ignites {
                at_k: 853.0,
                p: 0.6,
            },
        ),
        // Short of oxygen a flame mostly waits for more; now and then it burns
        // dirty instead.
        rx(
            "methane_burns_poorly",
            "2 CH4 + 3 O2 → 2 CO + 4 H2O",
            METHANE,
            None,
            1500,
            &[CO, STEAM, STEAM],
            Rate::Ignites {
                at_k: 853.0,
                p: 0.02,
            },
        ),
        rx(
            "methane_soot",
            "CH4 + O2 → C + 2 H2O",
            METHANE,
            None,
            1000,
            &[SOOT, STEAM, STEAM],
            Rate::Ignites {
                at_k: 853.0,
                p: 0.005,
            },
        ),
        // Liquid ethanol does not burn: its vapour does (from a wick, or
        // from ethanol heated past its boiling point).
        rx(
            "ethanol_burns",
            "C2H5OH + 3 O2 → 2 CO2 + 3 H2O",
            ETHANOL_VAPOUR,
            None,
            3000,
            &[CO2, CO2, STEAM, STEAM, STEAM],
            Rate::Ignites {
                at_k: 638.0,
                p: 0.6,
            },
        ),
        rx(
            "ethanol_soot",
            "C2H5OH + O2 → 2 C + 3 H2O",
            ETHANOL_VAPOUR,
            None,
            1000,
            &[SOOT, SOOT, STEAM, STEAM, STEAM],
            Rate::Ignites {
                at_k: 638.0,
                p: 0.005,
            },
        ),
        rx(
            "hydrogen_pops",
            "2 H2 + O2 → 2 H2O",
            H2,
            None,
            500,
            &[STEAM],
            Rate::Ignites {
                at_k: 773.0,
                p: 0.9,
            },
        ),
        rx(
            "carbon_monoxide_burns",
            "2 CO + O2 → 2 CO2",
            CO,
            None,
            500,
            &[CO2],
            Rate::Ignites {
                at_k: 882.0,
                p: 0.5,
            },
        ),
        rx(
            "aluminium_burns",
            "4 Al + 3 O2 → 2 Al2O3",
            ALUMINIUM,
            Some((ALUMINIUM, 1)),
            1500,
            &[ALUMINA],
            Rate::Ignites {
                at_k: 1200.0,
                p: 0.3,
            },
        ),
        rx(
            "no2_pairs",
            "2 NO2 → N2O4",
            NO2,
            Some((NO2, 1)),
            0,
            &[N2O4],
            Rate::Equilibrium {
                p: 0.2,
                dh: dh_dimer,
                ds: ds_dimer,
                forward: true,
            },
        ),
        rx(
            "n2o4_splits",
            "N2O4 → 2 NO2",
            N2O4,
            None,
            0,
            &[NO2, NO2],
            Rate::Equilibrium {
                p: 0.2,
                dh: dh_dimer,
                ds: ds_dimer,
                forward: false,
            },
        ),
    ];
    for r in &mut t {
        let h = |s: u8| get(s).substance.map_or(0.0, &hf);
        let products: f64 =
            r.products.iter().map(|p| h(*p)).sum::<f64>() + f64::from(r.water_formed) * hf("water");
        let reactants = h(r.a) + r.b.map_or(0.0, |(b, n)| f64::from(n) * h(b));
        r.dh_kj = products - reactants;
    }
    t
}

/// What one run takes and gives back, worked out before anything changes.
struct Plan {
    /// Cells the reaction uses up: the first packet, partners, oxygen packets
    /// used whole.
    slots: Vec<usize>,
    /// Air cells oxygen is drawn from, with how much.
    air: Vec<(usize, u16)>,
    /// An oxygen packet used in part, and what is left in it.
    part: Option<(usize, u16)>,
}

fn chance_of(rate: Rate, t: f64) -> f64 {
    match rate {
        Rate::Arrhenius { p, ea } => {
            if ea == 0.0 {
                p
            } else {
                p * det_math::exp(-ea / R * (1.0 / t.max(50.0) - 1.0 / 298.15))
            }
        }
        Rate::Ignites { at_k, p } => {
            if t >= at_k {
                p
            } else {
                0.0
            }
        }
        Rate::Equilibrium { p, dh, ds, forward } => {
            let ln_k = -(dh * 1000.0 - t * ds) / (R * t.max(50.0));
            let k = det_math::exp(ln_k.clamp(-50.0, 50.0));
            if forward {
                p * k / (1.0 + k)
            } else {
                p / (1.0 + k)
            }
        }
    }
}

fn plan(b: &Bench, r: &Reaction, k: usize, order: usize) -> Option<Plan> {
    let (x, y) = ((k % W) as isize, (k / W) as isize);
    let mut slots = vec![k];
    if let Some((partner, n)) = r.b {
        for i in 0..8 {
            let (dx, dy) = N8[(i + order) % 8];
            if let Some(j) = b.at(x + dx, y + dy)
                && b.cells[j].sp == partner
                && !slots.contains(&j)
            {
                slots.push(j);
                if slots.len() == 1 + usize::from(n) {
                    break;
                }
            }
        }
        if slots.len() < 1 + usize::from(n) {
            return None;
        }
    }
    let mut air = Vec::new();
    let mut part = None;
    if r.o2 > 0 {
        let mut need = r.o2;
        // A flame draws air from further off: its hot plume rises and pulls
        // fresh air in from the sides, faster than air mixes on its own.
        let reach: isize = if matches!(r.rate, Rate::Ignites { .. }) {
            7
        } else {
            4
        };
        // Oxygen packets first, then air, nearest first.
        for pass in 0..2 {
            for ring in 1..=reach {
                for dy in -ring..=ring {
                    for dx in -ring..=ring {
                        if need == 0 || (dx.abs() != ring && dy.abs() != ring) {
                            continue;
                        }
                        let Some(j) = b.at(x + dx, y + dy) else {
                            continue;
                        };
                        let c = b.cells[j];
                        if pass == 0 && c.sp == sp::O2 && !slots.contains(&j) {
                            if need >= 1000 {
                                slots.push(j);
                                need -= 1000;
                            } else {
                                part = Some((j, 1000 - need));
                                need = 0;
                            }
                        } else if pass == 1 && c.sp == AIR && c.o2 > 0 {
                            let take = c.o2.min(need);
                            air.push((j, take));
                            need -= take;
                        }
                    }
                }
            }
        }
        if need > 0 {
            return None;
        }
    }
    Some(Plan { slots, air, part })
}

/// Runs reaction `ri` at cell `k` by plan `p`. False if the products have
/// no room.
fn apply(b: &mut Bench, ri: usize, k: usize, p: &Plan) -> bool {
    let r = b.reactions[ri].clone();
    // The water of the reactants and the water formed go to the liquid
    // products; with no liquid product, to new water cells.
    let pool: f64 = p.slots.iter().map(|j| b.cells[*j].water).sum::<f64>()
        + f64::from(r.water_formed) * PACKET_MOL;
    let mut products: Vec<u8> = r.products.to_vec();
    let liquid = |s: u8| get(s).phase == Phase::Liquid;
    let mut wet_cells = products.iter().filter(|s| liquid(**s)).count();
    let want = (pool / CELL_WATER_MOL).round() as usize;
    while pool > 0.0 && wet_cells < want.max(1) {
        products.push(sp::WATER);
        wet_cells += 1;
    }
    let share = if wet_cells > 0 {
        pool / wet_cells as f64
    } else {
        0.0
    };
    let make = |s: u8, t: f64| -> Cell {
        let mut c = Cell::new(s, t);
        c.water = if liquid(s) && s != sp::ETHANOL {
            share
        } else {
            0.0
        };
        c
    };
    // Room for the products: the used-up slots, then air around, then push.
    let extra = products.len().saturating_sub(p.slots.len());
    let (x, y) = ((k % W) as isize, (k / W) as isize);
    let mut room: Vec<usize> = Vec::new();
    for (dx, dy) in N8 {
        if room.len() == extra {
            break;
        }
        if let Some(j) = b.at(x + dx, y + dy)
            && b.cells[j].sp == AIR
            && !p.air.iter().any(|(a, _)| *a == j)
            && p.part.is_none_or(|(q, _)| q != j)
        {
            room.push(j);
        }
    }
    let pushes = extra - room.len();
    // Energy before: reactant cells, oxygen used from a part-used packet.
    let mut energy: f64 = p
        .slots
        .iter()
        .map(|j| b.cells[*j].capacity() * b.cells[*j].t)
        .sum();
    let o2_cap = get(sp::O2).cp * PACKET_MOL / 1000.0;
    if let Some((j, left)) = p.part {
        energy += o2_cap * f64::from(1000 - left) * b.cells[j].t;
    }
    let mut cap_out: f64 = products.iter().map(|s| make(*s, 0.0).capacity()).sum();
    // The air the oxygen came from shares the heat: its nitrogen soaks it up.
    for (j, _) in &p.air {
        let c = b.cells[*j];
        energy += c.capacity() * c.t;
        cap_out += c.capacity();
    }
    let freed = p.slots.len().saturating_sub(products.len());
    cap_out += freed as f64 * get(AIR).cp * PACKET_MOL;
    // An equilibrium shift in a bath stays at the bath's temperature: the
    // bath takes or gives its small heat. Everything else keeps its energy.
    let t_out = if matches!(r.rate, Rate::Equilibrium { .. }) {
        p.slots.iter().map(|j| b.cells[*j].t).sum::<f64>() / p.slots.len() as f64
    } else {
        energy -= r.dh_kj * 1000.0 * PACKET_MOL;
        (energy / cap_out).max(20.0)
    };
    // Products with no slot are pushed in above the first packet: there
    // must be that much air in the column above before any wall.
    let above = k.checked_sub(W);
    if pushes > 0 {
        let Some(mut j) = above else { return false };
        let mut air = 0;
        loop {
            let c = b.cells[j];
            if get(c.sp).phase == Phase::Static {
                break;
            }
            if c.sp == AIR {
                air += 1;
            }
            if j < W {
                break;
            }
            j -= W;
        }
        if air < pushes {
            return false;
        }
    }
    let st = b.stamp();
    // A burning reaction shows as flame where its gases go.
    let burns = matches!(r.rate, Rate::Ignites { .. });
    for (i, j) in p.slots.iter().chain(room.iter()).enumerate() {
        let cell = match products.get(i) {
            Some(s) => Cell {
                lit: if burns && get(*s).phase == Phase::Gas {
                    FLAME_TICKS
                } else {
                    0
                },
                ..make(*s, t_out)
            },
            None => Cell {
                o2: 0,
                ..Cell::new(AIR, t_out)
            },
        };
        b.cells[*j] = Cell { stamp: st, ..cell };
    }
    for (j, take) in &p.air {
        b.cells[*j].o2 -= take;
        b.cells[*j].t = t_out;
    }
    if let Some((j, left)) = p.part {
        b.cells[j] = Cell {
            o2: left,
            stamp: st,
            ..Cell::new(AIR, b.cells[j].t)
        };
    }
    if let Some(a) = above {
        for i in 0..pushes {
            let s = products[p.slots.len() + room.len() + i];
            b.insert(
                a,
                Cell {
                    stamp: st,
                    ..make(s, t_out)
                },
            );
        }
    }
    b.record(r.name);
    true
}

/// The reaction pass.
pub(crate) fn run(b: &mut Bench) {
    let st = b.stamp();
    let flip = b.tick % 2 == 1;
    for y in 0..crate::H {
        for i in 0..W {
            let x = if flip { W - 1 - i } else { i };
            let k = y * W + x;
            let sp = b.cells[k].sp;
            if b.by_species[usize::from(sp)].is_empty() || b.cells[k].stamp == st {
                continue;
            }
            // A reaction in solution goes at its own temperature; a flame is
            // lit by the hottest cell within two.
            let own = b.cells[k].t;
            let mut hottest = own;
            for dy in -2..=2isize {
                for dx in -2..=2isize {
                    if let Some(j) = b.at(x as isize + dx, y as isize + dy) {
                        hottest = hottest.max(b.cells[j].t);
                    }
                }
            }
            let order = (b.tick as usize + x) % 8;
            let list = b.by_species[usize::from(sp)].clone();
            // A fuel that can burn clean or dirty: in fresh air it burns
            // clean (or waits a moment for more air); once the air all round
            // has gone stale (a jar, a closed room) it burns dirty, making
            // carbon monoxide or soot; in air staler still it goes out.
            let burns = list
                .iter()
                .filter(|ri| matches!(b.reactions[**ri].rate, Rate::Ignites { .. }))
                .count();
            // Carbon monoxide from a dirty flame burns on only in fresh air.
            let picky = burns > 1 || sp == sp::CO;
            let air = if picky && hottest >= LOWEST_IGNITION {
                air_o2(b, x, y)
            } else {
                u32::from(AIR_O2)
            };
            let mut nth = 0;
            for ri in list {
                let r = &b.reactions[ri];
                if picky && matches!(r.rate, Rate::Ignites { .. }) {
                    nth += 1;
                    let clean = nth == 1;
                    if air < OUT_O2 || clean == (air < STALE_O2) {
                        continue;
                    }
                }
                let t = if matches!(r.rate, Rate::Ignites { .. }) {
                    hottest
                } else {
                    own
                };
                let mut p = chance_of(r.rate, t);
                if p <= 0.0 {
                    break;
                }
                // Concentration: a reaction in solution goes faster the more
                // of its partner is around, to the power of how many partner
                // packets the equation takes (zinc takes two H+: second order).
                if let (Rate::Arrhenius { .. }, Some((partner, n))) = (r.rate, r.b) {
                    let near = N8
                        .iter()
                        .filter(|(dx, dy)| {
                            b.at(x as isize + dx, y as isize + dy)
                                .is_some_and(|j| b.cells[j].sp == partner)
                        })
                        .count();
                    let c = near as f64 / 8.0;
                    p *= if n >= 2 { c * c } else { c };
                }
                let Some(pl) = plan(b, r, k, order) else {
                    continue;
                };
                if b.chance(p) {
                    apply(b, ri, k, &pl);
                }
                break;
            }
        }
    }
    electrolysis(b);
}

/// Air with under about 8 % oxygen (fresh air has 21 %) is stale: a flame
/// in it burns dirty. (The mean takes in the flame's own spent air, so it
/// reads lower than the air a little way off.)
const STALE_O2: u32 = 80;
/// Under about 4 %, a flame goes out.
const OUT_O2: u32 = 40;
/// Below every flame's ignition temperature there is nothing to check.
const LOWEST_IGNITION: f64 = 600.0;

/// The mean oxygen, per air cell, within 12 cells of (x, y), taking every
/// other cell.
fn air_o2(b: &Bench, x: usize, y: usize) -> u32 {
    let (mut o2, mut n) = (0u32, 0u32);
    for dy in (-12..=12isize).step_by(2) {
        for dx in (-12..=12isize).step_by(2) {
            if let Some(j) = b.at(x as isize + dx, y as isize + dy)
                && b.cells[j].sp == AIR
            {
                o2 += u32::from(b.cells[j].o2);
                n += 1;
            }
        }
    }
    o2.checked_div(n).unwrap_or(0)
}

/// With the power on, water next to the negative electrode gives hydrogen;
/// the oxygen left over bubbles off the positive electrode, one oxygen packet
/// for every two hydrogen. Pure water barely conducts: it needs some salt,
/// acid or alkali in it.
fn electrolysis(b: &mut Bench) {
    if !b.power {
        return;
    }
    let ions = b
        .cells
        .iter()
        .any(|c| matches!(c.sp, sp::SALT | sp::HCL | sp::NAOH | sp::VINEGAR));
    if !ions {
        return;
    }
    let st = b.stamp();
    for k in 0..b.cells.len() {
        let e = b.cells[k].sp;
        if e != sp::CATHODE && e != sp::ANODE {
            continue;
        }
        let (x, y) = ((k % W) as isize, (k / W) as isize);
        for (dx, dy) in N4 {
            let Some(j) = b.at(x + dx, y + dy) else {
                continue;
            };
            let c = b.cells[j];
            if !(c.sp == sp::WATER || c.sp == sp::SALT)
                || c.water < PACKET_MOL
                || c.stamp == st
                || !b.chance(0.02)
            {
                continue;
            }
            let gas = if e == sp::CATHODE {
                sp::H2
            } else if *b.pending_o() >= 2 {
                sp::O2
            } else {
                continue;
            };
            // A bubble forms at the electrode; the liquid it takes the place
            // of is pushed out to the nearest free surface.
            let Some(free) = b.nearest_air(j) else {
                continue;
            };
            let mut liquid = c;
            liquid.water -= PACKET_MOL;
            liquid.stamp = st;
            b.cells[free] = liquid;
            b.cells[j] = Cell {
                stamp: st,
                ..Cell::new(gas, c.t)
            };
            if gas == sp::H2 {
                *b.pending_o() += 1;
                b.record("electrolysis_hydrogen");
            } else {
                *b.pending_o() -= 2;
                b.record("electrolysis_oxygen");
            }
        }
    }
}

/// Atoms on each side of every reaction, for the tests: each species's
/// formula from the database.
#[must_use]
pub fn atoms_balance(db: &Database, r: &Reaction) -> bool {
    use sandbox_chem::formula::Counts;
    let add = |into: &mut Counts, s: u8, n: u32| {
        if n == 0 {
            return;
        }
        if let Some(sub) = get(s).substance.and_then(|id| db.get(id)) {
            for (z, c) in &sub.counts {
                *into.entry(*z).or_insert(0) += c * n;
            }
        }
    };
    let mut left = Counts::new();
    let mut right = Counts::new();
    add(&mut left, r.a, 1000);
    if let Some((b, n)) = r.b {
        add(&mut left, b, 1000 * u32::from(n));
    }
    if r.o2 > 0 {
        *left.entry(8).or_insert(0) += 2 * u32::from(r.o2);
    }
    for p in r.products {
        add(&mut right, *p, 1000);
    }
    add(&mut right, sp::STEAM, 1000 * u32::from(r.water_formed));
    left == right
}
