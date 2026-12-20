//! Flight of a part-built craft: one rigid body in the plane of the equator,
//! with thrust from its engines, air from the standard atmosphere, steering
//! by gimbal and reaction wheel, and loads on every part of the stack.
//!
//! The craft flies in the x-y plane, like the spike's test rocket: position
//! and velocity are 3D vectors with z = 0, and the attitude is one angle,
//! the direction of the craft's axis measured from +x. The pad sits at
//! (0, R, 0) and east is +x there, so a launch pitches over toward +x.
//!
//! `position` is the centre of mass. When the mass moves inside the craft
//! (propellant drains, a stage drops), the position is shifted so that the
//! parts that stay on do not jump.
//!
//! What is simplified, and why it is fair at school level:
//! - No Earth rotation: the pad does not give the craft a free 400 m/s.
//! - Drag acts along the air flow on the drag reference area, with
//!   `Cd = 0.3` for a pointed nose and `0.75` for a blunt top, and a
//!   transonic rise around Mach 1.
//! - The side ("normal") force is `q * sin(a) * area` with each body's
//!   normal-force area (see `vehicle::Body`), acting at the centre of
//!   pressure, plus crossflow drag `q * 1.2 * sin(a) * |sin(a)| * silhouette`
//!   acting at the silhouette's centre (Allen and Jorgensen). The first is
//!   what makes an unstable rocket flip; the second is what breaks a rocket
//!   turned side-on in thick air.
//! - Loads are checked at the bottom of each part on the craft's axis:
//!   the share of its compression strength used plus the share of its
//!   bending strength used must stay below 1. Radial parts (fins, side boosters) add
//!   their forces to the stack but are not checked themselves.

use crate::atmosphere;
use crate::det_math;
use crate::hash::StateHasher;
use crate::rng::Rng;
use crate::rocket::{EARTH_MU, EARTH_RADIUS_M, Input};
use crate::vec3::Vec3;
use crate::vehicle::{Balance, BodyKind, Vehicle};
use crate::{STEP_SECONDS, Tick};
use core::f64::consts::{FRAC_PI_2, PI};

/// Torque the probe core's reaction wheels give, N m.
pub const REACTION_WHEEL_NM: f64 = 20_000.0;
/// Touching the ground slower than this is a landing, faster a crash, m/s.
pub const CRASH_SPEED_M_S: f64 = 10.0;
/// Strongest gust at sea level, m/s; it thins with the air.
pub const GUST_M_S: f64 = 3.0;
const CD_POINTED: f64 = 0.3;
const CD_BLUNT: f64 = 0.75;
/// Steering: natural frequency 1 rad/s, critically damped.
const STEER_KP: f64 = 1.0;
const STEER_KD: f64 = 2.0;
const SEA_LEVEL_DENSITY: f64 = 1.225;
/// Drag coefficient of a cylinder side-on to the flow.
const CROSSFLOW_CD: f64 = 1.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    OnPad,
    Flying,
    Landed,
    Crashed,
    /// A part failed under load; the pieces fall with engines off.
    BrokeUp,
    /// The numbers stopped being finite: a bug, never a game event.
    Failed,
}

