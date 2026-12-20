//! A flight session: the flight, time warp on and off rails, the autopilots,
//! the burn planner and the recorder.
//!
//! Time warp has two kinds:
//! - Physics warp, 1 to 4 times: more fixed steps per frame. Everything is
//!   simulated, so it is allowed anywhere.
//! - Rails warp, 10 to 100,000 times: the craft follows its orbit exactly
//!   (Kepler's laws), so it is allowed only with the engines off and above
//!   100 km, where the air is too thin to matter. The craft drops back to
//!   1 time if it falls below 100 km, before a planned burn, or when the
//!   player fires an engine or a stage.
//!
//! A jump on rails depends only on the state where it started and the tick
//! it ends at, so it gives the same answer however many frames it took, and
//! a replay can make the same jump in one go.
//!
//! Simulation crate: no UI, file or network I/O.

pub mod plan;
pub mod recorder;

use plan::{Plan, fly_plan, step_delta_v};
use recorder::{RailsSpan, Recorder};
use sandbox_core::flight::{AUTOPILOT_TARGET_M, Flight, Laws, Status, autopilot};
use sandbox_core::rocket::{EARTH_RADIUS_M, Input};
use sandbox_core::vehicle::Vehicle;
use sandbox_core::{STEP_SECONDS, Tick};
use sandbox_orbits::Orbit;

/// The warp levels the player steps through.
pub const WARP_LEVELS: [u32; 9] = [1, 2, 3, 4, 10, 100, 1_000, 10_000, 100_000];
/// The highest warp that still runs the full physics.
pub const PHYSICS_WARP_MAX: u32 = 4;
/// Rails warp is allowed above this height, m.
pub const RAILS_FLOOR_M: f64 = 100_000.0;
/// Rails warp stops this long before a planned burn starts, ticks.
pub const STOP_BEFORE_BURN_TICKS: u64 = 600;

/// Why time warp past 4 times was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarpRefused {
    OnThePad,
    EnginesFiring,
    TooLow,
    NotFlying,
    NotALevel,
}

/// Who flies the craft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pilot {
    /// The player's input, as given.
    Manual,
    /// The autopilot to a 300 km orbit.
    ToOrbit,
    /// The planned burn.
    Plan,
}

/// One craft's flight from the pad.
#[derive(Clone, Debug)]
pub struct Session {
    pub flight: Flight,
    pub seed: u64,
    start: Flight,
    pub recorder: Recorder,
    pub pilot: Pilot,
    pub plan: Option<Plan>,
    /// The orbit the autopilot flies to, m above the surface.
    pub autopilot_target_m: f64,
    /// Ticks flown by the autopilot or the burn planner.
    pub autopilot_ticks: u64,
    warp: u32,
    /// The orbit being followed and the tick it was taken from.
    rails: Option<(Orbit, u64)>,
    delivered_m_s: f64,
}

impl Session {
    #[must_use]
    pub fn new(vehicle: Vehicle, seed: u64) -> Self {
        Self::with_laws(vehicle, seed, Laws::default())
    }

    /// A session under a mission's laws.
    #[must_use]
    pub fn with_laws(vehicle: Vehicle, seed: u64, laws: Laws) -> Self {
        let flight = Flight::with_laws(vehicle, seed, laws);
        let mut recorder = Recorder::default();
        recorder.after_step(&flight, false);
        Session {
            seed,
            start: flight.clone(),
            flight,
            recorder,
            pilot: Pilot::Manual,
            plan: None,
            autopilot_target_m: AUTOPILOT_TARGET_M,
            autopilot_ticks: 0,
            warp: 1,
            rails: None,
            delivered_m_s: 0.0,
        }
    }

    /// The craft as it stood on the pad.
    #[must_use]
    pub fn start(&self) -> &Flight {
        &self.start
    }

    #[must_use]
    pub fn warp(&self) -> u32 {
        self.warp
    }

    #[must_use]
    pub fn on_rails(&self) -> bool {
        self.rails.is_some()
    }

    /// Sets the warp level. Physics levels always work; rails levels need
    /// the engines off, the craft flying and above 100 km.
    ///
    /// # Errors
    /// Why a rails level is not allowed now.
    pub fn set_warp(&mut self, level: u32) -> Result<(), WarpRefused> {
        if !WARP_LEVELS.contains(&level) {
            return Err(WarpRefused::NotALevel);
        }
        if level <= PHYSICS_WARP_MAX {
            self.rails = None;
            self.warp = level;
            return Ok(());
        }
        let f = &self.flight;
        match f.status {
            Status::OnPad => return Err(WarpRefused::OnThePad),
            Status::Flying => {}
            _ => return Err(WarpRefused::NotFlying),
        }
        if f.input.throttle > 0 && f.can_thrust() {
            return Err(WarpRefused::EnginesFiring);
        }
        if f.altitude_m() < RAILS_FLOOR_M {
            return Err(WarpRefused::TooLow);
        }
        if self.rails.is_none() {
            let orbit = Orbit::from_state(f.laws.mu(), f.position, f.velocity, f.tick.seconds())
                .map_err(|_| WarpRefused::NotFlying)?;
            self.rails = Some((orbit, f.tick.0));
        }
        self.warp = level;
        Ok(())
    }

