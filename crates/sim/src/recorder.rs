//! The flight recorder: what the craft did, ten times a second, for the
//! scrubber, the graphs, the force arrows and the break-up replay; and every
//! input, so the flight can be flown again exactly.

use sandbox_core::Tick;
use sandbox_core::flight::{Failure, Flight};
use sandbox_core::rocket::Input;

/// Ticks between samples: 6 ticks is 10 samples a second.
pub const SAMPLE_EVERY: u64 = 6;

/// One moment of a flight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    pub tick: u64,
    /// Centre of mass in the flight plane, m.
    pub position_m: [f64; 2],
    pub velocity_m_s: [f64; 2],
    pub angle_rad: f64,
    pub altitude_m: f64,
    pub speed_m_s: f64,
    pub vertical_speed_m_s: f64,
    pub mach: f64,
    pub dynamic_pressure_pa: f64,
    pub angle_of_attack_rad: f64,
    pub g_load: f64,
    pub mass_kg: f64,
    pub throttle: f64,
    pub thrust_n: f64,
    pub drag_n: f64,
    pub normal_n: f64,
    pub weight_n: f64,
    pub worst_load: f64,
    pub worst_body: usize,
    /// The next stage to fire, so the scrubber knows what was attached.
    pub next_stage: usize,
}

impl Sample {
    #[must_use]
    pub fn of(f: &Flight) -> Self {
        let r = &f.readout;
        Sample {
            tick: f.tick.0,
            position_m: [f.position.x, f.position.y],
            velocity_m_s: [f.velocity.x, f.velocity.y],
            angle_rad: f.angle_rad,
            altitude_m: f.altitude_m(),
            speed_m_s: r.speed_m_s,
            vertical_speed_m_s: r.vertical_speed_m_s,
            mach: r.mach,
            dynamic_pressure_pa: r.dynamic_pressure_pa,
            angle_of_attack_rad: r.angle_of_attack_rad,
            g_load: r.g_load,
            mass_kg: r.balance.mass_kg,
            throttle: r.throttle,
            thrust_n: r.thrust_n,
            drag_n: r.drag_n,
            normal_n: r.normal_n,
            weight_n: r.weight_n,
            worst_load: r.worst_load,
            worst_body: r.worst_body,
            next_stage: f.next_stage,
        }
    }

    /// The value a graph plots.
    #[must_use]
    pub fn value(&self, s: Series) -> f64 {
        match s {
            Series::Altitude => self.altitude_m,
            Series::Speed => self.speed_m_s,
            Series::VerticalSpeed => self.vertical_speed_m_s,
            Series::DynamicPressure => self.dynamic_pressure_pa,
            Series::GLoad => self.g_load,
            Series::Mass => self.mass_kg,
            Series::Thrust => self.thrust_n,
            Series::Drag => self.drag_n,
            Series::Load => self.worst_load,
            Series::AngleOfAttack => self.angle_of_attack_rad.to_degrees(),
        }
    }
}

/// What a graph can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Series {
    Altitude,
    Speed,
    VerticalSpeed,
    DynamicPressure,
    GLoad,
    Mass,
    Thrust,
    Drag,
    /// The highest part load as a share of its strength.
    Load,
    AngleOfAttack,
}

impl Series {
    pub const ALL: [Series; 10] = [
        Series::Altitude,
        Series::Speed,
        Series::VerticalSpeed,
        Series::DynamicPressure,
        Series::GLoad,
        Series::Mass,
        Series::Thrust,
        Series::Drag,
        Series::Load,
        Series::AngleOfAttack,
    ];
}

/// A stretch flown on rails, from one tick to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RailsSpan {
    pub from: u64,
    pub to: u64,
}

/// Everything recorded about one flight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recorder {
    pub samples: Vec<Sample>,
    /// Each input that differs from the one before, with its tick.
    pub inputs: Vec<(u64, Input)>,
    pub rails: Vec<RailsSpan>,
    pub stagings: Vec<(u64, usize)>,
    pub failure: Option<Failure>,
}