impl Status {
    fn code(self) -> u64 {
        match self {
            Status::OnPad => 0,
            Status::Flying => 1,
            Status::Landed => 2,
            Status::Crashed => 3,
            Status::BrokeUp => 4,
            Status::Failed => 5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadKind {
    Compression,
    Tension,
    Bending,
}

/// The part that broke, with the load it saw and the most it could carry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Failure {
    pub tick: Tick,
    pub body: usize,
    pub kind: LoadKind,
    /// The larger of the two loads: N for compression and tension, N m for
    /// bending, with that kind's limit.
    pub load: f64,
    pub limit: f64,
    /// Compression share plus bending share at the moment it broke (over 1).
    pub share: f64,
}

/// The last step's numbers, for the HUD, the recorder and the force arrows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Readout {
    pub altitude_m: f64,
    pub speed_m_s: f64,
    pub vertical_speed_m_s: f64,
    pub mach: f64,
    pub dynamic_pressure_pa: f64,
    /// Signed: positive when the air comes from the craft's +n side.
    pub angle_of_attack_rad: f64,
    pub throttle: f64,
    pub thrust_n: f64,
    pub drag_n: f64,
    /// Side force from the air, signed along the craft's normal.
    pub normal_n: f64,
    pub weight_n: f64,
    /// Acceleration the crew would feel, in g.
    pub g_load: f64,
    /// Highest load on any part as a share of its limit (1 = breaks).
    pub worst_load: f64,
    pub worst_body: usize,
    pub balance: Balance,
}

/// A piece that came off at a separation. It falls with gravity and drag.
#[derive(Clone, Debug, PartialEq)]
pub struct Debris {
    pub bodies: Vec<usize>,
    pub position: Vec3,
    pub velocity: Vec3,
    pub angle_rad: f64,
    /// Centre of mass along the craft axis when it came off, m.
    pub com_y_m: f64,
    pub mass_kg: f64,
    pub area_m2: f64,
    pub grounded: bool,
}

/// The rules a flight runs under: a mission's third slot. Each is a
/// multiple of the real value, so 1 and 1 is the real Earth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Laws {
    pub gravity_scale: f64,
    pub air_density_scale: f64,
    /// Steady wind from the west at ground level, m/s (negative from the
    /// east). It grows with height to a jet stream 2.5 times as strong near
    /// 11 km, then dies away; 0 is still air apart from the gusts.
    pub wind_m_s: f64,
    /// Parts break under too much load. A classroom can switch this off
    /// for free play; missions always keep it on.
    pub breakable: bool,
}

impl Default for Laws {
    fn default() -> Self {
        Laws {
            gravity_scale: 1.0,
            air_density_scale: 1.0,
            wind_m_s: 0.0,
            breakable: true,
        }
    }
}

impl Laws {
    /// Earth's gravitational parameter under these laws, m^3/s^2.
    #[must_use]
    pub fn mu(&self) -> f64 {
        EARTH_MU * self.gravity_scale
    }

    /// The wind toward the east at `altitude_m`, m/s.
    #[must_use]
    pub fn wind_at(&self, altitude_m: f64) -> f64 {
        if self.wind_m_s == 0.0 {
            return 0.0;
        }
        let jet = (altitude_m - 11_000.0) / 5_000.0;
        let fade = if altitude_m > 30_000.0 {
            det_math::exp(-(altitude_m - 30_000.0) / 5_000.0)
        } else {
            1.0
        };
        self.wind_m_s * (1.0 + 1.5 * det_math::exp(-jet * jet)) * fade
    }

    /// The air at `altitude_m` under these laws: density and pressure
    /// scale together, as if there were more or less of the same air.
    #[must_use]
    pub fn air(&self, altitude_m: f64) -> atmosphere::Air {
        let mut a = atmosphere::air(altitude_m);
        a.density_kg_m3 *= self.air_density_scale;
        a.pressure_pa *= self.air_density_scale;
        a
    }
}

/// A flight: the craft and everything that changes as it flies.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    pub tick: Tick,
    pub rng: Rng,
    pub vehicle: Vehicle,
    pub attached: Vec<bool>,
    pub lit: Vec<bool>,
    /// The next stage to fire.
    pub next_stage: usize,
    pub position: Vec3,
    pub velocity: Vec3,
    /// Direction of the craft's axis, radians from +x.
    pub angle_rad: f64,
    pub spin_rad_s: f64,
    pub input: Input,
    pub status: Status,
    pub failure: Option<Failure>,
    pub readout: Readout,
    pub debris: Vec<Debris>,
    pub laws: Laws,
    /// Centre of mass along the axis the position refers to, m.
    com_y_m: f64,
    /// All bodies, highest first: the order loads are summed in.
    order: Vec<usize>,
    /// Per body in `order`: compression and bending at its bottom.
    stations: Vec<(f64, f64)>,
}

/// Wraps an angle into (-pi, pi].
fn wrap(a: f64) -> f64 {
    let mut a = a % (2.0 * PI);
    if a > PI {
        a -= 2.0 * PI;
    } else if a <= -PI {
        a += 2.0 * PI;
    }
    a
}

/// Local up and east at a position.
fn frame(position: Vec3) -> (Vec3, Vec3) {
    let up = position.normalized();
    (up, Vec3::new(up.y, -up.x, 0.0))
}

