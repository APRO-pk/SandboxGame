//! A craft as the simulation sees it: rigid bodies stacked along the craft's
//! axis, each with its mass, propellant, size, strength and (for engines)
//! performance. The `parts` crate builds one from a craft file; this module
//! only does the physics bookkeeping: mass, centre of mass, centre of
//! pressure, inertia, propellant feed and the delta-v of each stage.
//!
//! Craft frame: y is the craft's axis, pointing to the nose; x and z are
//! across it. The craft is a stack, so only y positions matter for loads and
//! balance in this phase.

use crate::det_math;
use crate::rocket::STANDARD_GRAVITY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyKind {
    Engine,
    Tank,
    Decoupler,
    Fin,
    NoseCone,
    /// The probe core and payload: it steers, and the craft that keeps it is
    /// the one that flies on after a separation.
    Payload,
}

/// An engine's performance, from the propellant tables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineSpec {
    pub thrust_vac_n: f64,
    pub mass_flow_kg_s: f64,
    pub exit_area_m2: f64,
    /// Largest nozzle swing for steering, radians.
    pub gimbal_rad: f64,
}

impl EngineSpec {
    /// Thrust at full throttle with the air pushing back on the nozzle exit, N.
    #[must_use]
    pub fn thrust_n(&self, ambient_pa: f64) -> f64 {
        (self.thrust_vac_n - ambient_pa * self.exit_area_m2).max(0.0)
    }

    /// Specific impulse at an ambient pressure, s.
    #[must_use]
    pub fn isp_s(&self, ambient_pa: f64) -> f64 {
        self.thrust_n(ambient_pa) / (self.mass_flow_kg_s * STANDARD_GRAVITY)
    }
}

/// One rigid part.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub kind: BodyKind,
    pub name: String,
    pub parent: Option<usize>,
    /// Centre of the part in the craft frame, m.
    pub position_m: [f64; 3],
    pub radius_m: f64,
    pub length_m: f64,
    pub dry_kg: f64,
    /// Propellant now, and the most it holds, kg.
    pub propellant_kg: f64,
    pub capacity_kg: f64,
    pub engine: Option<EngineSpec>,
    /// Normal-force area, m^2: the side force at angle of attack `a` is
    /// `q * sin(a) * side_area_m2`, applied at this body's centre.
    pub side_area_m2: f64,
    /// Compression the part carries before it fails, N.
    pub axial_strength_n: f64,
    /// Bending moment the part carries before it fails, N m.
    pub bend_strength_nm: f64,
    pub melting_k: f64,
    pub cost: f64,
}

impl Body {
    /// Silhouette seen from the side, m^2.
    #[must_use]
    pub fn planform_m2(&self) -> f64 {
        match self.kind {
            BodyKind::NoseCone => self.radius_m * self.length_m,
            // A fin's radius is its span and its length its root chord.
            BodyKind::Fin => 0.75 * self.radius_m * self.length_m,
            _ => 2.0 * self.radius_m * self.length_m,
        }
    }

    #[must_use]
    pub fn mass_kg(&self) -> f64 {
        self.dry_kg + self.propellant_kg
    }

    #[must_use]
    pub fn y(&self) -> f64 {
        self.position_m[1]
    }
}

/// Aggregate figures for the attached parts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Balance {
    pub mass_kg: f64,
    /// Centre of mass along the axis, m.
    pub com_y_m: f64,
    /// Centre of pressure along the axis (side-area weighted), m.
    pub cop_y_m: f64,
    /// Largest cross-section, m^2: the drag reference area.
    pub reference_area_m2: f64,
    pub side_area_m2: f64,
    /// Silhouette seen from the side, m^2, and its centre along the axis:
    /// what crossflow drag pushes on at large angles.
    pub planform_m2: f64,
    pub planform_y_m: f64,
    /// Moment of inertia about the centre of mass, across the axis, kg m^2.
    pub inertia_kg_m2: f64,
    /// Lowest and highest point of the attached parts, m.
    pub bottom_y_m: f64,
    pub top_y_m: f64,
    /// The highest attached part is a nose cone (lower drag).
    pub pointed: bool,
    pub fins: u32,
}

impl Balance {
    /// Stability margin in body diameters: positive when the centre of
    /// pressure is behind the centre of mass, so the air turns the nose into
    /// the wind.
    #[must_use]
    pub fn stability_calibers(&self) -> f64 {
        let d = 2.0 * (self.reference_area_m2 / core::f64::consts::PI).sqrt();
        if d > 0.0 {
            (self.com_y_m - self.cop_y_m) / d
        } else {
            0.0
        }
    }
}