impl Recorder {
    /// Notes the input given at `tick` (the tick about to be stepped).
    pub fn input(&mut self, tick: u64, input: Input) {
        if self.inputs.last().is_none_or(|(_, last)| *last != input) {
            self.inputs.push((tick, input));
        }
    }

    /// Notes the state after a step; samples every `SAMPLE_EVERY` ticks and
    /// on anything worth seeing (a staging, a failure).
    pub fn after_step(&mut self, f: &Flight, staged: bool) {
        if staged {
            self.stagings.push((f.tick.0, f.next_stage));
        }
        if self.failure.is_none() && f.failure.is_some() {
            self.failure = f.failure;
            self.samples.push(Sample::of(f));
            return;
        }
        if staged || f.tick.0.is_multiple_of(SAMPLE_EVERY) {
            self.samples.push(Sample::of(f));
        }
    }

    /// Notes a stretch on rails along the orbit taken at tick `from`,
    /// ending at the flight's current tick. Frames on the same orbit join
    /// into one span, so a replay makes the same jump in one go.
    pub fn rails(&mut self, from: Tick, f: &Flight) {
        match self.rails.last_mut() {
            Some(span) if span.from == from.0 => span.to = f.tick.0,
            _ => self.rails.push(RailsSpan {
                from: from.0,
                to: f.tick.0,
            }),
        }
        self.samples.push(Sample::of(f));
    }

    /// The input in force at `tick`.
    #[must_use]
    pub fn input_at(&self, tick: u64) -> Input {
        let i = self.inputs.partition_point(|(t, _)| *t <= tick);
        if i == 0 {
            Input::default()
        } else {
            self.inputs[i - 1].1
        }
    }

    /// The recorded moment at `tick`, blending the two nearest samples.
    #[must_use]
    pub fn at(&self, tick: f64) -> Option<Sample> {
        let first = self.samples.first()?;
        let i = self.samples.partition_point(|s| (s.tick as f64) <= tick);
        if i == 0 {
            return Some(*first);
        }
        let a = self.samples[i - 1];
        let Some(&b) = self.samples.get(i) else {
            return Some(a);
        };
        let span = (b.tick - a.tick) as f64;
        let t = if span > 0.0 {
            ((tick - a.tick as f64) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mix = |x: f64, y: f64| x + (y - x) * t;
        let mut s = if t < 0.5 { a } else { b };
        s.position_m = [
            mix(a.position_m[0], b.position_m[0]),
            mix(a.position_m[1], b.position_m[1]),
        ];
        s.altitude_m = mix(a.altitude_m, b.altitude_m);
        s.speed_m_s = mix(a.speed_m_s, b.speed_m_s);
        s.angle_rad = a.angle_rad + wrap(b.angle_rad - a.angle_rad) * t;
        Some(s)
    }

    /// One graph's points as (seconds, value), at most `max_points` of them,
    /// keeping each bucket's extreme so peaks are not lost.
    #[must_use]
    pub fn series(&self, s: Series, max_points: usize) -> Vec<(f64, f64)> {
        let n = self.samples.len();
        if n == 0 || max_points == 0 {
            return Vec::new();
        }
        let bucket = n.div_ceil(max_points);
        self.samples
            .chunks(bucket)
            .map(|c| {
                let pick = c
                    .iter()
                    .max_by(|x, y| x.value(s).abs().total_cmp(&y.value(s).abs()))
                    .unwrap_or(&c[0]);
                (Tick(pick.tick).seconds(), pick.value(s))
            })
            .collect()
    }

    /// The tick of the last sample.
    #[must_use]
    pub fn last_tick(&self) -> u64 {
        self.samples.last().map_or(0, |s| s.tick)
    }
}

fn wrap(a: f64) -> f64 {
    let tau = core::f64::consts::TAU;
    let mut a = a % tau;
    if a > core::f64::consts::PI {
        a -= tau;
    } else if a <= -core::f64::consts::PI {
        a += tau;
    }
    a
}
