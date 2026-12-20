//! The chemistry lab bench: a 320 × 180 grid where one cell is one art pixel.
//!
//! Deterministic like the flight: a fixed 1/60 s tick, a seeded random
//! number generator, a fixed scan order, and only IEEE basic arithmetic plus
//! `det_math`. A bench experiment therefore replays and verifies like a
//! flight, and its state hash is the same on every machine.
//!
//! Each tick: gas sources emit, cells move (powders fall and pile, liquids
//! flow and level, gases rise or sink by density and temperature), reactions
//! run in whole packets by their balanced equations, then heat flows between
//! neighbours and water boils, condenses, freezes or melts with its latent
//! heat. The instruments read true moles, grams, millilitres and kelvin.

pub mod experiments;
pub mod react;
pub mod species;
pub mod view;

use react::Reaction;
use sandbox_chem::substances::{Database, R};
use sandbox_core::det_math;
use sandbox_core::hash::StateHasher;
use sandbox_core::rng::Rng;
use species::{AIR, HEATER, PACKET_MOL, Phase, SPECIES, get};
use std::collections::BTreeMap;

pub const W: usize = 320;
pub const H: usize = 180;
/// Room temperature, K.
pub const AMBIENT_K: f64 = 293.15;
/// Oxygen in a cell of fresh air, thousandths of a packet.
pub const AIR_O2: u16 = 210;
/// Water in a full liquid cell, mol: 0.1 mL.
pub const CELL_WATER_MOL: f64 = 0.1 / 18.015;
/// Molar mass of water, g/mol.
pub const WATER_G_MOL: f64 = 18.015;

/// One cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub sp: u8,
    /// Oxygen in an air cell, thousandths of a packet.
    pub o2: u16,
    /// Temperature, K.
    pub t: f64,
    /// Water in the cell, mol: the whole of a water or ice cell, the solvent
    /// of a solution. Other cells hold only their packet.
    pub water: f64,
    /// Water only: heat stored towards boiling (positive) or given up
    /// towards freezing (negative), J.
    pub latent: f64,
    /// Ticks left of visible flame: set where a burning reaction puts its
    /// products, counted down every tick. For drawing only; it never changes
    /// what happens.
    pub lit: u8,
    /// Tick stamp, so a cell moves or reacts once per tick.
    stamp: u8,
}

impl Cell {
    #[must_use]
    pub fn new(sp: u8, t: f64) -> Self {
        Cell {
            sp,
            o2: if sp == AIR { AIR_O2 } else { 0 },
            t,
            water: if species::holds_water(sp) {
                CELL_WATER_MOL
            } else {
                0.0
            },
            latent: 0.0,
            lit: 0,
            stamp: 0,
        }
    }

    /// Heat capacity, J/K: the packet plus the water.
    #[must_use]
    pub fn capacity(&self) -> f64 {
        let s = get(self.sp);
        if s.phase == Phase::Static {
            // 0.1 mL of glass or steel at about 0.6 J/(g K).
            return s.density * 1e-4 * 0.6;
        }
        let packet = if species::is_packet(self.sp) || self.sp == AIR {
            s.cp * PACKET_MOL
        } else {
            0.0
        };
        let water_cp = if self.sp == species::ICE { 38.0 } else { 75.3 };
        packet + self.water * water_cp
    }
}

/// A gas inlet: a burner jet or a cylinder tap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Source {
    pub x: usize,
    pub y: usize,
    pub sp: u8,
    /// One packet every this many ticks.
    pub every: u32,
    pub on: bool,
}

/// A rectangle of cells, end exclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

impl Rect {
    #[must_use]
    pub const fn new(x0: usize, y0: usize, x1: usize, y1: usize) -> Self {
        Rect { x0, y0, x1, y1 }
    }
}

/// The bench.
#[derive(Clone, Debug)]
pub struct Bench {
    cells: Vec<Cell>,
    rng: Rng,
    tick: u64,
    /// Electrodes on.
    pub power: bool,
    /// Whether gas can leave through the top edge.
    pub open_top: bool,
    pending_o: u32,
    pub sources: Vec<Source>,
    /// Lit splints: (x, y, ticks left), each holding a small spot at flame
    /// heat while it lasts.
    splints: Vec<(usize, usize, u32)>,
    escaped: Vec<u64>,
    runs: BTreeMap<&'static str, u64>,
    pub(crate) molar: Vec<f64>,
    pub(crate) reactions: Vec<Reaction>,
    /// Reactions by first species.
    pub(crate) by_species: Vec<Vec<usize>>,
}