/// The craft: its bodies and its staging.
#[derive(Clone, Debug, PartialEq)]
pub struct Vehicle {
    pub bodies: Vec<Body>,
    /// Body indices per stage, in firing order. Firing a stage separates its
    /// decouplers and lights its engines.
    pub stages: Vec<Vec<usize>>,
    /// Which tanks feed which engines: bodies share a feed group until a
    /// decoupler starts a new one.
    pub feed_group: Vec<u32>,
}

/// Why bodies could not form a vehicle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VehicleError {
    NoBodies,
    BadParent(usize),
    BadStage(usize),
    NoPayload,
}

impl core::fmt::Display for VehicleError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            VehicleError::NoBodies => write!(f, "the craft has no parts"),
            VehicleError::BadParent(i) => write!(f, "part {i} is attached to a part after it"),
            VehicleError::BadStage(i) => write!(f, "a stage names part {i}, which does not exist"),
            VehicleError::NoPayload => {
                write!(f, "the craft needs a probe core or payload to steer")
            }
        }
    }
}

impl Vehicle {
    /// Checks the bodies and works out the feed groups.
    ///
    /// # Errors
    /// No bodies, a parent after its child, a stage naming a missing body,
    /// or nothing to steer.
    pub fn new(bodies: Vec<Body>, stages: Vec<Vec<usize>>) -> Result<Self, VehicleError> {
        if bodies.is_empty() {
            return Err(VehicleError::NoBodies);
        }
        let mut feed_group = vec![0u32; bodies.len()];
        let mut next = 1;
        for (i, b) in bodies.iter().enumerate() {
            match b.parent {
                None if i == 0 => {}
                Some(p) if p < i => {
                    feed_group[i] = if bodies[p].kind == BodyKind::Decoupler {
                        next += 1;
                        next - 1
                    } else {
                        feed_group[p]
                    };
                }
                _ => return Err(VehicleError::BadParent(i)),
            }
        }
        for s in &stages {
            if let Some(&bad) = s.iter().find(|&&i| i >= bodies.len()) {
                return Err(VehicleError::BadStage(bad));
            }
        }
        if !bodies.iter().any(|b| b.kind == BodyKind::Payload) {
            return Err(VehicleError::NoPayload);
        }
        Ok(Vehicle {
            bodies,
            stages,
            feed_group,
        })
    }

    /// True if body `i` is `ancestor` or below it in the tree.
    #[must_use]
    pub fn is_under(&self, i: usize, ancestor: usize) -> bool {
        let mut at = Some(i);
        while let Some(a) = at {
            if a == ancestor {
                return true;
            }
            at = self.bodies[a].parent;
        }
        false
    }

    /// The bodies that stay attached when decoupler `d` fires: the side of
    /// the split that holds the first payload. The decoupler goes with the
    /// side it is mounted on.
    pub fn separate(&self, d: usize, attached: &mut [bool]) {
        let Some(control) = self.bodies.iter().position(|b| b.kind == BodyKind::Payload) else {
            return;
        };
        // The part beyond the decoupler: its children's subtrees.
        let beyond = |i: usize| i != d && self.is_under(i, d);
        let keep_beyond = beyond(control);
        for (i, a) in attached.iter_mut().enumerate() {
            if beyond(i) != keep_beyond {
                *a = false;
            }
        }
    }

    /// Mass, balance and inertia of the attached bodies.
    #[must_use]
    pub fn balance(&self, attached: &[bool]) -> Balance {
        let mut b = Balance {
            bottom_y_m: f64::INFINITY,
            top_y_m: f64::NEG_INFINITY,
            ..Balance::default()
        };
        let mut moment = 0.0;
        let mut area_moment = 0.0;
        let mut plan_moment = 0.0;
        let mut top_kind = None;
        for (body, _) in self.bodies.iter().zip(attached).filter(|(_, a)| **a) {
            let m = body.mass_kg();
            b.mass_kg += m;
            moment += m * body.y();
            b.side_area_m2 += body.side_area_m2;
            area_moment += body.side_area_m2 * body.y();
            let plan = body.planform_m2();
            b.planform_m2 += plan;
            plan_moment += plan * body.y();
            let cross = core::f64::consts::PI * body.radius_m * body.radius_m;
            if body.kind != BodyKind::Fin && cross > b.reference_area_m2 {
                b.reference_area_m2 = cross;
            }
            let lo = body.y() - body.length_m * 0.5;
            let hi = body.y() + body.length_m * 0.5;
            b.bottom_y_m = b.bottom_y_m.min(lo);
            if hi > b.top_y_m {
                b.top_y_m = hi;
                top_kind = Some(body.kind);
            }
            if body.kind == BodyKind::Fin {
                b.fins += 1;
            }
        }
        if b.mass_kg > 0.0 {
            b.com_y_m = moment / b.mass_kg;
        }
        if b.side_area_m2 > 0.0 {
            b.cop_y_m = area_moment / b.side_area_m2;
        }
        if b.planform_m2 > 0.0 {
            b.planform_y_m = plan_moment / b.planform_m2;
        }
        b.pointed = top_kind == Some(BodyKind::NoseCone);
        for (body, _) in self.bodies.iter().zip(attached).filter(|(_, a)| **a) {
            let d = body.y() - b.com_y_m;
            let m = body.mass_kg();
            b.inertia_kg_m2 += m * (d * d + body.length_m * body.length_m / 12.0);
        }
        b
    }

