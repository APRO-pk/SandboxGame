//! What the bench looks like, as numbers for the renderer: a material and a
//! glow for every cell, and the hottest spots as lights. There are no
//! colours here: the desktop maps each material to its colour ramp. The view
//! only reads the bench, so drawing never changes a result.

use crate::species::{Phase, SPECIES, get};
use crate::{Bench, H, W};

/// The material index for gas hot enough to burn and glow: one past the
/// last species.
pub const FLAME: u8 = SPECIES.len() as u8;
/// How many materials the view uses: every species, then the flame.
pub const MATERIALS: usize = SPECIES.len() + 1;

/// Gas this hot glows as flame when it is near active burning, K.
pub const FLAME_K: f64 = 1300.0;
/// How far from a burning cell hot gas still shows as flame, cells.
const FLAME_REACH: usize = 2;
/// Solids and liquids start to glow red above this, K.
pub const GLOW_K: f64 = 750.0;
/// Most lights the renderer takes.
pub const MAX_LIGHTS: usize = 16;
/// Lights are gathered over square tiles of this many cells.
const TILE: usize = 16;

/// A point light in cell coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub intensity: f32,
}

/// The bench as the renderer draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    /// For each cell, row by row: the material index and a glow from 0 to 4
    /// (the lowest ramp step the cell is drawn at, whatever the light).
    pub cells: Vec<[u8; 2]>,
    pub lights: Vec<Light>,
}

/// The glow step for a cell at `t` kelvin. Gas glows only in a flame
/// (`lit`): hot gas on its own is see-through.
fn glow(t: f64, gas: bool, lit: bool) -> u8 {
    if gas {
        match (lit, t >= 1600.0) {
            (false, _) => 0,
            (true, false) => 3,
            (true, true) => 4,
        }
    } else {
        let g = ((t - GLOW_K) / 200.0).floor();
        if g < 0.0 { 0 } else { g.min(4.0) as u8 }
    }
}

impl Bench {
    /// For each cell, whether a burning cell is within `FLAME_REACH`.
    fn near_fire(&self) -> Vec<bool> {
        let mut rows = vec![false; W * H];
        for y in 0..H {
            for x in 0..W {
                if self.cell(x, y).lit > 0 {
                    for xx in x.saturating_sub(FLAME_REACH)..(x + FLAME_REACH + 1).min(W) {
                        rows[y * W + xx] = true;
                    }
                }
            }
        }
        let mut out = vec![false; W * H];
        for y in 0..H {
            for x in 0..W {
                if rows[y * W + x] {
                    for yy in y.saturating_sub(FLAME_REACH)..(y + FLAME_REACH + 1).min(H) {
                        out[yy * W + x] = true;
                    }
                }
            }
        }
        out
    }

    /// The current picture of the bench.
    #[must_use]
    pub fn view(&self) -> View {
        let mut cells = Vec::with_capacity(W * H);
        let near_fire = self.near_fire();
        let (tw, th) = (W.div_ceil(TILE), H.div_ceil(TILE));
        // Per tile: weight, and the weighted sums of x and y.
        let mut tiles = vec![(0.0f64, 0.0f64, 0.0f64); tw * th];
        for y in 0..H {
            for x in 0..W {
                let c = self.cell(x, y);
                let gas = get(c.sp).phase == Phase::Gas;
                let flame = gas && (c.lit > 0 || (c.t >= FLAME_K && near_fire[y * W + x]));
                let g = glow(c.t, gas, flame);
                cells.push([if flame { FLAME } else { c.sp }, g]);
                // Flames and red-hot solids light the bench.
                if flame || (!gas && c.t > GLOW_K) {
                    let w = (c.t - GLOW_K).max(300.0) / 1000.0;
                    let tile = &mut tiles[(y / TILE) * tw + x / TILE];
                    tile.0 += w;
                    tile.1 += w * (x as f64 + 0.5);
                    tile.2 += w * (y as f64 + 0.5);
                }
            }
        }
        let mut lit: Vec<(usize, f64)> = tiles
            .iter()
            .enumerate()
            .filter(|(_, t)| t.0 > 0.05)
            .map(|(i, t)| (i, t.0))
            .collect();
        // Brightest first; the tile order breaks ties, so the list is the
        // same on every machine.
        lit.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let lights = lit
            .iter()
            .take(MAX_LIGHTS)
            .map(|&(i, w)| {
                let t = tiles[i];
                Light {
                    x: (t.1 / w) as f32,
                    y: (t.2 / w) as f32,
                    radius: (6.0 + 2.0 * w.sqrt()).min(28.0) as f32,
                    intensity: (w / 30.0).sqrt().min(1.2) as f32,
                }
            })
            .collect();
        View { cells, lights }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experiments::setup;

    #[test]
    fn a_cold_bench_has_no_glow_and_no_lights() {
        let (b, _) = setup("gas_volume", 1).expect("experiment");
        let v = b.view();
        assert_eq!(v.cells.len(), W * H);
        assert!(v.cells.iter().all(|c| c[1] == 0 && c[0] != FLAME));
        assert!(v.lights.is_empty());
    }

    #[test]
    fn a_burning_wick_glows_and_lights_the_bench() {
        let (mut b, _) = setup("fuel_heat", 1).expect("experiment");
        for _ in 0..300 {
            b.step();
        }
        let v = b.view();
        let flames = v.cells.iter().filter(|c| c[0] == FLAME).count();
        assert!(flames > 5, "only {flames} flame cells");
        assert!(!v.lights.is_empty() && v.lights.len() <= MAX_LIGHTS);
        let l = v.lights[0];
        assert!(
            l.x > 130.0 && l.x < 190.0,
            "the brightest light is at the burner: {l:?}"
        );
        assert!(l.intensity > 0.0 && l.intensity <= 1.2);
        // Drawing reads the bench and never changes it.
        let before = b.state_hash();
        let again = b.view();
        assert_eq!(b.state_hash(), before);
        assert_eq!(again, v);
    }

    #[test]
    fn the_open_flame_burns_on_and_the_jar_flame_dies_down() {
        let (mut b, _) = setup("methane_air", 1).expect("experiment");
        let count = |b: &Bench| {
            let v = b.view();
            let (mut open, mut jar) = (0, 0);
            for (i, c) in v.cells.iter().enumerate() {
                if c[0] == FLAME {
                    if i % W < W / 2 { open += 1 } else { jar += 1 }
                }
            }
            (open, jar)
        };
        let (mut open_total, mut jar_total) = (0, 0);
        for t in 1..=900 {
            b.step();
            if t > 600 && t % 10 == 0 {
                let (o, j) = count(&b);
                open_total += o;
                jar_total += j;
            }
        }
        assert!(open_total > 0, "the open burner is not alight");
        assert!(
            open_total > 2 * jar_total,
            "open {open_total}, jar {jar_total}"
        );
    }

    #[test]
    fn glow_steps_rise_with_temperature() {
        assert_eq!(glow(700.0, false, false), 0);
        assert_eq!(glow(1000.0, false, false), 1);
        assert_eq!(glow(5000.0, false, false), 4);
        assert_eq!(glow(2000.0, true, false), 0);
        assert_eq!(glow(800.0, true, true), 3);
        assert_eq!(glow(2000.0, true, true), 4);
    }
}
