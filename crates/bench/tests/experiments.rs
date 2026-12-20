//! The bench does what the textbook says, and does it the same way every time.

use sandbox_bench::experiments::setup;
use sandbox_bench::react::atoms_balance;
use sandbox_bench::species::{self as sp, PACKET_MOL};
use sandbox_bench::{Bench, H, Rect, W};
use sandbox_chem::substances::Database;

fn run(b: &mut Bench, ticks: u32) {
    for _ in 0..ticks {
        b.step();
    }
}

#[test]
fn every_reaction_balances_its_atoms() {
    let db = Database::builtin().unwrap();
    let b = Bench::new(1);
    for r in b.reactions() {
        assert!(atoms_balance(&db, r), "{} does not balance", r.name);
    }
}

#[test]
fn the_same_seed_gives_the_same_bench() {
    let (mut a, _) = setup("methane_air", 7).unwrap();
    let (mut b, _) = setup("methane_air", 7).unwrap();
    let (mut c, _) = setup("methane_air", 8).unwrap();
    run(&mut a, 400);
    run(&mut b, 400);
    run(&mut c, 400);
    assert_eq!(a.state_hash(), b.state_hash());
    assert_ne!(a.state_hash(), c.state_hash());
}

#[test]
fn baking_soda_and_vinegar_fizz_cool_and_keep_their_mass() {
    let (mut b, inst) = setup("gas_volume", 1).unwrap();
    let scale = inst.balance.unwrap();
    let before = b.mass_g(scale);
    let t0 = b.temperature_k(160, H - 16);
    run(&mut b, 900);
    let runs = b
        .reactions_run()
        .get("baking_soda_vinegar")
        .copied()
        .unwrap_or(0);
    assert!(runs > 50, "only {runs} runs");
    let (_, gas) = &inst.gas[0];
    let ml = b.gas_ml(*gas);
    // Every run gives one packet of carbon dioxide: 2.45 mL at 25 °C.
    assert!(
        (ml - runs as f64 * PACKET_MOL * 24_465.0).abs() < 1.0,
        "{ml} mL for {runs} runs"
    );
    // Closed flask: the mass does not change.
    assert!(
        (b.mass_g(scale) - before).abs() < 1e-9,
        "{} → {}",
        before,
        b.mass_g(scale)
    );
    // It takes in heat.
    assert!(b.temperature_k(160, H - 16) < t0, "did not cool");
}

#[test]
fn splitting_water_gives_two_hydrogen_for_each_oxygen() {
    let (mut b, _) = setup("electrolysis", 3).unwrap();
    run(&mut b, 1500);
    let all = Rect::new(0, 0, W, H);
    let h2 = b.moles(all, sp::H2) + b.escaped(sp::H2) as f64 * PACKET_MOL;
    let o2 = b.moles(all, sp::O2) + b.escaped(sp::O2) as f64 * PACKET_MOL;
    assert!(h2 > 20.0 * PACKET_MOL, "{h2}");
    let ratio = h2 / o2;
    assert!((1.8..2.3).contains(&ratio), "{ratio}");
    // Pure water does not conduct.
    let (mut pure, _) = setup("electrolysis", 3).unwrap();
    for c in 0..W * H {
        let (x, y) = (c % W, c / W);
        if pure.cell(x, y).sp == sp::SALT {
            pure.set(x, y, sp::WATER);
        }
    }
    run(&mut pure, 300);
    assert_eq!(pure.moles(all, sp::H2), 0.0);
}

#[test]
fn burning_ethanol_warms_the_water_and_loses_mass() {
    let (mut b, inst) = setup("fuel_heat", 5).unwrap();
    let (_, x, y) = inst.thermometers[0];
    let t0 = b.temperature_k(x, y);
    let m0 = b.mass_g(inst.balance.unwrap());
    run(&mut b, 3600);
    let r = b.reactions_run();
    let burnt = ["ethanol_burns", "ethanol_surface_burns"]
        .iter()
        .map(|n| r.get(n).copied().unwrap_or(0))
        .sum::<u64>();
    assert!(burnt > 20, "{burnt}");
    assert!(b.mass_g(inst.balance.unwrap()) < m0);
    assert!(
        b.temperature_k(x, y) > t0 + 0.5,
        "{} → {}",
        t0,
        b.temperature_k(x, y)
    );
}

#[test]
fn a_flame_short_of_air_makes_carbon_monoxide_or_soot() {
    let (mut b, _) = setup("methane_air", 11).unwrap();
    run(&mut b, 2400);
    let r = b.reactions_run();
    let complete = r.get("methane_burns").copied().unwrap_or(0);
    let poor = r.get("methane_burns_poorly").copied().unwrap_or(0)
        + r.get("methane_soot").copied().unwrap_or(0);
    assert!(complete > 100, "complete {complete}");
    assert!(poor > 0, "the jar never ran short");
    // The jar's flame starves; the open one keeps going: CO or soot is only
    // in the jar.
    let jar = Rect::new(206, 0, 256, H);
    let open = Rect::new(40, 0, 140, H);
    let bad = |r| b.moles(r, sp::CO) + b.moles(r, sp::SOOT);
    assert!(bad(jar) > bad(open), "jar {} open {}", bad(jar), bad(open));
}

#[test]
fn warm_and_strong_acid_react_faster() {
    let (mut b, _) = setup("rate", 2).unwrap();
    run(&mut b, 1200);
    let made = |x0: usize| b.moles(Rect::new(x0, 0, x0 + 60, H), sp::ZNCL2);
    let (cool, warm, weak) = (made(40), made(130), made(220));
    assert!(warm > cool * 1.5, "warm {warm} cool {cool}");
    assert!(cool > weak, "cool {cool} weak {weak}");
}

#[test]
fn nitrogen_dioxide_is_browner_on_the_hot_side() {
    let (mut b, inst) = setup("equilibrium", 4).unwrap();
    run(&mut b, 3000);
    let share = |r| {
        let no2 = b.moles(r, sp::NO2);
        let n2o4 = b.moles(r, sp::N2O4);
        no2 / (no2 + 2.0 * n2o4)
    };
    let (cold, hot) = (share(inst.gas[0].1), share(inst.gas[1].1));
    assert!(hot > cold + 0.1, "hot {hot} cold {cold}");
}

#[test]
fn water_boils_and_ice_melts_with_latent_heat() {
    let mut b = Bench::new(9);
    b.fill(Rect::new(100, 170, 140, 180), sp::HEATER);
    b.heat(Rect::new(100, 170, 140, 180), 600.0);
    b.fill(Rect::new(100, 160, 140, 170), sp::WATER);
    b.fill(Rect::new(200, 160, 210, 170), sp::ICE);
    b.heat(Rect::new(200, 160, 210, 170), 263.15);
    run(&mut b, 3000);
    let all = Rect::new(0, 0, W, H);
    assert!(
        b.moles(all, sp::STEAM) + b.escaped(sp::STEAM) as f64 * PACKET_MOL > 0.0,
        "no steam"
    );
    assert!(
        b.moles(Rect::new(190, 0, 220, H), sp::WATER) > 0.0,
        "no ice melted"
    );
}
