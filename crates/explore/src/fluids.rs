//! Simplified fluids: flow in pipes and tanks, and flow around shapes.
//!
//! Pipes use the Darcy–Weisbach law with the friction of smooth pipes:
//! 64/Re when the flow is smooth (laminar), Blasius when it churns
//! (turbulent). Tanks drain by Torricelli's law. Flow around a shape uses a
//! lattice Boltzmann grid (D2Q9), which needs only adding and multiplying,
//! so it repeats exactly on every computer and shows the wake and the
//! swirling vortices behind a blunt shape.

use crate::G0;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Fluid {
    pub id: &'static str,
    pub name: &'static str,
    pub density_kg_m3: f64,
    /// Dynamic viscosity, Pa·s.
    pub viscosity_pa_s: f64,
}

pub const FLUIDS: [Fluid; 7] = [
    Fluid {
        id: "water",
        name: "Water",
        density_kg_m3: 998.0,
        viscosity_pa_s: 1.0e-3,
    },
    Fluid {
        id: "kerosene",
        name: "Kerosene",
        density_kg_m3: 810.0,
        viscosity_pa_s: 1.64e-3,
    },
    Fluid {
        id: "lox",
        name: "Liquid oxygen",
        density_kg_m3: 1_141.0,
        viscosity_pa_s: 1.9e-4,
    },
    Fluid {
        id: "lh2",
        name: "Liquid hydrogen",
        density_kg_m3: 71.0,
        viscosity_pa_s: 1.3e-5,
    },
    Fluid {
        id: "oil",
        name: "Engine oil",
        density_kg_m3: 880.0,
        viscosity_pa_s: 0.1,
    },
    Fluid {
        id: "honey",
        name: "Honey",
        density_kg_m3: 1_420.0,
        viscosity_pa_s: 10.0,
    },
    Fluid {
        id: "air",
        name: "Air",
        density_kg_m3: 1.2,
        viscosity_pa_s: 1.8e-5,
    },
];