impl Flight {
    /// A craft standing on the pad, nothing fired.
    #[must_use]
    pub fn new(vehicle: Vehicle, seed: u64) -> Self {
        Self::with_laws(vehicle, seed, Laws::default())
    }

    /// A craft standing on the pad, under a mission's laws.
    #[must_use]
    pub fn with_laws(vehicle: Vehicle, seed: u64, laws: Laws) -> Self {
        let n = vehicle.bodies.len();
        let attached = vec![true; n];
        let bal = vehicle.balance(&attached);
        let mut order: Vec<usize> = (0..n).collect();
        // Highest first; ties by index so the order never depends on a sort's whims.
        order.sort_by(|&a, &b| {
            vehicle.bodies[b]
                .y()
                .total_cmp(&vehicle.bodies[a].y())
                .then(a.cmp(&b))
        });
        let clearance = bal.com_y_m - bal.bottom_y_m;
        let mut f = Flight {
            tick: Tick(0),
            rng: Rng::new(seed),
            vehicle,
            attached,
            lit: vec![false; n],
            next_stage: 0,
            position: Vec3::new(0.0, EARTH_RADIUS_M + clearance, 0.0),
            velocity: Vec3::ZERO,
            angle_rad: FRAC_PI_2,
            spin_rad_s: 0.0,
            input: Input::default(),
            status: Status::OnPad,
            failure: None,
            readout: Readout::default(),
            debris: Vec::new(),
            laws,
            com_y_m: bal.com_y_m,
            order,
            stations: vec![(0.0, 0.0); n],
        };
        f.readout.balance = bal;
        f.readout.altitude_m = clearance;
        f
    }

    /// The craft's axis as a unit vector.
    #[must_use]
    pub fn axis(&self) -> Vec3 {
        Vec3::new(
            det_math::cos(self.angle_rad),
            det_math::sin(self.angle_rad),
            0.0,
        )
    }

    /// Where body `i` is now, m (its centre on the craft's axis; radial
    /// offsets are left to the renderer).
    #[must_use]
    pub fn body_position(&self, i: usize) -> Vec3 {
        let y = self.vehicle.bodies[i].y() - self.com_y_m;
        self.position + self.axis() * y
    }

    #[must_use]
    pub fn altitude_m(&self) -> f64 {
        self.position.length() - EARTH_RADIUS_M
    }

    #[must_use]
    pub fn vertical_speed_m_s(&self) -> f64 {
        self.velocity.dot(self.position.normalized())
    }

    /// Low and high point of the current path above the surface, m; `None`
    /// once it escapes.
    #[must_use]
    pub fn apsides_altitude_m(&self) -> Option<(f64, f64)> {
        let r = self.position.length();
        let mu = self.laws.mu();
        let energy = self.velocity.dot(self.velocity) * 0.5 - mu / r;
        if energy >= 0.0 {
            return None;
        }
        let a = -mu / (2.0 * energy);
        let h = self.position.cross(self.velocity).length();
        let e = (1.0 + 2.0 * energy * h * h / (mu * mu)).max(0.0).sqrt();
        Some((
            a * (1.0 - e) - EARTH_RADIUS_M,
            a * (1.0 + e) - EARTH_RADIUS_M,
        ))
    }

    /// The direction of flight, degrees from the local vertical toward east.
    #[must_use]
    pub fn prograde_pitch_deg(&self) -> f64 {
        let (up, east) = frame(self.position);
        det_math::atan2(self.velocity.dot(east), self.velocity.dot(up)) * 180.0 / PI
    }

    /// True if any lit engine still on the craft has propellant to burn.
    #[must_use]
    pub fn can_thrust(&self) -> bool {
        (0..self.vehicle.bodies.len()).any(|i| {
            self.attached[i]
                && self.lit[i]
                && self.vehicle.bodies[i].engine.is_some()
                && self
                    .vehicle
                    .group_propellant(self.vehicle.feed_group[i], &self.attached)
                    > 0.0
        })
    }