    /// Propellant left in feed group `g` among the attached bodies, kg.
    #[must_use]
    pub fn group_propellant(&self, g: u32, attached: &[bool]) -> f64 {
        self.bodies
            .iter()
            .zip(&self.feed_group)
            .zip(attached)
            .filter(|((_, fg), a)| **fg == g && **a)
            .map(|((b, _), _)| b.propellant_kg)
            .sum()
    }

    /// Takes `kg` of propellant from feed group `g`, from every attached tank
    /// in proportion to what it holds. Returns what was actually taken.
    pub fn drain(&mut self, g: u32, kg: f64, attached: &[bool]) -> f64 {
        let have = self.group_propellant(g, attached);
        if have <= 0.0 {
            return 0.0;
        }
        let take = kg.min(have);
        let share = take / have;
        for ((b, fg), a) in self.bodies.iter_mut().zip(&self.feed_group).zip(attached) {
            if *fg == g && *a {
                b.propellant_kg -= b.propellant_kg * share;
            }
        }
        take
    }

    /// Delta-v of each stage in vacuum and at sea level, m/s, flown in order
    /// with full tanks: each stage burns its engines' feed groups dry before
    /// the next fires. A stage with no new engines has zero.
    #[must_use]
    pub fn stage_delta_v(&self) -> Vec<StageDeltaV> {
        let mut v = self.clone();
        let mut attached = vec![true; v.bodies.len()];
        let mut lit = vec![false; v.bodies.len()];
        let mut out = Vec::with_capacity(v.stages.len());
        for s in 0..v.stages.len() {
            for &i in &v.stages[s].clone() {
                if !attached[i] {
                    continue;
                }
                match v.bodies[i].kind {
                    BodyKind::Decoupler => v.separate(i, &mut attached),
                    BodyKind::Engine => lit[i] = true,
                    _ => {}
                }
            }
            let burning: Vec<usize> = (0..v.bodies.len())
                .filter(|&i| attached[i] && lit[i] && v.bodies[i].engine.is_some())
                .collect();
            let mut groups: Vec<u32> = burning.iter().map(|&i| v.feed_group[i]).collect();
            groups.sort_unstable();
            groups.dedup();
            let (mut f_vac, mut f_sl, mut mdot) = (0.0, 0.0, 0.0);
            for &i in &burning {
                if let Some(e) = v.bodies[i].engine
                    && v.group_propellant(v.feed_group[i], &attached) > 0.0
                {
                    f_vac += e.thrust_vac_n;
                    f_sl += e.thrust_n(crate::atmosphere::SEA_LEVEL_PRESSURE_PA);
                    mdot += e.mass_flow_kg_s;
                }
            }
            let m0 = v.balance(&attached).mass_kg;
            for &g in &groups {
                let have = v.group_propellant(g, &attached);
                v.drain(g, have, &attached);
            }
            let m1 = v.balance(&attached).mass_kg;
            let (dv_vac, dv_sl, twr) = if mdot > 0.0 && m1 > 0.0 && m0 > m1 {
                let ln = det_math::ln(m0 / m1);
                (
                    f_vac / mdot * ln,
                    f_sl / mdot * ln,
                    f_sl / (m0 * STANDARD_GRAVITY),
                )
            } else {
                (0.0, 0.0, 0.0)
            };
            out.push(StageDeltaV {
                vacuum_m_s: dv_vac,
                sea_level_m_s: dv_sl,
                start_mass_kg: m0,
                end_mass_kg: m1,
                thrust_to_weight_sl: twr,
                burn_s: if mdot > 0.0 { (m0 - m1) / mdot } else { 0.0 },
            });
        }
        out
    }
}

