//! The scenario roller: a seed rolls a whole mission (goal, world, judge
//! and limits), and an eight-letter seed code gives the same mission on any
//! computer. The daily code is the same for everyone on a given date.

use sandbox_core::rng::Rng;
use sandbox_formats::mission::{Goal, Judge, MissionFile};
use sandbox_orbits::planet;
use serde::{Deserialize, Serialize};

/// Crockford base32: no I, L, O or U, so codes are easy to read out.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const CODE_LEN: usize = 8;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rolled {
    pub code: String,
    /// The material planet it happens on, if not Earth.
    pub world: Option<String>,
    pub mission: MissionFile,
}

/// The code for a seed (its low 40 bits).
#[must_use]
pub fn code_of(seed: u64) -> String {
    (0..CODE_LEN)
        .rev()
        .map(|i| char::from(ALPHABET[((seed >> (i * 5)) & 31) as usize]))
        .collect()
}

/// The seed for a code. Case, spaces and dashes don't matter, and O, I and
/// L read as 0, 1 and 1.
///
/// # Errors
/// Not eight letters from the code alphabet.
pub fn seed_of(code: &str) -> Result<u64, String> {
    let clean: Vec<u8> = code
        .bytes()
        .filter(|b| !matches!(b, b' ' | b'-'))
        .map(|b| match b.to_ascii_uppercase() {
            b'O' => b'0',
            b'I' | b'L' => b'1',
            c => c,
        })
        .collect();
    if clean.len() != CODE_LEN {
        return Err(format!("a seed code has {CODE_LEN} letters and digits"));
    }
    let mut seed = 0u64;
    for c in clean {
        let v = ALPHABET
            .iter()
            .position(|a| *a == c)
            .ok_or_else(|| format!("\"{}\" is not in a seed code", char::from(c)))?;
        seed = (seed << 5) | v as u64;
    }
    Ok(seed)
}

/// The day's seed: the same for everyone on that date.
#[must_use]
pub fn daily(year: i32, month: u32, day: u32) -> u64 {
    #[allow(clippy::cast_sign_loss)]
    let d = (year as u64) * 10_000 + u64::from(month) * 100 + u64::from(day);
    let mut r = Rng::new(d ^ 0x5EED_DA11);
    r.next_u64() & ((1 << 40) - 1)
}

fn pick<T: Copy>(r: &mut Rng, xs: &[T]) -> T {
    #[allow(clippy::cast_possible_truncation)]
    xs[(r.next_u64() % xs.len() as u64) as usize]
}