    /// Plans a burn (replacing any other), or clears it.
    pub fn set_plan(&mut self, plan: Option<Plan>) {
        self.plan = plan;
        self.delivered_m_s = 0.0;
        if plan.is_none() && self.pilot == Pilot::Plan {
            self.pilot = Pilot::Manual;
        }
    }

    /// Advances one frame: `warp` steps, or one jump on rails. `manual` is
    /// the player's input, used when they fly.
    pub fn frame(&mut self, manual: Input) {
        if self.rails.is_some() {
            if manual.stage || (self.pilot == Pilot::Manual && manual.throttle > 0) {
                self.rails = None;
                self.warp = 1;
            } else {
                self.rails_frame();
                return;
            }
        }
        for _ in 0..self.warp {
            self.step(manual);
            if !matches!(self.flight.status, Status::Flying | Status::OnPad) {
                self.warp = 1;
                break;
            }
        }
    }

    /// One physics step with whoever is flying.
    fn step(&mut self, manual: Input) {
        let input = match self.pilot {
            Pilot::Manual => manual,
            Pilot::ToOrbit => autopilot(&self.flight, self.autopilot_target_m),
            Pilot::Plan => match self.plan {
                Some(p) => {
                    let (input, left) = fly_plan(&self.flight, &p, self.delivered_m_s);
                    if left <= 0.05 {
                        self.plan = None;
                        self.pilot = Pilot::Manual;
                        Input {
                            throttle: 0,
                            ..input
                        }
                    } else {
                        input
                    }
                }
                None => manual,
            },
        };
        if self.pilot != Pilot::Manual {
            self.autopilot_ticks += 1;
        }
        let stage_before = self.flight.next_stage;
        self.recorder.input(self.flight.tick.0, input);
        self.flight.step(input);
        if self.pilot == Pilot::Plan {
            self.delivered_m_s += step_delta_v(&self.flight);
        }
        let staged = self.flight.next_stage != stage_before;
        self.recorder.after_step(&self.flight, staged);
    }

    /// One frame on rails: jump `warp` ticks along the orbit, stopping short
    /// of a planned burn or the top of the air.
    fn rails_frame(&mut self) {
        let Some((orbit, since)) = self.rails else {
            return;
        };
        board_rails(&mut self.flight);
        let from = self.flight.tick;
        let mut to = from.0 + u64::from(self.warp);
        if let Some(p) = self.plan {
            let half = plan::burn_seconds(&self.flight, p.delta_v_m_s()).unwrap_or(0.0) * 0.5;
            let stop = (p.at_tick as f64 - half / STEP_SECONDS) as u64;
            let stop = stop.saturating_sub(STOP_BEFORE_BURN_TICKS);
            if to >= stop {
                to = stop.max(from.0);
                self.rails = None;
                self.warp = 1;
            }
        }
        let low = |t: u64| {
            let (p, _) = orbit.state_at(Tick(t).seconds());
            p.length() - EARTH_RADIUS_M < RAILS_FLOOR_M
        };
        if low(to) {
            // The first tick below the floor, by halving.
            let (mut ok, mut bad) = (from.0, to);
            while bad - ok > 1 {
                let mid = ok + (bad - ok) / 2;
                if low(mid) {
                    bad = mid;
                } else {
                    ok = mid;
                }
            }
            to = bad;
            self.rails = None;
            self.warp = 1;
        }
        jump(&mut self.flight, &orbit, to);
        self.recorder.rails(Tick(since), &self.flight);
    }

