//! Block programs: a list of blocks that flies a rocket, run once per
//! simulation step. Blocks either act at once (set the throttle, point the
//! rocket, stage) or wait (for some seconds, or until a sensor passes a
//! value). The runner turns sensors into the same input a player gives,
//! so a programmed flight records and replays like any other.

use sandbox_core::rocket::Input;
use serde::{Deserialize, Serialize};

/// The most blocks in a program.
pub const MAX_BLOCKS: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sensor {
    /// Seconds since the program started.
    Time,
    AltitudeKm,
    SpeedMS,
    VerticalSpeedMS,
    /// The orbit's high point, km (0 while it is not an orbit).
    ApoapsisKm,
    PeriapsisKm,
    ThrustKn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Compare {
    Above,
    Below,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "block", rename_all = "snake_case")]
pub enum Block {
    /// Throttle, 0 to 100 %.
    Throttle {
        percent: f64,
    },
    /// Point the rocket this many degrees from straight up towards east.
    Pitch {
        degrees: f64,
    },
    /// Turn smoothly from one pitch to another as the rocket climbs.
    PitchOverHeight {
        from_km: f64,
        to_km: f64,
        from_degrees: f64,
        to_degrees: f64,
    },
    /// Fire the next stage.
    Stage,
    Wait {
        seconds: f64,
    },
    WaitUntil {
        sensor: Sensor,
        compare: Compare,
        value: f64,
    },
    /// End the program: the engines are left as they are.
    End,
}

/// What the rocket's instruments read this step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sensors {
    pub altitude_m: f64,
    pub speed_m_s: f64,
    pub vertical_speed_m_s: f64,
    pub apoapsis_m: f64,
    pub periapsis_m: f64,
    pub thrust_n: f64,
}