    /// Fires the next stage: decouplers let go, engines light.
    fn fire_stage(&mut self) {
        let Some(stage) = self.vehicle.stages.get(self.next_stage) else {
            return;
        };
        self.next_stage += 1;
        let stage = stage.clone();
        let before = self.attached.clone();
        for &i in &stage {
            if !self.attached[i] {
                continue;
            }
            match self.vehicle.bodies[i].kind {
                BodyKind::Decoupler => self.vehicle.separate(i, &mut self.attached),
                BodyKind::Engine => self.lit[i] = true,
                _ => {}
            }
        }
        let gone: Vec<usize> = (0..before.len())
            .filter(|&i| before[i] && !self.attached[i])
            .collect();
        if gone.is_empty() {
            return;
        }
        let mut only = vec![false; before.len()];
        for &i in &gone {
            only[i] = true;
        }
        let piece = self.vehicle.balance(&only);
        let axis = self.axis();
        self.debris.push(Debris {
            bodies: gone,
            position: self.position + axis * (piece.com_y_m - self.com_y_m),
            velocity: self.velocity,
            angle_rad: self.angle_rad,
            com_y_m: piece.com_y_m,
            mass_kg: piece.mass_kg,
            area_m2: piece.reference_area_m2.max(0.1),
            grounded: false,
        });
        self.recentre();
    }

    /// Moves the position to the new centre of mass so the parts stay put.
    fn recentre(&mut self) {
        let com = self.vehicle.balance(&self.attached).com_y_m;
        self.position += self.axis() * (com - self.com_y_m);
        self.com_y_m = com;
    }