    /// A session rebuilt from a run's inputs and rails spans up to
    /// `end_tick`, with its recorder filled as if it had just been flown:
    /// for resuming a flight after a crash or power cut, and for a
    /// teacher's replay with the scrubber and graphs. It ends in the same
    /// state, to the bit, as the session the run came from.
    #[must_use]
    pub fn restore(
        vehicle: Vehicle,
        seed: u64,
        laws: Laws,
        inputs: &[(u64, Input)],
        rails: &[RailsSpan],
        end_tick: u64,
    ) -> Self {
        let mut s = Self::with_laws(vehicle, seed, laws);
        let mut spans = rails.iter().peekable();
        let mut next = 0;
        let mut input = Input::default();
        while s.flight.tick.0 < end_tick {
            while spans.peek().is_some_and(|x| x.from < s.flight.tick.0) {
                spans.next();
            }
            if let Some(span) = spans.peek().copied()
                && span.from == s.flight.tick.0
            {
                spans.next();
                let f = &s.flight;
                let Ok(orbit) =
                    Orbit::from_state(f.laws.mu(), f.position, f.velocity, f.tick.seconds())
                else {
                    break;
                };
                board_rails(&mut s.flight);
                jump(&mut s.flight, &orbit, span.to.min(end_tick));
                s.recorder.rails(Tick(span.from), &s.flight);
                continue;
            }
            while next < inputs.len() && inputs[next].0 <= s.flight.tick.0 {
                input = inputs[next].1;
                next += 1;
            }
            let stage_before = s.flight.next_stage;
            s.recorder.input(s.flight.tick.0, input);
            s.flight.step(input);
            let staged = s.flight.next_stage != stage_before;
            s.recorder.after_step(&s.flight, staged);
        }
        s
    }

    /// Flies the recorded flight again from the pad, up to `tick`, and
    /// returns the craft there: the same inputs and the same rails jumps
    /// give the same craft, to the bit.
    #[must_use]
    pub fn replay_to(&self, tick: u64) -> Flight {
        replay(&self.start, &self.recorder, tick)
    }
}

/// What going on rails does to a craft: pieces still falling through the
/// air are left behind, it stops turning and its engines are off.
fn board_rails(f: &mut Flight) {
    f.debris.retain(|d| d.grounded);
    f.spin_rad_s = 0.0;
    f.input = Input {
        throttle: 0,
        ..f.input
    };
}

/// Puts the craft where its orbit has it at tick `to`.
fn jump(f: &mut Flight, orbit: &Orbit, to: u64) {
    let (p, v) = orbit.state_at(Tick(to).seconds());
    f.tick = Tick(to);
    f.position = p;
    f.velocity = v;
    f.spin_rad_s = 0.0;
    let r = &mut f.readout;
    r.altitude_m = p.length() - EARTH_RADIUS_M;
    r.speed_m_s = v.length();
    r.vertical_speed_m_s = v.dot(p.normalized());
    r.throttle = 0.0;
    r.thrust_n = 0.0;
    r.drag_n = 0.0;
    r.normal_n = 0.0;
    r.dynamic_pressure_pa = 0.0;
    r.g_load = 0.0;
    r.worst_load = 0.0;
}

/// Flies `recorder`'s inputs and rails jumps from `start` up to `tick`.
#[must_use]
pub fn replay(start: &Flight, recorder: &Recorder, tick: u64) -> Flight {
    replay_observed(
        start,
        &recorder.inputs,
        &recorder.rails,
        tick,
        |_| {},
        |_, _, _| {},
    )
}

/// [`replay`] from bare inputs and rails spans, calling `on_step` after each
/// physics step and `on_rails` before each jump with the craft, the orbit it
/// follows and the tick the jump ends at. The judge uses the calls to see
/// every moment of a run, including the stretches skipped on rails.
pub fn replay_observed(
    start: &Flight,
    inputs: &[(u64, Input)],
    rails: &[RailsSpan],
    tick: u64,
    mut on_step: impl FnMut(&Flight),
    mut on_rails: impl FnMut(&Flight, &Orbit, u64),
) -> Flight {
    let mut f = start.clone();
    let mut spans = rails.iter().peekable();
    let mut next_input = 0;
    let mut input = Input::default();
    while f.tick.0 < tick {
        while spans.peek().is_some_and(|s| s.from < f.tick.0) {
            spans.next();
        }
        if let Some(span) = spans.peek().copied()
            && span.from == f.tick.0
        {
            spans.next();
            let Ok(orbit) =
                Orbit::from_state(f.laws.mu(), f.position, f.velocity, f.tick.seconds())
            else {
                break;
            };
            board_rails(&mut f);
            let to = span.to.min(tick);
            on_rails(&f, &orbit, to);
            jump(&mut f, &orbit, to);
            continue;
        }
        while next_input < inputs.len() && inputs[next_input].0 <= f.tick.0 {
            input = inputs[next_input].1;
            next_input += 1;
        }
        f.step(input);
        on_step(&f);
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warp_levels_climb() {
        assert!(WARP_LEVELS.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(WARP_LEVELS[3], PHYSICS_WARP_MAX);
    }
}
