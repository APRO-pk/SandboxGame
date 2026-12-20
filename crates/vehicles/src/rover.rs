//! A ground vehicle driving over hills, on the Earth, the Moon or Mars.
//!
//! The wheels push as hard as the motors allow, but never harder than the
//! ground's grip: friction times the weight pressing down. Going uphill the
//! weight pulls back by m g sin(slope) and presses down only by
//! m g cos(slope), so the steepest hill the wheels can climb has
//! tan(slope) = friction minus rolling resistance, whatever the gravity:
//! lower gravity lowers the grip and the pull back alike. Too steep and the
//! vehicle tips over backwards first, if its centre of mass is high.

use crate::G0;
use sandbox_core::det_math;
use sandbox_core::hash::StateHasher;

pub const DT_S: f64 = 1.0 / 60.0;

/// Where the rover drives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct World {
    pub name: &'static str,
    pub gravity_m_s2: f64,
}

pub const EARTH: World = World {
    name: "Earth",
    gravity_m_s2: G0,
};
/// NASA planetary fact sheets.
pub const MOON: World = World {
    name: "Moon",
    gravity_m_s2: 1.62,
};
pub const MARS: World = World {
    name: "Mars",
    gravity_m_s2: 3.71,
};

/// The ground under the wheels: grip and rolling resistance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub name: &'static str,
    pub friction: f64,
    pub rolling: f64,
}

pub const ROCK: Surface = Surface {
    name: "Rock",
    friction: 0.8,
    rolling: 0.02,
};
pub const REGOLITH: Surface = Surface {
    name: "Loose dust (regolith)",
    friction: 0.55,
    rolling: 0.08,
};
pub const SAND: Surface = Surface {
    name: "Soft sand",
    friction: 0.4,
    rolling: 0.15,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Design {
    pub mass_kg: f64,
    pub wheels: u32,
    pub wheel_radius_m: f64,
    /// Most torque each wheel's motor gives, N m.
    pub motor_torque_nm: f64,
    /// Most power all the motors draw together, W.
    pub motor_power_w: f64,
    pub battery_wh: f64,
    /// Distance between front and rear axles, and the height of the centre
    /// of mass, m: these set how steep a hill tips it over.
    pub wheelbase_m: f64,
    pub com_height_m: f64,
}

impl Design {
    /// A six-wheeled science rover of about 900 kg.
    #[must_use]
    pub fn explorer() -> Self {
        Design {
            mass_kg: 900.0,
            wheels: 6,
            wheel_radius_m: 0.26,
            motor_torque_nm: 400.0,
            motor_power_w: 3000.0,
            battery_wh: 2000.0,
            wheelbase_m: 2.2,
            com_height_m: 1.0,
        }
    }

    /// The slope at which the rover tips over backwards, rad.
    #[must_use]
    pub fn tip_slope(&self) -> f64 {
        det_math::atan(0.5 * self.wheelbase_m / self.com_height_m)
    }
}

/// A hill profile: slopes (rad) for each stretch of `length_m`.
#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    pub stretches: Vec<(f64, f64)>,
}

impl Course {
    /// The slope at distance `x_m`, rad: the last stretch carries on.
    #[must_use]
    pub fn slope_at(&self, x_m: f64) -> f64 {
        let mut start = 0.0;
        for &(len, slope) in &self.stretches {
            if x_m < start + len {
                return slope;
            }
            start += len;
        }
        self.stretches.last().map_or(0.0, |s| s.1)
    }

    #[must_use]
    pub fn length_m(&self) -> f64 {
        self.stretches.iter().map(|s| s.0).sum()
    }