/// 120000 as "120 000".
fn grouped(x: f64) -> String {
    let s = format!("{x:.0}");
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// Rolls the mission for a seed.
#[must_use]
pub fn roll(seed: u64) -> Rolled {
    let seed = seed & ((1 << 40) - 1);
    let mut r = Rng::new(seed ^ 0xC0DE_5EED);
    let worlds: [Option<&str>; 6] = [
        None,
        None,
        Some("mars"),
        Some("iron_world"),
        Some("water_world"),
        Some("ice_moon"),
    ];
    let world = pick(&mut r, &worlds);
    let (g, air, place) = match world.and_then(planet::preset) {
        Some(d) => {
            let rep = d.report().ok();
            (
                rep.as_ref().map_or(1.0, |x| x.gravity_scale),
                rep.as_ref().map_or(1.0, |x| x.air_density_scale),
                d.name,
            )
        }
        None => (
            pick(&mut r, &[0.5, 0.75, 1.0, 1.0, 1.25]),
            pick(&mut r, &[0.0, 0.5, 1.0, 1.0, 2.0]),
            "Earth".to_string(),
        ),
    };
    let g = (g * 100.0).round() / 100.0;
    let air = (air * 100.0).round() / 100.0;
    let kind = r.next_u64() % 4;
    let (goal, what) = match kind {
        0 => {
            let km = pick(&mut r, &[20.0, 40.0, 60.0, 100.0, 150.0]);
            (
                Goal::ReachAltitude {
                    altitude_m: km * 1000.0,
                },
                format!("Reach {km:.0} km"),
            )
        }
        1 => {
            let v = pick(&mut r, &[800.0, 1_200.0, 1_600.0, 2_000.0]);
            (
                Goal::ReachSpeed { speed_m_s: v },
                format!("Reach {v:.0} m/s"),
            )
        }
        2 => {
            let km = pick(&mut r, &[150.0, 200.0, 250.0, 300.0]);
            (
                Goal::ReachOrbit {
                    altitude_m: km * 1000.0,
                    tolerance_m: 50_000.0,
                },
                format!("Reach a {km:.0} km orbit"),
            )
        }
        _ => {
            let kg = pick(&mut r, &[100.0, 250.0, 500.0]);
            let km = pick(&mut r, &[50.0, 80.0, 120.0]);
            (
                Goal::CarryPayload {
                    payload_kg: kg,
                    altitude_m: km * 1000.0,
                    tolerance_m: 20_000.0,
                },
                format!("Carry {kg:.0} kg to {km:.0} km"),
            )
        }
    };
    let (judge, how) = match r.next_u64() % 4 {
        0 => (Judge::PassFail, String::new()),
        1 => (Judge::LeastMass, ", as light as you can".to_string()),
        2 => (
            Judge::FewestParts,
            ", with as few parts as you can".to_string(),
        ),
        _ => {
            let s = pick(&mut r, &[120.0, 240.0, 400.0]);
            (
                Judge::WithinTime { seconds: s },
                format!(", within {s:.0} s"),
            )
        }
    };
    let budget = pick(&mut r, &[None, Some(60_000.0), Some(120_000.0)]);
    let code = code_of(seed);
    let laws = if world.is_some() {
        format!("{place}: {g}× Earth's gravity, air {air}× as thick.")
    } else if (g - 1.0).abs() < 1e-9 && (air - 1.0).abs() < 1e-9 {
        "Earth as it is.".to_string()
    } else {
        format!("Earth with {g}× gravity and air {air}× as thick.")
    };
    let mut m = super::ideas::all()[0].mission();
    m.title = format!("{what}{how} · {code}");
    m.brief = format!(
        "Rolled from seed {code}. {laws}{} Anyone who types this code gets the same mission.",
        budget.map_or(String::new(), |b| format!(
            " Budget {} credits.",
            grouped(b)
        ))
    );
    m.goal = goal;
    m.judge = judge;
    m.laws.gravity_scale = g;
    m.laws.air_density_scale = air;
    m.build.budget = budget;
    m.build.mass_limit_kg = None;
    m.build.allow_autopilot = matches!(m.goal, Goal::ReachOrbit { .. });
    m.hints = vec![
        "Which matters most here: thrust to lift off, or speed for the goal?".into(),
        format!("With {g}× gravity, every kilogram weighs {g}× as much at lift-off."),
        if air > 1.0 {
            "Thick air: climb straight up first and turn late.".into()
        } else if air < 0.2 {
            "Almost no air: you can turn early and fly flat.".into()
        } else {
            "Start your turn a few kilometres up.".into()
        },
    ];
    Rolled {
        code,
        world: world.map(str::to_string),
        mission: m,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip_and_forgive_typing() {
        for seed in [0u64, 1, 31, 32, 123_456_789, (1 << 40) - 1] {
            assert_eq!(seed_of(&code_of(seed)), Ok(seed));
        }
        let c = code_of(987_654_321);
        assert_eq!(seed_of(&c.to_lowercase()), Ok(987_654_321));
        assert_eq!(
            seed_of(&format!("{}-{}", &c[..4], &c[4..])),
            Ok(987_654_321)
        );
        assert_eq!(seed_of("0000000O"), seed_of("00000000"));
        assert!(seed_of("ABC").is_err());
        assert!(seed_of("ABCDEFGU").is_err());
    }

    #[test]
    fn a_code_rolls_the_same_mission_every_time() {
        let a = roll(seed_of("7K3QX2MD").expect("seed"));
        let b = roll(seed_of("7k3q-x2md").expect("seed"));
        assert_eq!(a, b);
        assert_eq!(a.code, "7K3QX2MD");
        assert!(a.mission.title.ends_with("7K3QX2MD"));
    }

    #[test]
    fn rolls_vary_and_stay_flyable() {
        let mut titles = std::collections::BTreeSet::new();
        let mut worlds = std::collections::BTreeSet::new();
        for seed in 0..300 {
            let r = roll(seed);
            assert!(r.mission.laws.gravity_scale > 0.0 && r.mission.laws.gravity_scale <= 5.0);
            assert!(r.mission.laws.air_density_scale >= 0.0);
            assert_eq!(r.mission.hints.len(), 3);
            titles.insert(
                r.mission
                    .title
                    .split(" · ")
                    .next()
                    .unwrap_or("")
                    .to_string(),
            );
            worlds.insert(r.world.clone());
        }
        assert!(
            titles.len() > 40,
            "only {} different missions",
            titles.len()
        );
        assert!(worlds.len() >= 5);
    }

    #[test]
    fn the_daily_seed_depends_only_on_the_date() {
        assert_eq!(daily(2026, 12, 20), daily(2026, 12, 20));
        assert_ne!(daily(2026, 12, 20), daily(2026, 12, 21));
        assert!(daily(2026, 12, 20) < (1 << 40));
    }
}
