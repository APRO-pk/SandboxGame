//! What the bench looks like, as numbers for the renderer: a material and a
//! glow for every cell, and the hottest spots as lights. There are no
//! colours here: the desktop maps each material to its colour ramp. The view
//! only reads the bench, so drawing never changes a result.

use crate::species::{AIR, Phase, SPECIES, get};
use crate::{Bench, H, W};

/// The material index for gas hot enough to burn and glow: one past the
/// last species.
pub const FLAME: u8 = SPECIES.len() as u8;
/// The lab room behind the bench (drawn wherever there is plain air): its
/// materials follow the flame, in this order.
pub const ROOM_RAMPS: [&str; 6] = [
    "lab_wall",
    "lab_wall_high",
    "lab_trim",
    "lab_lamp",
    "lab_screen",
    "lab_cabinet",
];
const WALL: u8 = FLAME + 1;
const WALL_HIGH: u8 = FLAME + 2;
const TRIM: u8 = FLAME + 3;
const LAMP: u8 = FLAME + 4;
const SCREEN: u8 = FLAME + 5;
const CABINET: u8 = FLAME + 6;
/// How many materials the view uses: every species, the flame, then the room.
pub const MATERIALS: usize = SPECIES.len() + 1 + ROOM_RAMPS.len();
/// The ceiling lamps: (left, right) cells along the ceiling.
const LAMPS: [(usize, usize); 3] = [(36, 76), (140, 180), (244, 284)];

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

/// The colour ramp of every material the view uses, in order.
#[must_use]
pub fn ramps() -> Vec<&'static str> {
    let mut m: Vec<&str> = SPECIES.iter().map(|s| s.ramp).collect();
    m.push("flame_bench");
    m.extend(ROOM_RAMPS);
    m
}

/// The lab room seen through plain air at (x, y): a material and a glow.
/// Pure decoration: it depends on the position alone, never on the bench.
#[must_use]
pub fn room(x: usize, y: usize) -> [u8; 2] {
    let floor = H - 6;
    // A wall screen with a bar chart, a shelf of bottles and a rack.
    let screen = (14..50).contains(&x) && (56..80).contains(&y);
    if screen {
        let edge = x == 14 || x == 49 || y == 56 || y == 79;
        if edge {
            return [CABINET, 0];
        }
        const BARS: [usize; 7] = [6, 11, 8, 15, 12, 17, 9];
        let col = x.wrapping_sub(18);
        if col < 28 && col % 4 < 2 && y < 78 && 77 < y + BARS[col / 4] {
            return [SCREEN, 3];
        }
        return [SCREEN, 1];
    }
    if y == 48 && (236..300).contains(&x) {
        return [CABINET, 0];
    }
    const BOTTLES: [(usize, usize, usize); 4] = [
        (242, 247, 40),
        (252, 256, 43),
        (262, 269, 37),
        (280, 285, 41),
    ];
    if BOTTLES
        .iter()
        .any(|&(x0, x1, top)| (x0..x1).contains(&x) && (top..48).contains(&y))
    {
        return [SCREEN, 0];
    }
    if (300..316).contains(&x) && (90..floor).contains(&y) {
        return match (y % 8, x) {
            (0, _) => [TRIM, 0],
            (4, 313) => [LAMP, 3],
            _ => [CABINET, 0],
        };
    }
    match y {
        0..3 | 5 | 38 | 122 => [TRIM, 0],
        3 | 4 => {
            if LAMPS.iter().any(|&(a, b)| (a..b).contains(&x)) {
                [LAMP, 4]
            } else {
                [TRIM, 0]
            }
        }
        _ if x.is_multiple_of(80) => [TRIM, 0],
        6..38 => [WALL_HIGH, 0],
        _ => [WALL, 0],
    }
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
                cells.push(if flame {
                    [FLAME, g]
                } else if c.sp == AIR {
                    room(x, y)
                } else {
                    [c.sp, g]
                });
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
        let mut lights: Vec<Light> = lit
            .iter()
            .take(MAX_LIGHTS - LAMPS.len())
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
        // The ceiling lamps light the room from above.
        lights.extend(LAMPS.iter().map(|&(a, b)| Light {
            x: (a + b) as f32 / 2.0,
            y: 4.0,
            radius: 40.0,
            intensity: 0.3,
        }));
        View { cells, lights }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experiments::setup;

    #[test]
    fn a_cold_bench_has_only_the_room_lights() {
        let (b, _) = setup("gas_volume", 1).expect("experiment");
        let v = b.view();
        assert_eq!(v.cells.len(), W * H);
        // Only the room glows (its lamps and screen), and only its lamps
        // light the bench.
        assert!(
            v.cells
                .iter()
                .all(|c| c[0] != FLAME && (c[1] == 0 || c[0] > FLAME))
        );
        assert_eq!(v.lights.len(), LAMPS.len());
        assert!(v.lights.iter().all(|l| l.y < 10.0));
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
        assert!(v.lights.len() <= MAX_LIGHTS);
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
    fn the_room_shows_through_air_only() {
        let (b, _) = setup("fuel_heat", 1).expect("experiment");
        let v = b.view();
        for (k, c) in v.cells.iter().enumerate() {
            let air = b.cell(k % W, k / W).sp == AIR;
            assert_eq!(c[0] > FLAME, air, "cell {k}");
        }
        assert_eq!(ramps().len(), MATERIALS);
        let lamps = v.cells.iter().filter(|c| c[0] == LAMP && c[1] == 4).count();
        assert!(lamps > 100, "{lamps} lamp cells");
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