/// One stage's figures for the builder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StageDeltaV {
    pub vacuum_m_s: f64,
    pub sea_level_m_s: f64,
    pub start_mass_kg: f64,
    pub end_mass_kg: f64,
    /// Thrust over weight at lift-off conditions (sea level).
    pub thrust_to_weight_sl: f64,
    pub burn_s: f64,
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn body(kind: BodyKind, parent: Option<usize>, y: f64, dry: f64, prop: f64) -> Body {
        Body {
            kind,
            name: format!("{kind:?}"),
            parent,
            position_m: [0.0, y, 0.0],
            radius_m: 1.0,
            length_m: 2.0,
            dry_kg: dry,
            propellant_kg: prop,
            capacity_kg: prop,
            engine: (kind == BodyKind::Engine).then_some(EngineSpec {
                thrust_vac_n: 300_000.0,
                mass_flow_kg_s: 100.0,
                exit_area_m2: 0.5,
                gimbal_rad: 0.087,
            }),
            side_area_m2: if kind == BodyKind::Fin { 3.0 } else { 4.0 },
            axial_strength_n: 1e7,
            bend_strength_nm: 1e7,
            melting_k: 900.0,
            cost: 1.0,
        }
    }

    /// Engine, tank, decoupler, engine, tank, payload: a two-stage stack.
    pub(crate) fn two_stage() -> Vehicle {
        let b = vec![
            body(BodyKind::Engine, None, 0.0, 500.0, 0.0),
            body(BodyKind::Tank, Some(0), 2.0, 1_000.0, 10_000.0),
            body(BodyKind::Decoupler, Some(1), 4.0, 100.0, 0.0),
            body(BodyKind::Engine, Some(2), 5.0, 200.0, 0.0),
            body(BodyKind::Tank, Some(3), 7.0, 300.0, 3_000.0),
            body(BodyKind::Payload, Some(4), 9.0, 500.0, 0.0),
        ];
        Vehicle::new(b, vec![vec![0], vec![2, 3]]).unwrap()
    }

    #[test]
    fn feed_groups_split_at_decouplers() {
        assert_eq!(two_stage().feed_group, [0, 0, 0, 1, 1, 1]);
    }

    #[test]
    fn separation_keeps_the_payload_side() {
        let v = two_stage();
        let mut a = vec![true; 6];
        v.separate(2, &mut a);
        assert_eq!(a, [false, false, false, true, true, true]);
    }

    #[test]
    fn balance_adds_up() {
        let v = two_stage();
        let b = v.balance(&[true; 6]);
        assert_eq!(b.mass_kg, 15_600.0);
        let moment = 1_000.0 * 2.0
            + 10_000.0 * 2.0
            + 100.0 * 4.0
            + 200.0 * 5.0
            + 3_300.0 * 7.0
            + 500.0 * 9.0;
        assert!((b.com_y_m - moment / 15_600.0).abs() < 1e-9);
        assert_eq!(b.bottom_y_m, -1.0);
        assert_eq!(b.top_y_m, 10.0);
        assert!(!b.pointed);
    }

    #[test]
    fn delta_v_follows_the_rocket_equation() {
        let dv = two_stage().stage_delta_v();
        let isp_g0 = 300_000.0 / 100.0;
        let first = isp_g0 * det_math::ln(15_600.0 / 5_600.0);
        let second = isp_g0 * det_math::ln(4_000.0 / 1_000.0);
        assert!((dv[0].vacuum_m_s - first).abs() < 1e-6, "{dv:?}");
        assert!((dv[1].vacuum_m_s - second).abs() < 1e-6, "{dv:?}");
        assert!(dv[0].sea_level_m_s < dv[0].vacuum_m_s);
    }

    #[test]
    fn drain_takes_from_every_tank_in_the_group() {
        let mut v = two_stage();
        let a = [true; 6];
        assert_eq!(v.drain(1, 1_000.0, &a), 1_000.0);
        assert_eq!(v.bodies[4].propellant_kg, 2_000.0);
        assert_eq!(v.bodies[1].propellant_kg, 10_000.0);
        assert_eq!(v.drain(1, 1e9, &a), 2_000.0);
    }

    #[test]
    fn refuses_a_craft_with_nothing_to_steer() {
        let b = vec![body(BodyKind::Engine, None, 0.0, 1.0, 0.0)];
        assert_eq!(Vehicle::new(b, vec![]), Err(VehicleError::NoPayload));
    }
}