    /// One fixed step.
    pub fn step(&mut self, input: Input) {
        self.tick = self.tick.next();
        self.step_debris();
        if matches!(
            self.status,
            Status::Landed | Status::Crashed | Status::Failed
        ) {
            return;
        }
        let broken = self.status == Status::BrokeUp;
        self.input = input;
        if input.stage && !broken {
            self.fire_stage();
        }

        let bal = self.vehicle.balance(&self.attached);
        let mass = bal.mass_kg;
        let r = self.position.length();
        let (up, east) = frame(self.position);
        let altitude = r - EARTH_RADIUS_M;
        let air = self.laws.air(altitude);
        let thin = air.density_kg_m3 / SEA_LEVEL_DENSITY;
        let gust = self.rng.next_signed_unit() * GUST_M_S * thin;
        let air_velocity = self.velocity - east * (gust + self.laws.wind_at(altitude));
        let speed = air_velocity.length();
        let d = self.axis();
        let n = Vec3::new(-d.y, d.x, 0.0);
        let q = 0.5 * air.density_kg_m3 * speed * speed;
        let (v_ax, v_n) = (air_velocity.dot(d), air_velocity.dot(n));
        let aoa = if speed > 0.1 {
            det_math::atan2(v_n, v_ax)
        } else {
            0.0
        };
        let sin_a = if speed > 0.1 { v_n / speed } else { 0.0 };
        let mach = speed / air.speed_of_sound_m_s;

        // Drag along the flow, with the transonic rise.
        let base = if bal.pointed { CD_POINTED } else { CD_BLUNT };
        let m1 = (mach - 1.0) / 0.3;
        let cd = base * (1.0 + 1.2 * det_math::exp(-m1 * m1));
        let drag_n = q * cd * bal.reference_area_m2;
        let drag = if speed > 0.1 {
            air_velocity * (-drag_n / speed)
        } else {
            Vec3::ZERO
        };
        // Side force: the small-angle part at the centre of pressure, and
        // crossflow drag on the whole silhouette, which grows with the
        // square of the angle.
        let lift_n = -q * bal.side_area_m2 * sin_a;
        let cross_n = -q * CROSSFLOW_CD * bal.planform_m2 * sin_a * sin_a.abs();
        let normal_n = lift_n + cross_n;
        let aero_torque =
            (bal.cop_y_m - bal.com_y_m) * lift_n + (bal.planform_y_m - bal.com_y_m) * cross_n;

        // Engines.
        let throttle = if broken {
            0.0
        } else {
            f64::from(input.throttle) / 255.0
        };
        let mut thrust_n = 0.0;
        let mut thrust_y = 0.0;
        let mut gimbal = 0.0;
        if throttle > 0.0 {
            for i in 0..self.vehicle.bodies.len() {
                if !(self.attached[i] && self.lit[i]) {
                    continue;
                }
                let Some(e) = self.vehicle.bodies[i].engine else {
                    continue;
                };
                let want = e.mass_flow_kg_s * throttle * STEP_SECONDS;
                let got = self
                    .vehicle
                    .drain(self.vehicle.feed_group[i], want, &self.attached);
                if got <= 0.0 {
                    continue;
                }
                let f = e.thrust_n(air.pressure_pa) * throttle * (got / want);
                thrust_n += f;
                thrust_y += f * self.vehicle.bodies[i].y();
                gimbal += f * det_math::sin(e.gimbal_rad);
            }
        }

        // Steering: reaction wheels first, then the gimbals.
        let inertia = bal.inertia_kg_m2.max(1.0);
        let (mut tau_ctrl, mut side_push) = (0.0, 0.0);
        if !broken && self.status != Status::OnPad {
            let p = f64::from(input.pitch_mdeg) * (PI / 180_000.0);
            let t = up * det_math::cos(p) + east * det_math::sin(p);
            let err = wrap(det_math::atan2(t.y, t.x) - self.angle_rad);
            let want = inertia * (STEER_KP * err - STEER_KD * self.spin_rad_s) - aero_torque;
            let wheel = if self.has_core() {
                REACTION_WHEEL_NM
            } else {
                0.0
            };
            let tau_w = want.clamp(-wheel, wheel);
            let mut tau_g = 0.0;
            if thrust_n > 0.0 {
                let lever = thrust_y / thrust_n - bal.com_y_m;
                if lever.abs() > 0.1 {
                    let most = gimbal * lever.abs();
                    tau_g = (want - tau_w).clamp(-most, most);
                    side_push = tau_g / lever;
                }
            }
            tau_ctrl = tau_w + tau_g;
        }
        let spin_accel = (tau_ctrl + aero_torque) / inertia;

        let weight = self.laws.mu() / (r * r);
        let push = d * thrust_n + drag + n * (normal_n + side_push);
        let felt = push * (1.0 / mass);
        let accel = felt - up * weight;

        if self.status == Status::OnPad {
            if accel.dot(up) <= 0.0 {
                self.finish_readout(
                    bal, altitude, speed, mach, q, aoa, throttle, thrust_n, drag_n, normal_n,
                    weight, felt,
                );
                self.recentre();
                return;
            }
            self.status = Status::Flying;
        }

        if !broken {
            self.check_loads(
                &bal, thrust_n, drag_n, lift_n, cross_n, side_push, felt, spin_accel,
            );
        }

        self.spin_rad_s += spin_accel * STEP_SECONDS;
        self.angle_rad = wrap(self.angle_rad + self.spin_rad_s * STEP_SECONDS);
        self.velocity += accel * STEP_SECONDS;
        self.position += self.velocity * STEP_SECONDS;
        self.recentre();
        self.finish_readout(
            bal, altitude, speed, mach, q, aoa, throttle, thrust_n, drag_n, normal_n, weight, felt,
        );

        if !self.position.is_finite() || !self.velocity.is_finite() || !self.angle_rad.is_finite() {
            self.status = Status::Failed;
        } else if self.altitude_m() < 0.0 {
            // A broken craft's pieces hit the ground as a crash.
            self.status = if !broken && self.velocity.length() < CRASH_SPEED_M_S {
                Status::Landed
            } else {
                Status::Crashed
            };
            self.velocity = Vec3::ZERO;
            self.spin_rad_s = 0.0;
        }
    }

    fn has_core(&self) -> bool {
        self.vehicle
            .bodies
            .iter()
            .zip(&self.attached)
            .any(|(b, a)| *a && b.kind == BodyKind::Payload)
    }

    #[allow(clippy::too_many_arguments)]
    fn finish_readout(
        &mut self,
        balance: Balance,
        altitude_m: f64,
        speed_m_s: f64,
        mach: f64,
        q: f64,
        aoa: f64,
        throttle: f64,
        thrust_n: f64,
        drag_n: f64,
        normal_n: f64,
        weight: f64,
        felt: Vec3,
    ) {
        let r = &mut self.readout;
        r.altitude_m = altitude_m;
        r.speed_m_s = speed_m_s;
        r.vertical_speed_m_s = self.velocity.dot(self.position.normalized());
        r.mach = mach;
        r.dynamic_pressure_pa = q;
        r.angle_of_attack_rad = aoa;
        r.throttle = throttle;
        r.thrust_n = thrust_n;
        r.drag_n = drag_n;
        r.normal_n = normal_n;
        r.weight_n = weight * balance.mass_kg;
        r.g_load = felt.length() / crate::rocket::STANDARD_GRAVITY;
        r.balance = balance;
    }

