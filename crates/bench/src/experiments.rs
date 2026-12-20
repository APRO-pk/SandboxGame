//! The curriculum experiments, set up on the bench. Each returns the bench
//! and where its instruments sit, so the panel can read them.

use crate::species::{self as sp};
use crate::{AMBIENT_K, Bench, H, Rect, Source, W};

/// Where an experiment's instruments read.
#[derive(Clone, Debug, PartialEq)]
pub struct Instruments {
    /// What sits on the balance.
    pub balance: Option<Rect>,
    /// Gas syringes or collecting tubes.
    pub gas: Vec<(&'static str, Rect)>,
    /// Thermometers.
    pub thermometers: Vec<(&'static str, usize, usize)>,
    /// A pH meter.
    pub ph: Option<Rect>,
}

/// An experiment from the curriculum list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Experiment {
    pub id: &'static str,
    pub title: &'static str,
    /// Which level it suits: 1 observe, 2 calculate, 3 model.
    pub level: u8,
    pub question: &'static str,
}

pub const EXPERIMENTS: [Experiment; 7] = [
    Experiment {
        id: "gas_volume",
        title: "Baking soda and vinegar",
        level: 1,
        question: "How much gas does a spoon of baking soda give, and where does the mass go?",
    },
    Experiment {
        id: "electrolysis",
        title: "Splitting water",
        level: 1,
        question: "Why is there twice as much gas at one electrode?",
    },
    Experiment {
        id: "fuel_heat",
        title: "A fuel heats water",
        level: 2,
        question: "How much heat does burning ethanol give per mole, and why is the measured value lower than the book?",
    },
    Experiment {
        id: "methane_air",
        title: "Methane with and without enough air",
        level: 1,
        question: "What changes when a flame runs short of oxygen?",
    },
    Experiment {
        id: "rate",
        title: "Rate, temperature and concentration",
        level: 2,
        question: "How do heat and stronger acid change how fast zinc fizzes?",
    },
    Experiment {
        id: "equilibrium",
        title: "A brown gas in hot and cold",
        level: 3,
        question: "Which way does 2 NO2 ⇌ N2O4 shift when heated?",
    },
    Experiment {
        id: "propellant",
        title: "Choosing a propellant",
        level: 2,
        question: "Which fuel and oxidiser give the most push per kilogram?",
    },
];

/// Glass walls round `r` on three sides (open at the top).
pub fn beaker(b: &mut Bench, r: Rect) {
    for y in r.y0..r.y1 {
        b.set(r.x0, y, sp::GLASS);
        b.set(r.x1 - 1, y, sp::GLASS);
    }
    for x in r.x0..r.x1 {
        b.set(x, r.y1 - 1, sp::GLASS);
    }
}

/// Glass walls all round `r`.
pub fn sealed(b: &mut Bench, r: Rect) {
    beaker(b, r);
    for x in r.x0..r.x1 {
        b.set(x, r.y0, sp::GLASS);
    }
}

/// The inside of a vessel drawn with `beaker` or `sealed` round `r`.
#[must_use]
pub const fn inside(r: Rect) -> Rect {
    Rect::new(r.x0 + 1, r.y0 + 1, r.x1 - 1, r.y1 - 1)
}

pub fn bench_top(b: &mut Bench) {
    b.fill(Rect::new(0, H - 6, W, H), sp::STEEL);
}

/// Sets up an experiment by id.
#[must_use]
pub fn setup(id: &str, seed: u64) -> Option<(Bench, Instruments)> {
    let mut b = Bench::new(seed);
    bench_top(&mut b);
    let floor = H - 6;
    let inst = match id {
        "gas_volume" => {
            // A sealed flask: vinegar below, baking soda falling in, and the
            // gas pushes into a syringe on top.
            let flask = Rect::new(120, floor - 70, 200, floor);
            sealed(&mut b, flask);
            let syringe = Rect::new(150, floor - 110, 170, flask.y0 + 1);
            sealed(
                &mut b,
                Rect::new(syringe.x0, syringe.y0, syringe.x1, syringe.y1 + 1),
            );
            for x in 151..169 {
                b.set(x, flask.y0, sp::AIR);
            }
            b.fill(Rect::new(121, floor - 25, 199, floor - 1), sp::VINEGAR);
            b.fill(Rect::new(150, floor - 60, 170, floor - 52), sp::BAKING_SODA);
            Instruments {
                // The flask and syringe are one closed system on the balance.
                balance: Some(Rect::new(flask.x0, syringe.y0, flask.x1, flask.y1)),
                gas: vec![(
                    "flask and syringe",
                    Rect::new(flask.x0, syringe.y0, flask.x1, flask.y1),
                )],
                thermometers: vec![("flask", 160, floor - 10)],
                ph: Some(inside(flask)),
            }
        }
        "electrolysis" => {
            let tank = Rect::new(90, floor - 60, 230, floor);
            beaker(&mut b, tank);
            b.fill(Rect::new(91, floor - 50, 229, floor - 1), sp::WATER);
            // A little salt so the water conducts.
            for x in (95..225).step_by(9) {
                b.set(x, floor - 3, sp::SALT);
            }
            // Two collecting tubes full of water, open at the bottom.
            for (x0, e) in [(115, sp::CATHODE), (185, sp::ANODE)] {
                for y in floor - 48..floor - 15 {
                    b.set(x0, y, sp::GLASS);
                    b.set(x0 + 20, y, sp::GLASS);
                }
                for x in x0..=x0 + 20 {
                    b.set(x, floor - 48, sp::GLASS);
                }
                b.fill(
                    Rect::new(x0 + 1, floor - 47, x0 + 20, floor - 15),
                    sp::WATER,
                );
                b.fill(Rect::new(x0 + 8, floor - 14, x0 + 13, floor - 4), e);
            }
            b.power = true;
            Instruments {
                balance: None,
                gas: vec![
                    ("hydrogen tube", Rect::new(116, floor - 47, 135, floor - 15)),
                    ("oxygen tube", Rect::new(186, floor - 47, 205, floor - 15)),
                ],
                thermometers: vec![],
                ph: Some(inside(tank)),
            }
        }
        "fuel_heat" => {
            // A spirit burner under a can of water on a tripod.
            let can = Rect::new(130, floor - 120, 190, floor - 75);
            b.fill(Rect::new(130, can.y1 - 1, 190, can.y1), sp::STEEL);
            for y in can.y0..can.y1 {
                b.set(can.x0, y, sp::STEEL);
                b.set(can.x1 - 1, y, sp::STEEL);
            }
            b.fill(Rect::new(131, can.y0 + 8, 189, can.y1 - 1), sp::WATER);
            // It stands on a tripod tall enough for air to reach the flame.
            for x in [can.x0 + 2, can.x1 - 3] {
                b.fill(Rect::new(x, can.y1, x + 1, floor), sp::STEEL);
            }
            // A spirit burner: a dish of ethanol with a wick through its
            // glass lid.
            let burner = Rect::new(148, floor - 12, 172, floor);
            sealed(&mut b, burner);
            b.fill(Rect::new(149, floor - 11, 171, floor - 1), sp::ETHANOL);
            b.fill(Rect::new(159, floor - 13, 162, floor - 2), sp::WICK);
            b.splint(160, floor - 14, 60);
            Instruments {
                balance: Some(burner),
                gas: vec![],
                thermometers: vec![("water", 160, can.y1 - 10)],
                ph: None,
            }
        }
        "methane_air" => {
            // Two burners: one in the open, one under a jar with little air.
            for (x, jar) in [(90usize, false), (230, true)] {
                b.fill(Rect::new(x - 2, floor - 10, x + 3, floor), sp::STEEL);
                b.set(x, floor - 10, sp::AIR);
                b.sources.push(Source {
                    x,
                    y: floor - 11,
                    sp: sp::METHANE,
                    every: 2,
                    on: true,
                });
                if jar {
                    sealed(&mut b, Rect::new(x - 25, floor - 70, x + 26, floor + 1));
                    b.fill(Rect::new(x - 2, floor - 10, x + 3, floor - 9), sp::STEEL);
                    b.sources.last_mut().unwrap_or_else(|| unreachable!()).y = floor - 12;
                }
                b.splint(x, floor - 14, 60);
            }
            Instruments {
                balance: None,
                gas: vec![
                    ("open air", Rect::new(60, 0, 120, floor - 10)),
                    ("jar", Rect::new(206, floor - 69, 255, floor - 10)),
                ],
                thermometers: vec![
                    ("open flame", 90, floor - 20),
                    ("jar flame", 230, floor - 20),
                ],
                ph: None,
            }
        }
        "rate" => {
            // The same zinc in three beakers: cool acid, warm acid, and
            // weaker (half water) cool acid.
            let mut thermometers = Vec::new();
            let mut gas = Vec::new();
            for (i, (name, warm, weak)) in [
                ("cool", false, false),
                ("warm", true, false),
                ("weak", false, true),
            ]
            .into_iter()
            .enumerate()
            {
                let x0 = 40 + i * 90;
                let r = Rect::new(x0, floor - 50, x0 + 60, floor);
                beaker(&mut b, r);
                let liquid = Rect::new(x0 + 1, floor - 30, x0 + 59, floor - 1);
                b.fill(liquid, sp::HCL);
                if weak {
                    for y in liquid.y0..liquid.y1 {
                        for x in liquid.x0..liquid.x1 {
                            if (x + y) % 2 == 0 {
                                b.set(x, y, sp::WATER);
                            }
                        }
                    }
                }
                b.fill(
                    Rect::new(x0 + 20, floor - 40, x0 + 40, floor - 36),
                    sp::ZINC,
                );
                if warm {
                    b.heat(liquid, 323.15);
                    b.fill(Rect::new(x0, floor - 1, x0 + 60, floor), sp::HEATER);
                    b.heat(Rect::new(x0, floor - 1, x0 + 60, floor), 323.15);
                }
                gas.push((name, Rect::new(x0 + 1, 0, x0 + 59, floor - 1)));
                thermometers.push((name, x0 + 30, floor - 10));
            }
            Instruments {
                balance: None,
                gas,
                thermometers,
                ph: None,
            }
        }
        "equilibrium" => {
            // One sealed tube of brown gas: the left half in an ice bath, the
            // right half on a hot plate.
            let tube = Rect::new(60, floor - 40, 260, floor - 10);
            sealed(&mut b, tube);
            b.set(160, floor - 35, sp::GLASS);
            for y in tube.y0..tube.y1 {
                b.set(160, y, sp::GLASS);
            }
            for y in tube.y0 + 1..tube.y1 - 1 {
                for x in tube.x0 + 1..tube.x1 - 1 {
                    if x != 160 {
                        // A third nitrogen (air with no oxygen) as carrier.
                        match (x * 7 + y * 3) % 3 {
                            0 => b.set(x, y, sp::N2O4),
                            1 => b.set(x, y, sp::NO2),
                            _ => {
                                b.set(x, y, sp::AIR);
                                b.nitrogen(x, y);
                            }
                        }
                    }
                }
            }
            let cold = Rect::new(60, floor - 9, 160, floor - 6);
            let hot = Rect::new(161, floor - 9, 260, floor - 6);
            // The tube has been sitting in its baths.
            b.heat(inside(Rect::new(60, tube.y0, 161, tube.y1)), 263.15);
            b.heat(inside(Rect::new(160, tube.y0, 261, tube.y1)), 373.15);
            b.fill(cold, sp::HEATER);
            b.heat(cold, 263.15);
            b.fill(hot, sp::HEATER);
            b.heat(hot, 373.15);
            for x in [60, 159] {
                b.fill(Rect::new(x, tube.y0, x + 1, floor - 9), sp::HEATER);
                b.heat(Rect::new(x, tube.y0, x + 1, floor - 9), 263.15);
            }
            for x in [161, 259] {
                b.fill(Rect::new(x, tube.y0, x + 1, floor - 9), sp::HEATER);
                b.heat(Rect::new(x, tube.y0, x + 1, floor - 9), 373.15);
            }
            Instruments {
                balance: None,
                gas: vec![
                    ("cold side", inside(Rect::new(60, tube.y0, 161, tube.y1))),
                    ("hot side", inside(Rect::new(160, tube.y0, 261, tube.y1))),
                ],
                thermometers: vec![
                    ("cold side", 110, floor - 25),
                    ("hot side", 210, floor - 25),
                ],
                ph: None,
            }
        }
        "propellant" => {
            // A small test burn: methane jet in open air. The comparison with
            // engine numbers is on the panel.
            b.fill(Rect::new(158, floor - 10, 163, floor), sp::STEEL);
            b.set(160, floor - 10, sp::AIR);
            b.sources.push(Source {
                x: 160,
                y: floor - 11,
                sp: sp::METHANE,
                every: 1,
                on: true,
            });
            b.splint(160, floor - 14, 60);
            Instruments {
                balance: None,
                gas: vec![],
                thermometers: vec![("flame", 160, floor - 25)],
                ph: None,
            }
        }
        _ => return None,
    };
    let _ = (AMBIENT_K, W);
    Some((b, inst))
}