/// Checks a program before it flies.
///
/// # Errors
/// Too long, or a number out of range, with the block's number.
pub fn check(program: &[Block]) -> Result<(), String> {
    if program.is_empty() {
        return Err("the program is empty".into());
    }
    if program.len() > MAX_BLOCKS {
        return Err(format!("a program holds at most {MAX_BLOCKS} blocks"));
    }
    for (i, b) in program.iter().enumerate() {
        let n = i + 1;
        let ok = match *b {
            Block::Throttle { percent } => (0.0..=100.0).contains(&percent),
            Block::Pitch { degrees } => (-10.0..=180.0).contains(&degrees),
            Block::PitchOverHeight {
                from_km,
                to_km,
                from_degrees,
                to_degrees,
            } => {
                from_km.is_finite()
                    && to_km > from_km
                    && (-10.0..=180.0).contains(&from_degrees)
                    && (-10.0..=180.0).contains(&to_degrees)
            }
            Block::Wait { seconds } => seconds.is_finite() && (0.0..=36_000.0).contains(&seconds),
            Block::WaitUntil { value, .. } => value.is_finite(),
            Block::Stage | Block::End => true,
        };
        if !ok {
            return Err(format!("block {n} has a number out of range"));
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Steer {
    Fixed(f64),
    Ramp {
        from_m: f64,
        to_m: f64,
        from: f64,
        to: f64,
    },
}

/// Runs a program one simulation step at a time.
#[derive(Clone, Debug, PartialEq)]
pub struct Runner {
    program: Vec<Block>,
    /// The block running now; past the end means finished.
    pub at: usize,
    steps: u64,
    step_s: f64,
    wait_until: Option<u64>,
    throttle: f64,
    steer: Steer,
}

impl Runner {
    /// A runner for a checked program, stepping every `step_s` seconds.
    ///
    /// # Errors
    /// The program fails `check`.
    pub fn new(program: Vec<Block>, step_s: f64) -> Result<Self, String> {
        check(&program)?;
        Ok(Runner {
            program,
            at: 0,
            steps: 0,
            step_s,
            wait_until: None,
            throttle: 0.0,
            steer: Steer::Fixed(0.0),
        })
    }

    #[must_use]
    pub fn finished(&self) -> bool {
        self.at >= self.program.len()
    }

    fn read(&self, s: &Sensors, sensor: Sensor) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        let t = self.steps as f64 * self.step_s;
        match sensor {
            Sensor::Time => t,
            Sensor::AltitudeKm => s.altitude_m / 1000.0,
            Sensor::SpeedMS => s.speed_m_s,
            Sensor::VerticalSpeedMS => s.vertical_speed_m_s,
            Sensor::ApoapsisKm => s.apoapsis_m / 1000.0,
            Sensor::PeriapsisKm => s.periapsis_m / 1000.0,
            Sensor::ThrustKn => s.thrust_n / 1000.0,
        }
    }

    /// The input for this step. Instant blocks run until one waits, up to
    /// the whole program in one step.
    pub fn step(&mut self, s: &Sensors) -> Input {
        let mut stage = false;
        let mut guard = 0;
        while let Some(b) = self.program.get(self.at).copied() {
            guard += 1;
            if guard > MAX_BLOCKS {
                break;
            }
            match b {
                Block::Throttle { percent } => self.throttle = percent / 100.0,
                Block::Pitch { degrees } => self.steer = Steer::Fixed(degrees),
                Block::PitchOverHeight {
                    from_km,
                    to_km,
                    from_degrees,
                    to_degrees,
                } => {
                    self.steer = Steer::Ramp {
                        from_m: from_km * 1000.0,
                        to_m: to_km * 1000.0,
                        from: from_degrees,
                        to: to_degrees,
                    };
                }
                Block::Stage => {
                    if stage {
                        // One stage a step: the next one fires next step.
                        break;
                    }
                    stage = true;
                }
                Block::Wait { seconds } => {
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    let n = (seconds / self.step_s).round() as u64;
                    let until = *self.wait_until.get_or_insert(self.steps + n);
                    if self.steps < until {
                        break;
                    }
                    self.wait_until = None;
                }
                Block::WaitUntil {
                    sensor,
                    compare,
                    value,
                } => {
                    let v = self.read(s, sensor);
                    let met = match compare {
                        Compare::Above => v > value,
                        Compare::Below => v < value,
                    };
                    if !met {
                        break;
                    }
                }
                Block::End => {
                    self.at = self.program.len();
                    break;
                }
            }
            self.at += 1;
        }
        self.steps += 1;
        let pitch = match self.steer {
            Steer::Fixed(d) => d,
            Steer::Ramp {
                from_m,
                to_m,
                from,
                to,
            } => {
                let u = ((s.altitude_m - from_m) / (to_m - from_m)).clamp(0.0, 1.0);
                from + (to - from) * u
            }
        };
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        Input {
            throttle: (self.throttle.clamp(0.0, 1.0) * 255.0).round() as u8,
            pitch_mdeg: (pitch * 1000.0).round() as i32,
            stage,
        }
    }
}

/// A starter program: a gravity turn to orbit for a two-stage rocket.
#[must_use]
pub fn example() -> Vec<Block> {
    vec![
        Block::Throttle { percent: 100.0 },
        Block::Stage,
        Block::WaitUntil {
            sensor: Sensor::AltitudeKm,
            compare: Compare::Above,
            value: 1.0,
        },
        Block::PitchOverHeight {
            from_km: 1.0,
            to_km: 45.0,
            from_degrees: 0.0,
            to_degrees: 80.0,
        },
        Block::WaitUntil {
            sensor: Sensor::ThrustKn,
            compare: Compare::Below,
            value: 1.0,
        },
        Block::Stage,
        Block::Wait { seconds: 1.0 },
        Block::Stage,
        Block::Pitch { degrees: 88.0 },
        Block::WaitUntil {
            sensor: Sensor::ApoapsisKm,
            compare: Compare::Above,
            value: 300.0,
        },
        Block::Throttle { percent: 0.0 },
        Block::WaitUntil {
            sensor: Sensor::VerticalSpeedMS,
            compare: Compare::Below,
            value: 5.0,
        },
        Block::Pitch { degrees: 90.0 },
        Block::Throttle { percent: 100.0 },
        Block::WaitUntil {
            sensor: Sensor::PeriapsisKm,
            compare: Compare::Above,
            value: 250.0,
        },
        Block::Throttle { percent: 0.0 },
        Block::End,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    #[test]
    fn instant_blocks_run_together_and_waits_hold() {
        let mut r = Runner::new(
            vec![
                Block::Throttle { percent: 50.0 },
                Block::Pitch { degrees: 10.0 },
                Block::Wait { seconds: 1.0 },
                Block::Throttle { percent: 100.0 },
            ],
            DT,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let s = Sensors::default();
        let first = r.step(&s);
        assert_eq!((first.throttle, first.pitch_mdeg), (128, 10_000));
        for _ in 0..58 {
            assert_eq!(r.step(&s).throttle, 128);
        }
        assert_eq!(r.step(&s).throttle, 128);
        assert_eq!(r.step(&s).throttle, 255);
        assert!(r.finished());
    }

    #[test]
    fn wait_until_reads_sensors_and_the_ramp_follows_height() {
        let mut r = Runner::new(
            vec![
                Block::PitchOverHeight {
                    from_km: 1.0,
                    to_km: 11.0,
                    from_degrees: 0.0,
                    to_degrees: 50.0,
                },
                Block::WaitUntil {
                    sensor: Sensor::AltitudeKm,
                    compare: Compare::Above,
                    value: 20.0,
                },
                Block::Stage,
            ],
            DT,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let at = |km: f64| Sensors {
            altitude_m: km * 1000.0,
            ..Sensors::default()
        };
        assert_eq!(r.step(&at(0.5)).pitch_mdeg, 0);
        assert_eq!(r.step(&at(6.0)).pitch_mdeg, 25_000);
        let i = r.step(&at(19.0));
        assert!(!i.stage);
        assert_eq!(i.pitch_mdeg, 50_000);
        assert!(r.step(&at(21.0)).stage);
    }

    #[test]
    fn two_stages_in_a_row_fire_on_separate_steps() {
        let mut r =
            Runner::new(vec![Block::Stage, Block::Stage], DT).unwrap_or_else(|e| panic!("{e}"));
        assert!(r.step(&Sensors::default()).stage);
        assert!(r.step(&Sensors::default()).stage);
        assert!(r.finished());
    }

    #[test]
    fn bad_programs_are_refused_and_json_round_trips() {
        assert!(check(&[]).is_err());
        assert!(check(&[Block::Throttle { percent: 150.0 }]).is_err());
        assert!(check(&vec![Block::Stage; MAX_BLOCKS + 1]).is_err());
        let p = example();
        assert!(check(&p).is_ok());
        let json = serde_json::to_string(&p).unwrap_or_default();
        assert!(json.contains("\"block\":\"wait_until\""));
        let back: Vec<Block> = serde_json::from_str(&json).unwrap_or_default();
        assert_eq!(back, p);
    }
}