    /// Sums the forces on every part from the nose down and checks each
    /// part on the axis against its strength.
    #[allow(clippy::too_many_arguments)]
    fn check_loads(
        &mut self,
        bal: &Balance,
        thrust_n: f64,
        drag_n: f64,
        lift_n: f64,
        cross_n: f64,
        side_push: f64,
        felt: Vec3,
        spin_accel: f64,
    ) {
        let d = self.axis();
        let n = Vec3::new(-d.y, d.x, 0.0);
        let a_ax = felt.dot(d);
        let a_n = felt.dot(n);
        // Each lit engine carries a share of the thrust in proportion to
        // its vacuum rating.
        let mut rated = 0.0;
        for i in 0..self.vehicle.bodies.len() {
            if self.attached[i]
                && self.lit[i]
                && let Some(e) = self.vehicle.bodies[i].engine
            {
                rated += e.thrust_vac_n;
            }
        }
        let top = self
            .order
            .iter()
            .copied()
            .find(|&i| self.attached[i])
            .unwrap_or(0);
        let side_area = bal.side_area_m2.max(1e-9);
        let plan_area = bal.planform_m2.max(1e-9);
        let (mut s_ax, mut s_n, mut s_ny) = (0.0, 0.0, 0.0);
        let mut worst = (0.0, 0usize);
        for k in 0..self.order.len() {
            let i = self.order[k];
            self.stations[k] = (0.0, 0.0);
            if !self.attached[i] {
                continue;
            }
            let b = &self.vehicle.bodies[i];
            let m = b.mass_kg();
            let y = b.y();
            let mut f_ax = -m * a_ax;
            let mut f_n = b.side_area_m2 / side_area * lift_n
                + b.planform_m2() / plan_area * cross_n
                - m * (a_n + spin_accel * (y - bal.com_y_m));
            if i == top {
                f_ax -= drag_n;
            }
            if self.lit[i]
                && rated > 0.0
                && let Some(e) = b.engine
            {
                let share = e.thrust_vac_n / rated;
                f_ax += thrust_n * share;
                f_n += side_push * share;
            }
            s_ax += f_ax;
            s_n += f_n;
            s_ny += f_n * y;
            let on_axis = b.position_m[0].abs() < 1e-6 && b.position_m[2].abs() < 1e-6;
            if !on_axis {
                continue;
            }
            let station = y - b.length_m * 0.5;
            let compression = -s_ax;
            let bending = s_ny - station * s_n;
            self.stations[k] = (compression, bending);
            let limit_ax = b.axial_strength_n.max(1.0);
            let limit_bend = b.bend_strength_nm.max(1.0);
            // Compression and bending add up: a wall already squeezed buckles
            // under less bending. Tension only adds to the bending side's
            // relief, so it is checked on its own.
            let share_bend = bending.abs() / limit_bend;
            let (ratio, kind, load, limit) = if compression >= 0.0 {
                let share_ax = compression / limit_ax;
                if share_ax >= share_bend {
                    (
                        share_ax + share_bend,
                        LoadKind::Compression,
                        compression,
                        limit_ax,
                    )
                } else {
                    (
                        share_ax + share_bend,
                        LoadKind::Bending,
                        bending.abs(),
                        limit_bend,
                    )
                }
            } else if -compression / limit_ax >= share_bend {
                (
                    -compression / limit_ax,
                    LoadKind::Tension,
                    -compression,
                    limit_ax,
                )
            } else {
                (share_bend, LoadKind::Bending, bending.abs(), limit_bend)
            };
            if ratio > worst.0 {
                worst = (ratio, i);
            }
            if ratio > 1.0 && self.failure.is_none() && self.laws.breakable {
                self.failure = Some(Failure {
                    tick: self.tick,
                    body: i,
                    kind,
                    load,
                    limit,
                    share: ratio,
                });
                self.status = Status::BrokeUp;
            }
        }
        self.readout.worst_load = worst.0;
        self.readout.worst_body = worst.1;
    }