pub(crate) const N4: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
pub(crate) const N8: [(isize, isize); 8] = [
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
];

impl Bench {
    /// An empty bench full of room-temperature air.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let db = Database::builtin().unwrap_or_else(|e| panic!("built-in substances: {e}"));
        let molar = SPECIES
            .iter()
            .map(|s| {
                s.substance
                    .and_then(|id| db.get(id))
                    .map_or(0.0, |s| s.molar_mass)
            })
            .collect();
        let reactions = react::table(&db);
        let mut by_species = vec![Vec::new(); SPECIES.len()];
        for (i, r) in reactions.iter().enumerate() {
            by_species[usize::from(r.a)].push(i);
        }
        Bench {
            cells: vec![Cell::new(AIR, AMBIENT_K); W * H],
            rng: Rng::new(seed),
            tick: 0,
            power: false,
            open_top: true,
            pending_o: 0,
            sources: Vec::new(),
            splints: Vec::new(),
            escaped: vec![0; SPECIES.len()],
            runs: BTreeMap::new(),
            molar,
            reactions,
            by_species,
        }
    }

    #[must_use]
    pub fn tick(&self) -> u64 {
        self.tick
    }

    #[must_use]
    pub fn cell(&self, x: usize, y: usize) -> &Cell {
        &self.cells[y * W + x]
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    pub(crate) fn at(&self, x: isize, y: isize) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H)
            .then(|| y as usize * W + x as usize)
    }

    /// Puts a species in a cell (painting, presets).
    pub fn set(&mut self, x: usize, y: usize, sp: u8) {
        if x < W && y < H {
            let t = self.cells[y * W + x].t;
            let t = if sp == HEATER { t.max(AMBIENT_K) } else { t };
            self.cells[y * W + x] = Cell::new(sp, t);
        }
    }

    /// Makes an air cell oxygen-free (nitrogen).
    pub fn nitrogen(&mut self, x: usize, y: usize) {
        if x < W && y < H && self.cells[y * W + x].sp == AIR {
            self.cells[y * W + x].o2 = 0;
        }
    }

    pub fn fill(&mut self, r: Rect, sp: u8) {
        for y in r.y0..r.y1.min(H) {
            for x in r.x0..r.x1.min(W) {
                self.set(x, y, sp);
            }
        }
    }

    /// Sets the temperature of every cell in `r` (heaters hold it).
    pub fn heat(&mut self, r: Rect, t: f64) {
        for y in r.y0..r.y1.min(H) {
            for x in r.x0..r.x1.min(W) {
                self.cells[y * W + x].t = t;
            }
        }
    }

    /// A spark: makes the cells around `(x, y)` very hot for a moment.
    pub fn spark(&mut self, x: usize, y: usize) {
        self.heat(
            Rect::new(x.saturating_sub(1), y.saturating_sub(1), x + 2, y + 2),
            1500.0,
        );
    }

    /// Holds a lit splint at (x, y) for `ticks`: the spot stays at flame
    /// heat, so gas arriving there catches. A spark is over in one tick and
    /// in open air its heat is gone before the gas arrives.
    pub fn splint(&mut self, x: usize, y: usize, ticks: u32) {
        self.splints.push((x, y, ticks));
    }

    fn roll(&mut self) -> f64 {
        0.5 * (self.rng.next_signed_unit() + 1.0)
    }

    pub(crate) fn chance(&mut self, p: f64) -> bool {
        p >= 1.0 || (p > 0.0 && self.roll() < p)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.rng.next_u64() % n
    }

    /// One 1/60 s step.
    pub fn step(&mut self) {
        self.tick += 1;
        self.emit();
        self.motion();
        self.hold_splints();
        react::run(self);
        self.conduct();
        self.phase_changes();
    }

    fn hold_splints(&mut self) {
        for c in &mut self.cells {
            c.lit = c.lit.saturating_sub(1);
        }
        let mut i = 0;
        while i < self.splints.len() {
            let (x, y, left) = self.splints[i];
            self.spark(x, y);
            if left <= 1 {
                self.splints.remove(i);
            } else {
                self.splints[i].2 = left - 1;
                i += 1;
            }
        }
    }

    pub(crate) fn stamp(&self) -> u8 {
        (self.tick & 0xff) as u8
    }

    fn emit(&mut self) {
        for i in 0..self.sources.len() {
            let s = self.sources[i];
            if s.on && s.every > 0 && self.tick.is_multiple_of(u64::from(s.every)) {
                // Gas pressure pushes past anything sitting on the nozzle.
                let k = s.y * W + s.x;
                if self.cells[k].sp == AIR {
                    self.cells[k] = Cell::new(s.sp, AMBIENT_K);
                } else if self.movable(k) {
                    self.insert(k, Cell::new(s.sp, AMBIENT_K));
                }
            }
        }
    }

    /// Density used for sinking and rising: gases get lighter when hot.
    pub(crate) fn weight(&self, c: &Cell) -> f64 {
        let s = get(c.sp);
        match s.phase {
            Phase::Gas => s.density * 298.15 / c.t.max(20.0),
            Phase::Static => f64::INFINITY,
            _ => s.density,
        }
    }

    fn movable(&self, k: usize) -> bool {
        get(self.cells[k].sp).phase != Phase::Static
    }

    fn swap(&mut self, a: usize, b: usize) {
        let st = self.stamp();
        self.cells.swap(a, b);
        self.cells[a].stamp = st;
        self.cells[b].stamp = st;
    }

    /// Gas leaving through the open top.
    fn escape(&mut self, k: usize) {
        let sp = self.cells[k].sp;
        if sp != AIR {
            self.escaped[usize::from(sp)] += 1;
        }
        self.cells[k] = Cell::new(AIR, AMBIENT_K);
        self.cells[k].stamp = self.stamp();
    }

    fn motion(&mut self) {
        let st = self.stamp();
        let flip = self.tick.is_multiple_of(2);
        for y in (0..H).rev() {
            for i in 0..W {
                let x = if flip { i } else { W - 1 - i };
                let k = y * W + x;
                if self.cells[k].stamp == st {
                    continue;
                }
                let (xi, yi) = (x as isize, y as isize);
                match get(self.cells[k].sp).phase {
                    Phase::Static => {}
                    Phase::Powder => self.move_powder(k, xi, yi),
                    Phase::Liquid => self.move_liquid(k, xi, yi),
                    Phase::Gas => {
                        let c = self.cells[k];
                        if c.sp != AIR || (c.t - AMBIENT_K).abs() > 3.0 {
                            self.move_gas(k, xi, yi);
                        }
                    }
                }
            }
        }
        // The open top is the room: fresh air.
        if self.open_top {
            for x in 0..W {
                let c = &mut self.cells[x];
                if c.sp == AIR {
                    c.o2 = AIR_O2;
                    c.t += (AMBIENT_K - c.t) * 0.2;
                }
            }
        }
    }

    /// Moves `k` into `to` if what is there is lighter (for falling) or
    /// heavier (for rising).
    fn try_move(&mut self, k: usize, to: Option<usize>, falling: bool) -> bool {
        let Some(t) = to else { return false };
        if !self.movable(t) || self.cells[t].stamp == self.stamp() {
            return false;
        }
        let (wk, wt) = (self.weight(&self.cells[k]), self.weight(&self.cells[t]));
        if (falling && wt < wk) || (!falling && wt > wk) {
            self.swap(k, t);
            return true;
        }
        false
    }

    fn move_powder(&mut self, k: usize, x: isize, y: isize) {
        let down = self.at(x, y + 1);
        // Through liquid a powder sinks more slowly.
        let in_liquid = down.is_some_and(|d| get(self.cells[d].sp).phase == Phase::Liquid);
        if in_liquid && !self.chance(0.5) {
            return;
        }
        if self.try_move(k, down, true) {
            return;
        }
        let d = if self.below(2) == 0 { -1 } else { 1 };
        for dx in [d, -d] {
            let side = self.at(x + dx, y);
            if side.is_some_and(|s| {
                self.movable(s) && self.weight(&self.cells[s]) < self.weight(&self.cells[k])
            }) && self.try_move(k, self.at(x + dx, y + 1), true)
            {
                return;
            }
        }
    }

    fn move_liquid(&mut self, k: usize, x: isize, y: isize) {
        // Part-full water pours into part-full water below: drops merge.
        if self.cells[k].sp == species::WATER
            && self.cells[k].water < CELL_WATER_MOL * 0.999
            && let Some(d) = self.at(x, y + 1)
        {
            let below = self.cells[d];
            if below.sp == species::WATER && below.water < CELL_WATER_MOL * 0.999 {
                let pour = (CELL_WATER_MOL - below.water).min(self.cells[k].water);
                let (ca, cb) = (self.cells[k].capacity(), below.capacity());
                self.cells[d].water += pour;
                self.cells[k].water -= pour;
                // Mix the heat.
                let t = (ca * self.cells[k].t + cb * below.t) / (ca + cb);
                self.cells[d].t = t;
                self.cells[k].t = t;
                if self.cells[k].water <= 1e-12 {
                    self.cells[k] = Cell::new(AIR, t);
                    self.cells[k].o2 = 0;
                }
                self.cells[k].stamp = self.stamp();
                self.cells[d].stamp = self.stamp();
                return;
            }
        }
        // A lighter solid (ice) above floats up through it.
        if let Some(up) = self.at(x, y - 1) {
            let c = self.cells[up];
            if get(c.sp).phase == Phase::Powder
                && self.weight(&c) < self.weight(&self.cells[k])
                && self.chance(0.5)
            {
                self.swap(k, up);
                return;
            }
        }
        if self.try_move(k, self.at(x, y + 1), true) {
            return;
        }
        let d = if self.below(2) == 0 { -1 } else { 1 };
        for dx in [d, -d] {
            if self.try_move(k, self.at(x + dx, y + 1), true) {
                return;
            }
        }
        // Spread sideways over gas, up to four cells.
        let me = self.weight(&self.cells[k]);
        for dx in [d, -d] {
            let mut best = None;
            for s in 1..=4 {
                match self.at(x + dx * s, y) {
                    Some(t)
                        if self.movable(t)
                            && get(self.cells[t].sp).phase == Phase::Gas
                            && self.weight(&self.cells[t]) < me =>
                    {
                        best = Some(t);
                    }
                    _ => break,
                }
            }
            if let Some(t) = best
                && self.cells[t].stamp != self.stamp()
            {
                self.swap(k, t);
                return;
            }
        }
        // Different liquids mix (as a swirled beaker does).
        if self.chance(0.15) {
            let (dx, dy) = N4[self.below(4) as usize];
            if let Some(t) = self.at(x + dx, y + dy) {
                let o = self.cells[t];
                if get(o.sp).phase == Phase::Liquid
                    && o.sp != self.cells[k].sp
                    && o.stamp != self.stamp()
                {
                    self.swap(k, t);
                }
            }
        }
    }

    fn move_gas(&mut self, k: usize, x: isize, y: isize) {
        if y == 0 && self.open_top && self.cells[k].sp != AIR && self.chance(0.3) {
            self.escape(k);
            return;
        }
        // Buoyancy: rise past heavier gas or liquid, sink past lighter gas.
        // A hot plume rises fast, up to three cells a tick.
        let hot = self.cells[k].t > 500.0;
        if self.chance(0.7) {
            if self.try_move(k, self.at(x, y - 1), false) {
                if hot {
                    let mut j = k - W;
                    for step in 2..=3isize {
                        let Some(up) = self.at(x, y - step) else {
                            break;
                        };
                        if get(self.cells[up].sp).phase != Phase::Gas
                            || self.weight(&self.cells[up]) <= self.weight(&self.cells[j])
                        {
                            break;
                        }
                        let st = self.stamp();
                        self.cells.swap(j, up);
                        self.cells[up].stamp = st;
                        self.cells[j].stamp = st;
                        j = up;
                    }
                }
                return;
            }
            if let Some(d) = self.at(x, y + 1)
                && get(self.cells[d].sp).phase == Phase::Gas
                && self.try_move(k, Some(d), true)
            {
                return;
            }
        }
        // A warm gas stopped by a ceiling spreads out under it, so a plume
        // that meets a can flows round its edge and cooler air comes in
        // below to take its place.
        let blocked = self
            .at(x, y - 1)
            .is_some_and(|u| get(self.cells[u].sp).phase != Phase::Gas);
        if blocked && self.cells[k].t > 330.0 {
            let d = if self.chance(0.5) { 1 } else { -1 };
            let me = self.weight(&self.cells[k]);
            if let Some(t) = self.at(x + d, y)
                && get(self.cells[t].sp).phase == Phase::Gas
                && self.weight(&self.cells[t]) > me
                && self.cells[t].stamp != self.stamp()
            {
                self.swap(k, t);
                return;
            }
        }
        // Diffusion: swap with a gas neighbour now and then; round a flame
        // the gas churns, which draws fresh air in.
        // A cell stands for a pinch of gas, so a step jumps up to three
        // cells through open gas: real gases mix far faster than one cell a
        // tick would allow.
        if self.chance(if hot { 0.8 } else { 0.25 }) {
            let (dx, dy) = N4[self.below(4) as usize];
            let reach = 1 + self.below(3) as isize;
            let mut t = None;
            for s in 1..=reach {
                match self.at(x + dx * s, y + dy * s) {
                    Some(j) if get(self.cells[j].sp).phase == Phase::Gas => t = Some(j),
                    _ => break,
                }
            }
            if let Some(t) = t {
                let o = self.cells[t];
                let me = self.cells[k];
                // Air that has lost its oxygen mixes with fresh air too.
                let differs = o.sp != me.sp || (o.sp == AIR && o.o2.abs_diff(me.o2) > 20);
                if differs && o.stamp != self.stamp() {
                    self.swap(k, t);
                }
            }
        }
    }

    fn conduct(&mut self) {
        for y in 0..H {
            for x in 0..W {
                let a = y * W + x;
                if x + 1 < W {
                    self.exchange(a, a + 1);
                }
                if y + 1 < H {
                    self.exchange(a, a + W);
                }
            }
        }
    }

    fn exchange(&mut self, a: usize, b: usize) {
        let (ca, cb) = (self.cells[a], self.cells[b]);
        // Oxygen in air spreads.
        if ca.sp == AIR && cb.sp == AIR && ca.o2 != cb.o2 {
            let d = (i32::from(ca.o2) - i32::from(cb.o2)) / 4;
            self.cells[a].o2 = (i32::from(ca.o2) - d) as u16;
            self.cells[b].o2 = (i32::from(cb.o2) + d) as u16;
        }
        let dt = ca.t - cb.t;
        if dt == 0.0 {
            return;
        }
        let (sa, sb) = (get(ca.sp), get(cb.sp));
        // Gas against a solid surface passes heat far better than gas to gas
        // (the surface sits in the moving gas).
        let surface =
            |a: Phase, b: Phase| a == Phase::Gas && matches!(b, Phase::Static | Phase::Powder);
        let k = if surface(sa.phase, sb.phase) || surface(sb.phase, sa.phase) {
            0.15
        } else {
            sa.conduct.min(sb.conduct)
        };
        let (capa, capb) = (ca.capacity(), cb.capacity());
        match (ca.sp == HEATER, cb.sp == HEATER) {
            (true, true) => {}
            (true, false) => self.cells[b].t += k * dt,
            (false, true) => self.cells[a].t -= k * dt,
            (false, false) => {
                let q = k * capa.min(capb) * dt;
                self.cells[a].t -= q / capa;
                self.cells[b].t += q / capb;
            }
        }
    }

    fn phase_changes(&mut self) {
        use species::{ICE, STEAM, WATER};
        const MELT: f64 = 273.15;
        const BOIL: f64 = 373.15;
        /// Latent heats, J/mol.
        const FUSE: f64 = 6_010.0;
        const VAPOUR: f64 = 40_660.0;
        let st = self.stamp();
        for k in 0..self.cells.len() {
            let c = self.cells[k];
            match c.sp {
                WATER => {
                    let cap = c.capacity();
                    let mut c = c;
                    if c.t > BOIL {
                        c.latent += (c.t - BOIL) * cap;
                        c.t = BOIL;
                    } else if c.t < MELT {
                        c.latent -= (MELT - c.t) * cap;
                        c.t = MELT;
                    } else if c.latent > 0.0 {
                        let d = c.latent.min((BOIL - c.t) * cap);
                        c.latent -= d;
                        c.t += d / cap;
                    } else if c.latent < 0.0 {
                        let d = (-c.latent).min((c.t - MELT) * cap);
                        c.latent += d;
                        c.t -= d / cap;
                    }
                    self.cells[k] = c;
                    // Boiling: one packet of steam at a time, into the air
                    // beside or above.
                    let packet_heat = VAPOUR * PACKET_MOL;
                    if c.latent >= packet_heat && c.water >= PACKET_MOL * 0.5 {
                        let (x, y) = ((k % W) as isize, (k / W) as isize);
                        let air = [(0, -1), (-1, 0), (1, 0), (-1, -1), (1, -1)]
                            .iter()
                            .filter_map(|(dx, dy)| self.at(x + dx, y + dy))
                            .find(|j| self.cells[*j].sp == AIR);
                        if let Some(j) = air {
                            let take = c.water.min(PACKET_MOL);
                            self.cells[j] = Cell {
                                stamp: st,
                                ..Cell::new(STEAM, BOIL)
                            };
                            self.cells[k].water -= take;
                            self.cells[k].latent -= packet_heat * take / PACKET_MOL;
                            if self.cells[k].water <= 1e-12 {
                                self.cells[k] = Cell {
                                    o2: 0,
                                    stamp: st,
                                    ..Cell::new(AIR, BOIL)
                                };
                            }
                        }
                    } else if c.latent <= -FUSE * c.water {
                        self.cells[k] = Cell {
                            sp: ICE,
                            latent: 0.0,
                            t: MELT,
                            ..c
                        };
                    }
                }
                // Vapour mixed in air stays vapour; it condenses on a surface
                // (a wall, a liquid or a solid) once below boiling.
                STEAM if c.t < BOIL && self.touches_surface(k) => {
                    // A drop that still holds its latent heat until it cools.
                    self.cells[k] = Cell {
                        water: PACKET_MOL,
                        latent: VAPOUR * PACKET_MOL,
                        t: BOIL,
                        ..Cell::new(WATER, BOIL)
                    };
                }
                species::ETHANOL => self.evaporate(k, 351.4, 38_560.0, species::ETHANOL_VAPOUR),
                species::WICK => self.wick(k),
                species::ETHANOL_VAPOUR if c.t < 351.4 && self.touches_surface(k) => {
                    self.cells[k] = Cell {
                        latent: 38_560.0 * PACKET_MOL,
                        t: 351.4,
                        ..Cell::new(species::ETHANOL, 351.4)
                    };
                }
                ICE if c.t > MELT => {
                    let extra = (c.t - MELT) * c.capacity();
                    self.cells[k] = Cell {
                        sp: WATER,
                        latent: -FUSE * c.water + extra,
                        t: MELT,
                        ..c
                    };
                }
                _ => {}
            }
        }
    }

    /// A liquid packet that turns to vapour whole at its boiling point once
    /// it has taken in its latent heat, if there is gas beside or above it.
    fn evaporate(&mut self, k: usize, boil: f64, latent_j_mol: f64, vapour: u8) {
        let mut c = self.cells[k];
        let cap = c.capacity();
        if c.t > boil {
            c.latent += (c.t - boil) * cap;
            c.t = boil;
        } else if c.latent > 0.0 {
            let d = c.latent.min((boil - c.t) * cap);
            c.latent -= d;
            c.t += d / cap;
        }
        let (x, y) = ((k % W) as isize, (k / W) as isize);
        let open = self
            .at(x, y - 1)
            .is_some_and(|j| get(self.cells[j].sp).phase == Phase::Gas);
        if c.latent >= latent_j_mol * PACKET_MOL && open {
            c = Cell {
                stamp: self.stamp(),
                ..Cell::new(vapour, boil)
            };
        }
        self.cells[k] = c;
    }

    /// A hot wick draws ethanol from the liquid touching it and gives it off
    /// as vapour above, paying the latent heat from its own heat. The flame
    /// keeps the wick hot; a cold or dry wick goes out.
    fn wick(&mut self, k: usize) {
        const BOIL: f64 = 351.4;
        let heat = 38_560.0 * PACKET_MOL;
        let c = self.cells[k];
        if (c.t - BOIL) * c.capacity() < heat || !self.chance(0.08) {
            return;
        }
        let (x, y) = ((k % W) as isize, (k / W) as isize);
        // Only the tip gives off vapour; the liquid is drawn up the wick
        // from wherever it touches lower down.
        let Some(up) = self
            .at(x, y - 1)
            .filter(|j| get(self.cells[*j].sp).phase == Phase::Gas)
        else {
            return;
        };
        let mut source = None;
        let mut yy = y;
        while source.is_none()
            && self
                .at(x, yy)
                .is_some_and(|j| self.cells[j].sp == species::WICK)
        {
            source = N8
                .iter()
                .filter_map(|(dx, dy)| self.at(x + dx, yy + dy))
                .find(|j| self.cells[*j].sp == species::ETHANOL);
            yy += 1;
        }
        let Some(source) = source else { return };
        let st = self.stamp();
        let t = c.t;
        let vapour = Cell {
            stamp: st,
            ..Cell::new(species::ETHANOL_VAPOUR, t)
        };
        // The vapour pushes up whatever gas sits on the tip.
        if self.cells[up].sp == AIR {
            self.cells[up] = vapour;
        } else if !self.insert(up, vapour) {
            return;
        }
        self.cells[source] = Cell {
            o2: 0,
            stamp: st,
            ..Cell::new(AIR, self.cells[source].t)
        };
        self.cells[k].t -= heat / c.capacity();
    }

    fn touches_surface(&self, k: usize) -> bool {
        let (x, y) = ((k % W) as isize, (k / W) as isize);
        N4.iter().any(|(dx, dy)| match self.at(x + dx, y + dy) {
            Some(j) => get(self.cells[j].sp).phase != Phase::Gas,
            None => true,
        })
    }

    /// Places a new packet at `k`, pushing what is there (and above it) up
    /// one cell into the first air above. False if there is no room.
    pub(crate) fn insert(&mut self, k: usize, cell: Cell) -> bool {
        let x = k % W;
        let mut y = k / W;
        loop {
            let j = y * W + x;
            if self.cells[j].sp == AIR {
                break;
            }
            if !self.movable(j) || y == 0 {
                return false;
            }
            y -= 1;
        }
        let top = y * W + x;
        let mut j = top;
        while j != k {
            self.cells[j] = self.cells[j + W];
            j += W;
        }
        self.cells[k] = cell;
        self.cells[k].stamp = self.stamp();
        true
    }

    /// The nearest air cell reachable from `k` through cells that can move
    /// (liquid, powder or gas), searching outwards in a fixed order.
    pub(crate) fn nearest_air(&self, k: usize) -> Option<usize> {
        let mut seen = vec![false; W * H];
        let mut queue = std::collections::VecDeque::new();
        seen[k] = true;
        queue.push_back(k);
        while let Some(j) = queue.pop_front() {
            let (x, y) = ((j % W) as isize, (j / W) as isize);
            for (dx, dy) in N4 {
                let Some(n) = self.at(x + dx, y + dy) else {
                    continue;
                };
                if seen[n] {
                    continue;
                }
                seen[n] = true;
                if self.cells[n].sp == AIR {
                    return Some(n);
                }
                if self.movable(n) {
                    queue.push_back(n);
                }
            }
        }
        None
    }

    pub(crate) fn record(&mut self, name: &'static str) {
        *self.runs.entry(name).or_insert(0) += 1;
    }

    pub(crate) fn pending_o(&mut self) -> &mut u32 {
        &mut self.pending_o
    }

    // ---- Instruments ----

    fn each(&self, r: Rect) -> impl Iterator<Item = &Cell> {
        (r.y0..r.y1.min(H))
            .flat_map(move |y| (r.x0..r.x1.min(W)).map(move |x| &self.cells[y * W + x]))
    }

    /// Mass of one cell, g.
    #[must_use]
    pub fn cell_mass_g(&self, c: &Cell) -> f64 {
        let packet = if species::is_packet(c.sp) {
            self.molar[usize::from(c.sp)] * PACKET_MOL
        } else {
            0.0
        };
        packet + c.water * WATER_G_MOL
    }

    /// Mass on a balance under `r`, g: packets and water, air not counted.
    #[must_use]
    pub fn mass_g(&self, r: Rect) -> f64 {
        self.each(r).map(|c| self.cell_mass_g(c)).sum::<f64>() + 0.0
    }

    /// Moles of one species in `r` (for water and ice, the water they hold).
    #[must_use]
    pub fn moles(&self, r: Rect, sp: u8) -> f64 {
        self.each(r)
            .filter(|c| c.sp == sp)
            .map(|c| {
                if species::is_packet(sp) {
                    PACKET_MOL
                } else {
                    c.water
                }
            })
            .sum::<f64>()
            + 0.0
    }

    /// Volume the gas in `r` (not air) would fill at 25 °C and 1 atm, mL.
    #[must_use]
    pub fn gas_ml(&self, r: Rect) -> f64 {
        // Smoke is solid carbon, not gas.
        let n = self
            .each(r)
            .filter(|c| c.sp != AIR && c.sp != species::SOOT && get(c.sp).phase == Phase::Gas)
            .count() as f64;
        n * PACKET_MOL * R * 298.15 / 101_325.0 * 1e6
    }

    /// A thermometer at `(x, y)`: the mean of the cells around it that are
    /// not walls, K.
    #[must_use]
    pub fn temperature_k(&self, x: usize, y: usize) -> f64 {
        let r = Rect::new(x.saturating_sub(1), y.saturating_sub(1), x + 2, y + 2);
        let (mut s, mut n) = (0.0, 0.0);
        for c in self.each(r) {
            if get(c.sp).phase != Phase::Static {
                s += c.t;
                n += 1.0;
            }
        }
        if n > 0.0 { s / n } else { AMBIENT_K }
    }

    /// A pH meter dipped in the liquid in `r`; `None` if there is none.
    #[must_use]
    pub fn ph(&self, r: Rect) -> Option<f64> {
        use species::{HCL, NAOH, VINEGAR};
        let (mut acid, mut base, mut weak, mut liquid) = (0.0, 0.0, 0.0, 0.0);
        for c in self.each(r) {
            if get(c.sp).phase == Phase::Liquid {
                liquid += c.water;
                match c.sp {
                    HCL => acid += 1.0,
                    NAOH => base += 1.0,
                    VINEGAR => weak += 1.0,
                    _ => {}
                }
            }
        }
        if liquid <= 0.0 {
            return None;
        }
        // Litres of water, at 1 g/mL.
        let v = liquid * WATER_G_MOL / 1000.0;
        let conc = |n: f64| n * PACKET_MOL / v;
        Some(if acid > base {
            -det_math::log10(conc(acid - base))
        } else if base > acid {
            14.0 + det_math::log10(conc(base - acid))
        } else if weak > 0.0 {
            // Ethanoic acid, Ka = 1.8 × 10⁻⁵.
            -det_math::log10((1.8e-5 * conc(weak)).sqrt())
        } else {
            7.0
        })
    }

    /// Packets of a species that left through the open top.
    #[must_use]
    pub fn escaped(&self, sp: u8) -> u64 {
        self.escaped[usize::from(sp)]
    }

    /// How many times each reaction has run.
    #[must_use]
    pub fn reactions_run(&self) -> &BTreeMap<&'static str, u64> {
        &self.runs
    }

    /// The reactions the bench knows, with their equations and heats.
    #[must_use]
    pub fn reactions(&self) -> &[Reaction] {
        &self.reactions
    }

    /// Hash of everything that decides the future, for replays.
    #[must_use]
    pub fn state_hash(&self) -> u64 {
        let mut h = StateHasher::default();
        h.u64(self.tick);
        h.u64(self.rng.state());
        h.u64(u64::from(self.pending_o));
        h.u64(u64::from(self.power) | (u64::from(self.open_top) << 1));
        for c in &self.cells {
            h.u64(u64::from(c.sp) | (u64::from(c.o2) << 8));
            h.f64(c.t);
            h.f64(c.water);
            h.f64(c.latent);
        }
        for &(x, y, left) in &self.splints {
            h.u64(x as u64 | ((y as u64) << 16) | (u64::from(left) << 32));
        }
        for s in &self.sources {
            h.u64(
                s.x as u64
                    | ((s.y as u64) << 16)
                    | (u64::from(s.sp) << 32)
                    | (u64::from(s.on) << 40),
            );
        }
        h.finish()
    }
}