#[must_use]
pub fn fluid(id: &str) -> Option<Fluid> {
    FLUIDS.iter().copied().find(|f| f.id == id)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PipeFlow {
    pub speed_m_s: f64,
    pub litres_per_s: f64,
    pub kg_per_s: f64,
    pub reynolds: f64,
    /// smooth, mixed or churning.
    pub regime: &'static str,
    pub friction: f64,
    pub working: Vec<String>,
}

fn friction(re: f64) -> f64 {
    let lam = |r: f64| 64.0 / r.max(1e-9);
    let tur = |r: f64| 0.316 / (r.sqrt().sqrt());
    if re < 2_300.0 {
        lam(re)
    } else if re < 4_000.0 {
        let t = (re - 2_300.0) / 1_700.0;
        lam(2_300.0) * (1.0 - t) + tur(4_000.0) * t
    } else {
        tur(re)
    }
}

/// Flow through a smooth pipe for a pressure difference.
///
/// # Errors
/// Sizes out of range.
pub fn pipe(f: &Fluid, diameter_mm: f64, length_m: f64, dp_kpa: f64) -> Result<PipeFlow, String> {
    if !(0.5..=2_000.0).contains(&diameter_mm)
        || !(0.01..=10_000.0).contains(&length_m)
        || !(0.001..=100_000.0).contains(&dp_kpa)
    {
        return Err(
            "a pipe is 0.5 mm to 2 m wide, 1 cm to 10 km long, with 0.001 to 100 000 kPa across it"
                .into(),
        );
    }
    let d = diameter_mm / 1_000.0;
    let dp = dp_kpa * 1_000.0;
    // Start from the smooth-flow answer and correct the friction in turn.
    let mut v = dp * d * d / (32.0 * f.viscosity_pa_s * length_m);
    let mut fr = 64.0;
    for _ in 0..200 {
        let re = f.density_kg_m3 * v * d / f.viscosity_pa_s;
        fr = friction(re);
        let next = (2.0 * dp * d / (fr * length_m * f.density_kg_m3)).sqrt();
        v = 0.5 * (v + next);
    }
    let re = f.density_kg_m3 * v * d / f.viscosity_pa_s;
    let area = std::f64::consts::PI * d * d / 4.0;
    let regime = if re < 2_300.0 {
        "smooth"
    } else if re < 4_000.0 {
        "mixed"
    } else {
        "churning"
    };
    Ok(PipeFlow {
        speed_m_s: v,
        litres_per_s: v * area * 1_000.0,
        kg_per_s: v * area * f.density_kg_m3,
        reynolds: re,
        regime,
        friction: fr,
        working: vec![
            format!("Pressure drop = friction × (length ÷ width) × ½ × density × speed²"),
            format!("Re = density × speed × width ÷ viscosity = {:.0}", re),
            format!(
                "{} flow: friction factor {:.4}{}",
                match regime {
                    "smooth" => "Smooth (laminar)",
                    "mixed" => "Mixed",
                    _ => "Churning (turbulent)",
                },
                fr,
                if re < 2_300.0 {
                    " = 64 ÷ Re"
                } else if re >= 4_000.0 {
                    " = 0.316 ÷ Re^¼"
                } else {
                    ""
                }
            ),
            format!(
                "Speed {v:.3} m/s, so {:.3} litres a second",
                v * area * 1_000.0
            ),
        ],
    })
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Drain {
    /// (seconds, height m) samples.
    pub levels: Vec<(f64, f64)>,
    pub empty_s: f64,
    /// The time from the formula, for comparison.
    pub formula_s: f64,
}

/// A tank of cross-section `tank_m2` draining from `height_m` through a hole.
#[must_use]
pub fn drain(tank_m2: f64, hole_mm: f64, height_m: f64) -> Drain {
    let cd = 0.62;
    let hole = std::f64::consts::PI * (hole_mm / 2_000.0).powi_det2();
    let k = cd * hole / tank_m2.max(1e-6);
    let formula = (2.0 * height_m.max(0.0) / G0).sqrt() / k;
    let dt = (formula / 2_000.0).max(1e-3);
    let (mut h, mut t) = (height_m.max(0.0), 0.0);
    let mut levels = vec![(0.0, h)];
    let mut n = 0;
    let floor = height_m.max(0.0) * 1e-6;
    while h > floor && n < 100_000 {
        // Midpoint step of dh/dt = −k √(2 g h).
        let mid = (h - 0.5 * dt * k * (2.0 * G0 * h).sqrt()).max(0.0);
        h = (h - dt * k * (2.0 * G0 * mid).sqrt()).max(0.0);
        t += dt;
        n += 1;
        if n % 20 == 0 || h <= floor {
            levels.push((t, h));
        }
    }
    if let Some(last) = levels.last_mut() {
        last.1 = 0.0;
    }
    Drain {
        levels,
        empty_s: t,
        formula_s: formula,
    }
}

trait Sq {
    fn powi_det2(self) -> f64;
}
impl Sq for f64 {
    fn powi_det2(self) -> f64 {
        self * self
    }
}

// ---- Flow around a shape: lattice Boltzmann, D2Q9 ----

const EX: [i32; 9] = [0, 1, 0, -1, 0, 1, -1, -1, 1];
const EY: [i32; 9] = [0, 0, 1, 0, -1, 1, 1, -1, -1];
const W: [f64; 9] = [
    4.0 / 9.0,
    1.0 / 9.0,
    1.0 / 9.0,
    1.0 / 9.0,
    1.0 / 9.0,
    1.0 / 36.0,
    1.0 / 36.0,
    1.0 / 36.0,
    1.0 / 36.0,
];
const OPP: [usize; 9] = [0, 3, 4, 1, 2, 7, 8, 5, 6];

pub const SHAPES: [(&str, &str); 5] = [
    ("circle", "Round pipe end-on"),
    ("plate", "Flat plate across the flow"),
    ("streamlined", "Teardrop"),
    ("wing", "Tilted wing"),
    ("nose", "Rocket nose cone"),
];

/// The grid cells a shape fills, `size` cells across, centred at (cx, cy).
fn solid(shape: &str, w: usize, h: usize, size: f64) -> Vec<bool> {
    let (cx, cy) = (w as f64 * 0.25, h as f64 * 0.5);
    let r = size / 2.0;
    let mut s = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
            s[y * w + x] = match shape {
                "plate" => dx.abs() <= 1.5 && dy.abs() <= r,
                "streamlined" => {
                    // Round front, long tapering tail.
                    if dx <= 0.0 {
                        dx * dx + dy * dy <= r * r
                    } else {
                        dx <= 3.0 * r && dy.abs() <= r * (1.0 - dx / (3.0 * r))
                    }
                }
                "wing" => {
                    // A thin ellipse tilted 12° nose-up.
                    let (c, sn) = (0.978_147_6, 0.207_911_7);
                    let u = dx * c - dy * sn;
                    let v = dx * sn + dy * c;
                    (u / (1.6 * r)).powi_det2() + (v / (0.22 * r)).powi_det2() <= 1.0
                }
                "nose" => {
                    // Pointed into the flow: a cone then a straight body.
                    dx >= -r * 1.5
                        && dx <= r * 1.5
                        && dy.abs() <= r.min(r * (dx + 1.5 * r) / (1.5 * r))
                }
                _ => dx * dx + dy * dy <= r * r,
            };
        }
    }
    s
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Flow {
    pub width: usize,
    pub height: usize,
    /// Speed in each cell, 0–255 of twice the inflow speed, rows from the top.
    pub speed: Vec<u8>,
    /// Swirl in each cell, 0–255 with 128 for none.
    pub swirl: Vec<u8>,
    pub solid: Vec<bool>,
    pub reynolds: f64,
    /// Drag coefficient, averaged over the second half of the run.
    pub drag_coefficient: f64,
    /// Sideways force coefficient (lift), averaged the same way.
    pub lift_coefficient: f64,
    /// Drag coefficient over time.
    pub drag_history: Vec<f64>,
    pub steps: u32,
}

/// Flow at Reynolds number `re` around a shape on a `width` × `height`
/// grid for `steps` steps.
///
/// # Errors
/// Unknown shape or numbers out of range.
pub fn around(
    shape: &str,
    re: f64,
    width: usize,
    height: usize,
    steps: u32,
) -> Result<Flow, String> {
    if !SHAPES.iter().any(|(s, _)| *s == shape) {
        return Err("pick a shape from the list".into());
    }
    if !(10.0..=400.0).contains(&re)
        || !(40..=400).contains(&width)
        || !(20..=200).contains(&height)
        || steps > 40_000
    {
        return Err("Reynolds number 10 to 400, grid up to 400 × 200, up to 40 000 steps".into());
    }
    let (w, h) = (width, height);
    let size = (h as f64 * 0.2).max(4.0);
    let u0 = 0.08;
    let nu = u0 * size / re;
    let tau = 3.0 * nu + 0.5;
    let omega = 1.0 / tau;
    let sol = solid(shape, w, h, size);
    let feq = |rho: f64, ux: f64, uy: f64, i: usize| {
        let eu = f64::from(EX[i]) * ux + f64::from(EY[i]) * uy;
        W[i] * rho * (1.0 + 3.0 * eu + 4.5 * eu * eu - 1.5 * (ux * ux + uy * uy))
    };
    let mut f = vec![0.0; w * h * 9];
    for c in 0..w * h {
        // A tiny nudge breaks the symmetry so vortices can start shedding.
        let y = (c / w) as f64;
        let uy = if y < h as f64 / 2.0 { 1e-4 } else { -1e-4 };
        for i in 0..9 {
            f[c * 9 + i] = feq(1.0, u0, uy, i);
        }
    }
    let mut next = f.clone();
    let mut history = Vec::new();
    let (mut drag_sum, mut lift_sum, mut n_avg) = (0.0, 0.0, 0u32);
    for step in 0..steps {
        // Collide.
        for (c, &solid) in sol.iter().enumerate() {
            if solid {
                continue;
            }
            let b = c * 9;
            let mut rho = 0.0;
            let (mut ux, mut uy) = (0.0, 0.0);
            for i in 0..9 {
                rho += f[b + i];
                ux += f[b + i] * f64::from(EX[i]);
                uy += f[b + i] * f64::from(EY[i]);
            }
            ux /= rho;
            uy /= rho;
            for i in 0..9 {
                f[b + i] += omega * (feq(rho, ux, uy, i) - f[b + i]);
            }
        }
        // Stream, bouncing back off the shape; top and bottom wrap round.
        let (mut fx, mut fy) = (0.0, 0.0);
        for y in 0..h {
            for x in 0..w {
                let c = y * w + x;
                if sol[c] {
                    continue;
                }
                for i in 0..9 {
                    let nx = x as i64 + i64::from(EX[i]);
                    let ny = (y as i64 + i64::from(EY[i])).rem_euclid(h as i64);
                    if nx < 0 || nx >= w as i64 {
                        continue;
                    }
                    let d = ny as usize * w + nx as usize;
                    if sol[d] {
                        let v = f[c * 9 + i];
                        next[c * 9 + OPP[i]] = v;
                        fx += 2.0 * v * f64::from(EX[i]);
                        fy += 2.0 * v * f64::from(EY[i]);
                    } else {
                        next[d * 9 + i] = f[c * 9 + i];
                    }
                }
            }
        }
        std::mem::swap(&mut f, &mut next);
        // Inflow on the left at the set speed; outflow copies on the right.
        for y in 0..h {
            let c = y * w;
            for i in 0..9 {
                f[c * 9 + i] = feq(1.0, u0, 0.0, i);
            }
            let (r, l) = (y * w + w - 1, y * w + w - 2);
            for i in 0..9 {
                f[r * 9 + i] = f[l * 9 + i];
            }
        }
        let q = 0.5 * u0 * u0 * size;
        let cd = fx / q;
        if step % 50 == 0 {
            history.push(cd);
        }
        if step >= steps / 2 {
            drag_sum += cd;
            lift_sum += fy / q;
            n_avg += 1;
        }
    }
    let mut speed = vec![0u8; w * h];
    let mut vel = vec![(0.0, 0.0); w * h];
    for c in 0..w * h {
        if sol[c] {
            continue;
        }
        let b = c * 9;
        let (mut rho, mut ux, mut uy) = (0.0, 0.0, 0.0);
        for i in 0..9 {
            rho += f[b + i];
            ux += f[b + i] * f64::from(EX[i]);
            uy += f[b + i] * f64::from(EY[i]);
        }
        vel[c] = (ux / rho, uy / rho);
        let s = (vel[c].0 * vel[c].0 + vel[c].1 * vel[c].1).sqrt() / (2.0 * u0);
        speed[c] = (s.clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    let mut swirl = vec![128u8; w * h];
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let c = y * w + x;
            if sol[c] {
                continue;
            }
            let curl = (vel[c + 1].1 - vel[c - 1].1) - (vel[c + w].0 - vel[c - w].0);
            swirl[c] = (128.0 + (curl / u0 * 400.0).clamp(-127.0, 127.0)).round() as u8;
        }
    }
    // Rows top first for drawing.
    let flip = |v: Vec<u8>| -> Vec<u8> {
        (0..h)
            .rev()
            .flat_map(|y| v[y * w..(y + 1) * w].to_vec())
            .collect()
    };
    let sflip: Vec<bool> = (0..h)
        .rev()
        .flat_map(|y| sol[y * w..(y + 1) * w].to_vec())
        .collect();
    let n = f64::from(n_avg.max(1));
    Ok(Flow {
        width: w,
        height: h,
        speed: flip(speed),
        swirl: flip(swirl),
        solid: sflip,
        reynolds: re,
        drag_coefficient: drag_sum / n,
        lift_coefficient: lift_sum / n,
        drag_history: history,
        steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn honey_flows_smoothly_and_water_churns() {
        let honey = pipe(&fluid("honey").expect("f"), 20.0, 1.0, 10.0).expect("pipe");
        assert_eq!(honey.regime, "smooth");
        // Smooth flow matches Hagen–Poiseuille exactly.
        let v = 10_000.0 * 0.02 * 0.02 / (32.0 * 10.0 * 1.0);
        assert!((honey.speed_m_s - v).abs() / v < 1e-6);
        let water = pipe(&fluid("water").expect("f"), 20.0, 1.0, 10.0).expect("pipe");
        assert_eq!(water.regime, "churning");
        assert!(water.reynolds > 10_000.0);
    }

    #[test]
    fn a_tank_drains_in_the_time_the_formula_says() {
        let d = drain(1.0, 50.0, 2.0);
        assert!(
            (d.empty_s / d.formula_s - 1.0).abs() < 0.01,
            "{} {}",
            d.empty_s,
            d.formula_s
        );
        assert!(d.levels.windows(2).all(|p| p[1].1 <= p[0].1));
    }

    #[test]
    fn a_plate_drags_more_than_a_circle_and_a_teardrop_least() {
        let cd = |s: &str| {
            around(s, 60.0, 120, 50, 3_000)
                .expect("flow")
                .drag_coefficient
        };
        let (p, c, t) = (cd("plate"), cd("circle"), cd("streamlined"));
        assert!(p > c && c > t, "plate {p} circle {c} teardrop {t}");
        assert!(c > 0.5 && c < 4.0, "{c}");
    }

    #[test]
    fn a_tilted_wing_lifts() {
        let f = around("wing", 80.0, 120, 50, 3_000).expect("flow");
        assert!(f.lift_coefficient.abs() > 0.05, "{}", f.lift_coefficient);
        assert_eq!(f.speed.len(), 120 * 50);
    }

    #[test]
    fn flow_repeats_exactly() {
        let a = around("circle", 100.0, 80, 40, 400).expect("a");
        let b = around("circle", 100.0, 80, 40, 400).expect("b");
        assert_eq!(a.speed, b.speed);
        assert_eq!(a.drag_coefficient.to_bits(), b.drag_coefficient.to_bits());
    }
}
