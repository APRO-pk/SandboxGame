//! Free n-body gravity: every body pulls on every other, with massless test
//! particles that feel the pull but give none. Leapfrog steps (kick, drift,
//! kick) keep energy from creeping, and a fixed step keeps replays exact.
//!
//! The Lagrange points of a pair of bodies are worked out in the frame that
//! turns with them: L1–L3 on the line through both by bisection, L4 and L5
//! at the corners of equal triangles. L4 and L5 hold a particle only while
//! the smaller body has less than about 1/25 of the pair's mass (Routh).

use crate::G;
use sandbox_core::det_math;
use sandbox_core::hash::StateHasher;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Body {
    pub name: String,
    /// kg; zero for a test particle.
    pub mass_kg: f64,
    pub radius_m: f64,
    pub pos: [f64; 2],
    pub vel: [f64; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Scene {
    pub id: String,
    pub name: String,
    pub about: String,
    pub bodies: Vec<Body>,
    pub step_s: f64,
    /// The pair whose turning frame is drawn and whose Lagrange points are
    /// marked, if any.
    pub pair: Option<(usize, usize)>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Track {
    pub name: String,
    pub test: bool,
    /// Sampled positions, m, in the still frame.
    pub still: Vec<[f64; 2]>,
    /// The same in the frame turning with the pair (pair scenes only).
    pub turning: Vec<[f64; 2]>,
    /// Where it hit a body, by name.
    pub crashed_into: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Run {
    pub days: f64,
    pub tracks: Vec<Track>,
    /// L1 to L5 in the turning frame, m, from the pair's balance point.
    pub lagrange: Vec<[f64; 2]>,
    /// The furthest each test particle wandered from where it started in the
    /// turning frame, as a share of the pair's distance.
    pub drift: Vec<(String, f64)>,
    /// Total energy change over the run, as a share of the start.
    pub energy_drift: f64,
    pub hash: u64,
}

fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn len(a: [f64; 2]) -> f64 {
    (a[0] * a[0] + a[1] * a[1]).sqrt()
}

/// Where L1 to L5 sit for a pair with mass ratio `mu` = m2 / (m1 + m2), at
/// distance 1, measured from the balance point along the line to the second.
#[must_use]
pub fn lagrange_unit(mu: f64) -> [[f64; 2]; 5] {
    // Net pull plus the turning frame's outward push, along the line.
    let f = |x: f64| {
        let a = x + mu;
        let b = x - 1.0 + mu;
        x - (1.0 - mu) * a / (a.abs() * a * a) - mu * b / (b.abs() * b * b)
    };
    let root = |lo: f64, hi: f64| {
        let (mut a, mut b) = (lo, hi);
        let fa = f(a);
        for _ in 0..200 {
            let m = 0.5 * (a + b);
            if (f(m) > 0.0) == (fa > 0.0) {
                a = m;
            } else {
                b = m;
            }
        }
        0.5 * (a + b)
    };
    let e = 1e-9;
    let h = 3f64.sqrt() / 2.0;
    [
        [root(-mu + e, 1.0 - mu - e), 0.0],
        [root(1.0 - mu + e, 2.0), 0.0],
        [root(-2.0, -mu - e), 0.0],
        [0.5 - mu, h],
        [0.5 - mu, -h],
    ]
}

/// The mass ratio above which L4 and L5 stop holding particles.
pub const ROUTH: f64 = 0.038_52;

fn circular_pair(
    m1: f64,
    m2: f64,
    d: f64,
    r1: f64,
    r2: f64,
    n1: &str,
    n2: &str,
) -> (Vec<Body>, f64) {
    let m = m1 + m2;
    let w = (G * m / (d * d * d)).sqrt();
    let x1 = -d * m2 / m;
    let x2 = d * m1 / m;
    (
        vec![
            Body {
                name: n1.into(),
                mass_kg: m1,
                radius_m: r1,
                pos: [x1, 0.0],
                vel: [0.0, w * x1],
            },
            Body {
                name: n2.into(),
                mass_kg: m2,
                radius_m: r2,
                pos: [x2, 0.0],
                vel: [0.0, w * x2],
            },
        ],
        w,
    )
}

fn with_lagrange_particles(mut bodies: Vec<Body>, d: f64, w: f64, mu: f64) -> Vec<Body> {
    for (i, p) in lagrange_unit(mu).iter().enumerate() {
        // Nothing sits exactly on a point: a 0.1% nudge outwards shows which
        // points pull a particle back and which let it go.
        let pos = [p[0] * d * 1.001, p[1] * d * 1.001];
        bodies.push(Body {
            name: format!("L{}", i + 1),
            mass_kg: 0.0,
            radius_m: 0.0,
            pos,
            vel: [-w * pos[1], w * pos[0]],
        });
    }
    bodies
}

/// The ready-made scenes. `mass_scale` multiplies the second body's mass in
/// the pair scenes, to watch L4 and L5 fail past the Routh limit.
#[must_use]
pub fn scene(id: &str, mass_scale: f64) -> Option<Scene> {
    let k = mass_scale.clamp(0.01, 100.0);
    Some(match id {
        "earth_moon" => {
            let (m1, m2, d) = (5.972e24, 7.342e22 * k, 3.844e8);
            let (b, w) = circular_pair(m1, m2, d, 6.371e6, 1.737e6, "Earth", "Moon");
            Scene {
                id: id.into(),
                name: "Earth, Moon and the five Lagrange points".into(),
                about: "A particle at each Lagrange point, moving with the Moon. L4 and L5 hold; L1, L2 and L3 slowly let go.".into(),
                bodies: with_lagrange_particles(b, d, w, m2 / (m1 + m2)),
                step_s: 300.0,
                pair: Some((0, 1)),
            }
        }
        "sun_jupiter" => {
            let (m1, m2, d) = (1.989e30, 1.898e27 * k, 7.785e11);
            let (b, w) = circular_pair(m1, m2, d, 6.957e8, 6.99e7, "Sun", "Jupiter");
            Scene {
                id: id.into(),
                name: "Sun, Jupiter and the Trojan asteroids".into(),
                about: "Thousands of real asteroids share Jupiter's orbit, 60° ahead and behind it, at L4 and L5.".into(),
                bodies: with_lagrange_particles(b, d, w, m2 / (m1 + m2)),
                step_s: 86_400.0,
                pair: Some((0, 1)),
            }
        }
        "figure_eight" => {
            // Three equal stars chasing each other round a figure of eight
            // (Chenciner and Montgomery, 2000), scaled from G = m = 1 units.
            let (l, m) = (1.0e11, 2.0e30 * k);
            let t = (l * l * l / (G * m)).sqrt();
            let v = l / t;
            let p = [0.970_004_36, -0.243_087_53];
            let v3 = [-0.932_407_37, -0.864_731_46];
            let star = |n: &str, pos: [f64; 2], vel: [f64; 2]| Body {
                name: n.into(),
                mass_kg: m,
                radius_m: 7.0e8,
                pos: [pos[0] * l, pos[1] * l],
                vel: [vel[0] * v, vel[1] * v],
            };
            Scene {
                id: id.into(),
                name: "Three stars in a figure of eight".into(),
                about: "Three equal stars with no centre to orbit, chasing each other along one figure-of-eight path.".into(),
                bodies: vec![
                    star("Star A", p, [-v3[0] / 2.0, -v3[1] / 2.0]),
                    star("Star B", [-p[0], -p[1]], [-v3[0] / 2.0, -v3[1] / 2.0]),
                    star("Star C", [0.0, 0.0], v3),
                ],
                step_s: t / 2000.0,
                pair: None,
            }
        }
        "binary_planet" => {
            let (m1, m2, d) = (1.989e30, 1.2e30 * k, 3.0e10);
            let (mut b, _) = circular_pair(m1, m2, d, 6.957e8, 5.5e8, "Sun A", "Sun B");
            // A planet circling both suns from far out, like Kepler-16b.
            let r = 1.05e11;
            let vc = (G * (m1 + m2) / r).sqrt();
            b.push(Body {
                name: "Planet".into(),
                mass_kg: 5.97e24,
                radius_m: 6.4e6,
                pos: [r, 0.0],
                vel: [0.0, vc],
            });
            b.push(Body {
                name: "Too close".into(),
                mass_kg: 0.0,
                radius_m: 0.0,
                pos: [3.6e10, 0.0],
                vel: [0.0, (G * (m1 + m2) / 3.6e10).sqrt()],
            });
            Scene {
                id: id.into(),
                name: "A planet with two suns".into(),
                about: "Far out, a planet circles both suns calmly. Close in, the two suns fight over a particle and throw it away.".into(),
                bodies: b,
                step_s: 3_600.0,
                pair: Some((0, 1)),
            }
        }
        _ => return None,
    })
}

pub const SCENES: [&str; 4] = ["earth_moon", "sun_jupiter", "figure_eight", "binary_planet"];

fn accelerations(b: &[Body], alive: &[bool]) -> Vec<[f64; 2]> {
    let mut a = vec![[0.0; 2]; b.len()];
    for (j, src) in b.iter().enumerate() {
        if src.mass_kg <= 0.0 || !alive[j] {
            continue;
        }
        for (i, dst) in b.iter().enumerate() {
            if i == j || !alive[i] {
                continue;
            }
            let d = sub(src.pos, dst.pos);
            let r2 = d[0] * d[0] + d[1] * d[1] + 1.0e6;
            let s = G * src.mass_kg / (r2 * r2.sqrt());
            a[i][0] += s * d[0];
            a[i][1] += s * d[1];
        }
    }
    a
}

fn energy(b: &[Body]) -> f64 {
    let mut e = 0.0;
    for (i, x) in b.iter().enumerate() {
        e += 0.5 * x.mass_kg * (x.vel[0] * x.vel[0] + x.vel[1] * x.vel[1]);
        for y in &b[i + 1..] {
            if x.mass_kg > 0.0 && y.mass_kg > 0.0 {
                e -= G * x.mass_kg * y.mass_kg / len(sub(x.pos, y.pos));
            }
        }
    }
    e
}

fn turning(b: &[Body], pair: (usize, usize), p: [f64; 2]) -> [f64; 2] {
    let (m1, m2) = (b[pair.0].mass_kg, b[pair.1].mass_kg);
    let m = m1 + m2;
    let c = [
        (b[pair.0].pos[0] * m1 + b[pair.1].pos[0] * m2) / m,
        (b[pair.0].pos[1] * m1 + b[pair.1].pos[1] * m2) / m,
    ];
    let axis = sub(b[pair.1].pos, b[pair.0].pos);
    let th = det_math::atan2(axis[1], axis[0]);
    let (s, co) = (det_math::sin(th), det_math::cos(th));
    let r = sub(p, c);
    [co * r[0] + s * r[1], -s * r[0] + co * r[1]]
}

/// Runs a scene for `days`, keeping `samples` points per track.
#[must_use]
pub fn run(sc: &Scene, days: f64, samples: usize) -> Run {
    let mut b = sc.bodies.clone();
    let n = b.len();
    let steps = ((days.clamp(0.0, 1.0e6) * 86_400.0 / sc.step_s).round() as usize).min(2_000_000);
    let every = (steps / samples.max(1)).max(1);
    let dt = sc.step_s;
    let mut alive = vec![true; n];
    let mut crashed: Vec<Option<String>> = vec![None; n];
    let mut tracks: Vec<Track> = b
        .iter()
        .map(|x| Track {
            name: x.name.clone(),
            test: x.mass_kg <= 0.0,
            still: Vec::new(),
            turning: Vec::new(),
            crashed_into: None,
        })
        .collect();
    let start_turning: Vec<[f64; 2]> = b
        .iter()
        .map(|x| sc.pair.map_or([0.0; 2], |p| turning(&b, p, x.pos)))
        .collect();
    let e0 = energy(&b);
    let d0 = sc
        .pair
        .map_or(1.0, |p| len(sub(sc.bodies[p.1].pos, sc.bodies[p.0].pos)));
    let mut furthest = vec![0.0_f64; n];
    let mut record = |b: &[Body], tracks: &mut Vec<Track>| {
        for (i, x) in b.iter().enumerate() {
            tracks[i].still.push(x.pos);
            if let Some(p) = sc.pair {
                let q = turning(b, p, x.pos);
                furthest[i] = furthest[i].max(len(sub(q, start_turning[i])) / d0);
                tracks[i].turning.push(q);
            }
        }
    };
    record(&b, &mut tracks);
    let mut a = accelerations(&b, &alive);
    for s in 1..=steps {
        for i in 0..n {
            if alive[i] {
                b[i].vel[0] += 0.5 * dt * a[i][0];
                b[i].vel[1] += 0.5 * dt * a[i][1];
                b[i].pos[0] += dt * b[i].vel[0];
                b[i].pos[1] += dt * b[i].vel[1];
            }
        }
        a = accelerations(&b, &alive);
        for i in 0..n {
            if alive[i] {
                b[i].vel[0] += 0.5 * dt * a[i][0];
                b[i].vel[1] += 0.5 * dt * a[i][1];
            }
        }
        for i in 0..n {
            if !alive[i] {
                continue;
            }
            for j in 0..n {
                if i != j
                    && alive[j]
                    && b[j].mass_kg > b[i].mass_kg
                    && len(sub(b[i].pos, b[j].pos)) < b[j].radius_m + b[i].radius_m
                {
                    alive[i] = false;
                    crashed[i] = Some(b[j].name.clone());
                    break;
                }
            }
        }
        if s % every == 0 || s == steps {
            record(&b, &mut tracks);
        }
    }
    for (t, c) in tracks.iter_mut().zip(crashed) {
        t.crashed_into = c;
    }
    let mut h = StateHasher::default();
    for x in &b {
        h.f64(x.pos[0]);
        h.f64(x.pos[1]);
        h.f64(x.vel[0]);
        h.f64(x.vel[1]);
    }
    let (lagrange, drift) = match sc.pair {
        Some(p) => {
            let d = d0;
            let mu = sc.bodies[p.1].mass_kg / (sc.bodies[p.0].mass_kg + sc.bodies[p.1].mass_kg);
            let l = lagrange_unit(mu)
                .iter()
                .map(|q| [q[0] * d, q[1] * d])
                .collect();
            let drift = b
                .iter()
                .enumerate()
                .filter(|(_, x)| x.mass_kg <= 0.0)
                .map(|(i, x)| (x.name.clone(), furthest[i]))
                .collect();
            (l, drift)
        }
        None => (Vec::new(), Vec::new()),
    };
    Run {
        days,
        tracks,
        lagrange,
        drift,
        energy_drift: if e0 == 0.0 {
            0.0
        } else {
            (energy(&b) - e0) / e0.abs()
        },
        hash: h.finish(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drift(r: &Run, n: &str) -> f64 {
        r.drift
            .iter()
            .find(|(k, _)| k == n)
            .map(|x| x.1)
            .expect("particle")
    }

    #[test]
    fn lagrange_points_match_the_known_earth_moon_values() {
        let mu = 7.342e22 / (5.972e24 + 7.342e22);
        let l = lagrange_unit(mu);
        // L1 about 326 000 km and L2 about 449 000 km from Earth's centre.
        let from_earth = |x: f64| (x + mu) * 384_400.0;
        assert!(
            (from_earth(l[0][0]) - 326_400.0).abs() < 1_000.0,
            "{}",
            from_earth(l[0][0])
        );
        assert!(
            (from_earth(l[1][0]) - 448_900.0).abs() < 1_000.0,
            "{}",
            from_earth(l[1][0])
        );
        assert!(l[2][0] < -0.99);
    }

    #[test]
    fn l4_and_l5_hold_and_l1_lets_go() {
        let sc = scene("sun_jupiter", 1.0).expect("scene");
        let r = run(&sc, 12.0 * 4_333.0, 400);
        assert!(drift(&r, "L4") < 0.15, "{}", drift(&r, "L4"));
        assert!(drift(&r, "L5") < 0.15);
        assert!(r.energy_drift.abs() < 1e-6, "{}", r.energy_drift);
        // Round the Earth, L1 to L3 let go within a year.
        let em = run(&scene("earth_moon", 1.0).expect("scene"), 365.0, 400);
        for l in ["L1", "L2", "L3"] {
            assert!(drift(&em, l) > 0.25, "{l} {}", drift(&em, l));
        }
        assert!(drift(&em, "L4") < 0.2, "{}", drift(&em, "L4"));
    }

    #[test]
    fn past_the_routh_limit_l4_fails() {
        // Jupiter 100 times heavier: mu about 0.09, past 0.0385.
        let sc = scene("sun_jupiter", 100.0).expect("scene");
        let r = run(&sc, 12.0 * 4_333.0, 400);
        assert!(drift(&r, "L4") > 0.5, "{}", drift(&r, "L4"));
    }

    #[test]
    fn the_figure_eight_comes_back_round() {
        let sc = scene("figure_eight", 1.0).expect("scene");
        let period = 6.325_9 * 2000.0 * sc.step_s / 86_400.0;
        let r = run(&sc, period, 10);
        let start = sc.bodies[0].pos;
        let end = *r.tracks[0].still.last().expect("track");
        assert!(
            len(sub(start, end)) < 0.02 * 1.0e11,
            "{}",
            len(sub(start, end))
        );
    }

    #[test]
    fn the_planet_with_two_suns_keeps_its_orbit_and_the_close_one_does_not() {
        let sc = scene("binary_planet", 1.0).expect("scene");
        let r = run(&sc, 2_000.0, 100);
        let rad = |t: &Track| len(*t.still.last().expect("p"));
        let planet = r
            .tracks
            .iter()
            .find(|t| t.name == "Planet")
            .expect("planet");
        let close = r
            .tracks
            .iter()
            .find(|t| t.name == "Too close")
            .expect("close");
        assert!(
            (rad(planet) / 1.05e11 - 1.0).abs() < 0.15,
            "{}",
            rad(planet)
        );
        assert!(close.crashed_into.is_some() || (rad(close) / 3.6e10 - 1.0).abs() > 0.3);
    }

    #[test]
    fn runs_repeat_exactly() {
        let sc = scene("earth_moon", 1.0).expect("scene");
        assert_eq!(run(&sc, 30.0, 10).hash, run(&sc, 30.0, 10).hash);
    }
}