    /// Flat, then a hill of `slope_deg` for `hill_m`, then flat again.
    #[must_use]
    pub fn one_hill(slope_deg: f64, hill_m: f64) -> Self {
        Course {
            stretches: vec![(20.0, 0.0), (hill_m, slope_deg.to_radians()), (20.0, 0.0)],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls {
    /// -1 (reverse) to 1.
    pub drive: f64,
    pub brake: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Driving,
    /// Reached the end of the course.
    Arrived {
        t_s: f64,
    },
    TippedOver {
        t_s: f64,
        x_m: f64,
    },
    BatteryFlat {
        t_s: f64,
        x_m: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rover {
    pub design: Design,
    pub world: World,
    pub surface: Surface,
    pub course: Course,
    pub t_s: f64,
    pub x_m: f64,
    pub height_m: f64,
    pub speed_m_s: f64,
    pub battery_wh: f64,
    /// The wheels are spinning on the ground (asked for more push than the
    /// grip gives).
    pub slipping: bool,
    pub outcome: Outcome,
}

impl Rover {
    #[must_use]
    pub fn new(design: Design, world: World, surface: Surface, course: Course) -> Self {
        Rover {
            design,
            world,
            surface,
            course,
            t_s: 0.0,
            x_m: 0.0,
            height_m: 0.0,
            speed_m_s: 0.0,
            battery_wh: design.battery_wh,
            slipping: false,
            outcome: Outcome::Driving,
        }
    }

    #[must_use]
    pub fn slope(&self) -> f64 {
        self.course.slope_at(self.x_m)
    }

    pub fn step(&mut self, c: Controls) {
        if self.outcome != Outcome::Driving {
            return;
        }
        let d = self.design;
        let (m, g) = (d.mass_kg, self.world.gravity_m_s2);
        let slope = self.slope();
        if slope.abs() > d.tip_slope() {
            self.outcome = Outcome::TippedOver {
                t_s: self.t_s,
                x_m: self.x_m,
            };
            return;
        }
        let (ss, cs) = (det_math::sin(slope), det_math::cos(slope));
        let normal = m * g * cs;
        let grip = self.surface.friction * normal;
        let drive = c.drive.clamp(-1.0, 1.0);
        let v = self.speed_m_s;
        // What the motors ask for: torque-limited at low speed, power-limited
        // above.
        let torque_push = drive.abs() * f64::from(d.wheels) * d.motor_torque_nm / d.wheel_radius_m;
        let power_push = if self.battery_wh > 0.0 {
            drive.abs() * d.motor_power_w / v.abs().max(0.3)
        } else {
            0.0
        };
        let asked = torque_push.min(power_push);
        self.slipping = asked > grip;
        let push = asked.min(grip) * drive.signum();
        let rolling = self.surface.rolling * normal;
        let mut force = push - m * g * ss;
        // Rolling resistance and brakes oppose the motion (or hold it still).
        let resist = rolling + if c.brake { grip } else { 0.0 };
        if v.abs() < 1e-6 {
            if force.abs() <= resist {
                force = 0.0;
            } else {
                force -= resist * force.signum();
            }
        } else {
            force -= resist * v.signum();
        }
        let mut nv = v + force / m * DT_S;
        if v != 0.0 && nv.signum() != v.signum() && (c.brake || drive == 0.0) {
            nv = 0.0;
        }
        self.speed_m_s = nv;
        self.x_m = (self.x_m + nv * DT_S).max(0.0);
        self.height_m += nv * DT_S * ss;
        // Battery: the motor's mechanical output at 85 % efficiency, plus
        // 50 W for the rest of the rover.
        let power = (push * nv).max(0.0) / 0.85 + 50.0;
        self.battery_wh -= power * DT_S / 3600.0;
        self.t_s += DT_S;
        if self.battery_wh <= 0.0 {
            self.battery_wh = 0.0;
            self.outcome = Outcome::BatteryFlat {
                t_s: self.t_s,
                x_m: self.x_m,
            };
        } else if self.x_m >= self.course.length_m() {
            self.outcome = Outcome::Arrived { t_s: self.t_s };
        }
    }

    #[must_use]
    pub fn state_hash(&self) -> u64 {
        let mut h = StateHasher::default();
        for v in [
            self.t_s,
            self.x_m,
            self.height_m,
            self.speed_m_s,
            self.battery_wh,
        ] {
            h.f64(v);
        }
        h.finish()
    }
}

/// Drives at full power for up to `seconds`; returns the rover at the end.
#[must_use]
pub fn drive_course(mut r: Rover, seconds: f64) -> Rover {
    let steps = (seconds / DT_S) as u32;
    for _ in 0..steps {
        r.step(Controls {
            drive: 1.0,
            brake: false,
        });
        if r.outcome != Outcome::Driving {
            break;
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From a standing start on the hill itself, so no run-up carries it.
    fn try_hill(world: World, surface: Surface, deg: f64) -> Rover {
        let course = Course {
            stretches: vec![(40.0, deg.to_radians())],
        };
        let r = Rover::new(Design::explorer(), world, surface, course);
        drive_course(r, 600.0)
    }

    #[test]
    fn a_gentle_hill_is_climbed_and_a_steep_one_is_not() {
        // On rock the limit is atan(0.8 - 0.02) = 38 degrees, but the rover
        // tips first at atan(1.1 / 1.0) = 47.7: grip decides.
        let ok = try_hill(EARTH, ROCK, 20.0);
        assert!(
            matches!(ok.outcome, Outcome::Arrived { .. }),
            "{:?}",
            ok.outcome
        );
        let sand = try_hill(EARTH, SAND, 20.0);
        assert!(
            matches!(sand.outcome, Outcome::Driving),
            "{:?}",
            sand.outcome
        );
        assert!(sand.slipping, "the wheels spin on the sand");
    }

    #[test]
    fn the_steepest_hill_is_the_same_on_the_moon_and_on_the_earth() {
        // atan(0.55 - 0.08) = 25.2 degrees on regolith, wherever it is.
        for world in [EARTH, MOON, MARS] {
            let up = try_hill(world, REGOLITH, 24.0);
            assert!(
                matches!(up.outcome, Outcome::Arrived { .. }),
                "{} {:?}",
                world.name,
                up.outcome
            );
            let stuck = try_hill(world, REGOLITH, 26.5);
            assert!(
                matches!(stuck.outcome, Outcome::Driving),
                "{} {:?}",
                world.name,
                stuck.outcome
            );
        }
    }

    #[test]
    fn a_tall_rover_tips_over_before_it_slips() {
        let mut d = Design::explorer();
        d.com_height_m = 1.8;
        let r = Rover::new(d, EARTH, ROCK, Course::one_hill(33.0, 30.0));
        let r = drive_course(r, 600.0);
        assert!(
            matches!(r.outcome, Outcome::TippedOver { .. }),
            "{:?}",
            r.outcome
        );
    }

    #[test]
    fn a_long_drive_empties_the_battery() {
        let mut d = Design::explorer();
        d.battery_wh = 50.0;
        let r = Rover::new(
            d,
            MARS,
            REGOLITH,
            Course {
                stretches: vec![(20_000.0, 0.05)],
            },
        );
        let r = drive_course(r, 3600.0);
        assert!(
            matches!(r.outcome, Outcome::BatteryFlat { .. }),
            "{:?}",
            r.outcome
        );
    }

    #[test]
    fn the_same_drive_gives_the_same_hash() {
        let run = || try_hill(MOON, REGOLITH, 15.0).state_hash();
        assert_eq!(run(), run());
    }
}