    fn step_debris(&mut self) {
        let laws = self.laws;
        for p in &mut self.debris {
            if p.grounded {
                continue;
            }
            let r = p.position.length();
            let up = p.position * (1.0 / r);
            let air = laws.air(r - EARTH_RADIUS_M);
            let speed = p.velocity.length();
            let mut accel = up * (-laws.mu() / (r * r));
            if speed > 0.1 {
                let drag = 0.5 * air.density_kg_m3 * speed * speed * 1.0 * p.area_m2;
                accel += p.velocity * (-drag / (p.mass_kg * speed));
            }
            p.velocity += accel * STEP_SECONDS;
            p.position += p.velocity * STEP_SECONDS;
            if p.position.length() < EARTH_RADIUS_M {
                p.grounded = true;
                p.velocity = Vec3::ZERO;
            }
        }
    }

    /// Compression (N) and bending (N m) at the bottom of each body from the
    /// last step, by body index; radial parts read zero.
    #[must_use]
    pub fn station_loads(&self) -> Vec<(f64, f64)> {
        let mut out = vec![(0.0, 0.0); self.order.len()];
        for (k, &i) in self.order.iter().enumerate() {
            out[i] = self.stations[k];
        }
        out
    }

    /// Everything that decides the next step, hashed.
    #[must_use]
    pub fn state_hash(&self) -> u64 {
        let mut h = StateHasher::default();
        h.u64(self.tick.0);
        h.u64(self.rng.state());
        for v in [self.position, self.velocity] {
            h.f64(v.x);
            h.f64(v.y);
            h.f64(v.z);
        }
        h.f64(self.angle_rad);
        h.f64(self.spin_rad_s);
        h.f64(self.com_y_m);
        for ((b, a), l) in self
            .vehicle
            .bodies
            .iter()
            .zip(&self.attached)
            .zip(&self.lit)
        {
            h.f64(b.propellant_kg);
            h.u64(u64::from(*a) | (u64::from(*l) << 1));
        }
        h.u64(self.next_stage as u64);
        h.u64(u64::from(self.input.throttle));
        h.u64(u64::from(self.input.pitch_mdeg as u32));
        h.u64(self.status.code());
        for p in &self.debris {
            h.f64(p.position.x);
            h.f64(p.position.y);
        }
        h.finish()
    }
}

/// Target orbit for the autopilot, m above the surface.
pub const AUTOPILOT_TARGET_M: f64 = 300_000.0;
/// The autopilot throttles back to keep the felt acceleration below this, g.
pub const AUTOPILOT_MAX_G: f64 = 4.0;
/// ...and to keep the dynamic pressure near this through max-q, Pa.
pub const AUTOPILOT_MAX_Q_PA: f64 = 40_000.0;

/// Flies a craft to a circular orbit at `target_m`: straight up, a gentle
/// pitch-over, a gravity turn that stays within 2 degrees of the flight
/// path while the air is thick (and within 15 degrees once it is thin), a
/// coast to the high point and a circularising burn. Stages when the
/// engines run dry, and throttles back to stay under 4 g and through max-q.
#[must_use]
pub fn autopilot(f: &Flight, target_m: f64) -> Input {
    let deg = |d: f64| (d * 1000.0) as i32;
    let prograde = f.prograde_pitch_deg();
    // Throttle that keeps the felt acceleration under the limit, from the
    // last step's thrust and mass.
    let r = &f.readout;
    let full = if r.throttle > 0.0 && r.balance.mass_kg > 0.0 {
        r.thrust_n / r.throttle / (r.balance.mass_kg * crate::rocket::STANDARD_GRAVITY)
    } else {
        0.0
    };
    let mut share = if full > AUTOPILOT_MAX_G {
        AUTOPILOT_MAX_G / full
    } else {
        1.0
    };
    if r.dynamic_pressure_pa > AUTOPILOT_MAX_Q_PA {
        // Back off in proportion to the overshoot, never below 60 %.
        share = share.min((2.0 - r.dynamic_pressure_pa / AUTOPILOT_MAX_Q_PA).max(0.6));
    }
    let limit = (share * 255.0).clamp(40.0, 255.0) as u8;
    let hold = |throttle: u8, pitch: f64| Input {
        throttle: throttle.min(limit),
        pitch_mdeg: deg(pitch),
        stage: false,
    };
    if f.next_stage == 0 {
        return Input {
            throttle: 255,
            pitch_mdeg: 0,
            stage: true,
        };
    }
    if !f.can_thrust() && f.next_stage < f.vehicle.stages.len() {
        return Input {
            throttle: 0,
            pitch_mdeg: f.input.pitch_mdeg,
            stage: true,
        };
    }
    let alt = f.altitude_m();
    let ascent = || {
        let pitch = if alt < 1_000.0 || r.speed_m_s < 60.0 {
            0.0
        } else {
            let u = ((alt - 1_000.0) / 60_000.0).clamp(0.0, 1.0);
            let programmed = 80.0 * u.sqrt();
            // 2 degrees off the flight path in thick air, widening to 15 as
            // the dynamic pressure falls to nothing.
            let thick = (r.dynamic_pressure_pa / 5_000.0).clamp(0.0, 1.0);
            let off = 2.0 + 13.0 * (1.0 - thick);
            programmed.clamp(prograde - off, prograde + off)
        };
        hold(255, pitch)
    };
    let Some((low, high)) = f.apsides_altitude_m() else {
        return hold(0, prograde);
    };
    let burning = f.input.throttle > 0;
    let floor = if burning { 10_000.0 } else { 20_000.0 };
    if low >= target_m - floor {
        return hold(0, prograde);
    }
    if high < target_m && alt < target_m - 50_000.0 {
        return ascent();
    }
    let climb = f.vertical_speed_m_s();
    if climb > 30.0 {
        return hold(0, prograde);
    }
    let tilt = (-climb * 0.5).clamp(-30.0, 30.0);
    hold(255, 90.0 - tilt)
}

/// Straight up at full throttle until the propellant runs out: the
/// sounding rocket's flight.
#[must_use]
pub fn straight_up(f: &Flight) -> Input {
    Input {
        throttle: 255,
        pitch_mdeg: 0,
        stage: f.next_stage == 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicle::tests::two_stage;

    #[test]
    fn wrap_stays_in_range() {
        for a in [-10.0, -PI, -1.0, 0.0, 1.0, PI, 7.0] {
            let w = wrap(a);
            assert!(w > -PI - 1e-12 && w <= PI + 1e-12, "{a} -> {w}");
            assert!((det_math::sin(w) - det_math::sin(a)).abs() < 1e-9);
        }
    }

    #[test]
    fn sits_on_the_pad_until_thrust_beats_weight() {
        let mut f = Flight::new(two_stage(), 1);
        for _ in 0..60 {
            f.step(Input::default());
        }
        assert_eq!(f.status, Status::OnPad);
        assert!(f.altitude_m() > 0.0);
    }

    #[test]
    fn the_same_inputs_give_the_same_flight() {
        let run = || {
            let mut f = Flight::new(two_stage(), 7);
            for _ in 0..3_000 {
                let i = autopilot(&f, AUTOPILOT_TARGET_M);
                f.step(i);
            }
            f.state_hash()
        };
        assert_eq!(run(), run());
    }

    /// Weaker gravity or thinner air lets the same craft climb higher in
    /// the same time; the real laws give the default flight exactly.
    #[test]
    fn laws_change_the_flight() {
        let climb = |laws: Laws| {
            let mut f = Flight::with_laws(two_stage(), 7, laws);
            for _ in 0..1_800 {
                let i = straight_up(&f);
                f.step(i);
            }
            (f.altitude_m(), f.state_hash())
        };
        let real = climb(Laws::default());
        let mut plain = Flight::new(two_stage(), 7);
        for _ in 0..1_800 {
            let i = straight_up(&plain);
            plain.step(i);
        }
        assert_eq!(real.1, plain.state_hash());
        let low_g = climb(Laws {
            gravity_scale: 0.5,
            ..Laws::default()
        });
        let thin = climb(Laws {
            air_density_scale: 0.1,
            wind_m_s: 0.0,
            ..Laws::default()
        });
        assert!(low_g.0 > real.0 * 1.1, "{} vs {}", low_g.0, real.0);
        assert!(thin.0 > real.0, "{} vs {}", thin.0, real.0);
    }
}
