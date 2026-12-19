//! Build-order assembly animation (animate-3d-construction skill).
//!
//! Rules:
//!
//! - Stage order comes from the craft's attachment tree: the part that holds
//!   up the next one arrives first (a rocket from the engine upwards). Parts
//!   at the same depth, such as a symmetric pair, arrive together.
//! - Each part settles in its own frame. Its saved transform is the source of
//!   truth; the animation only adds an offset that reaches exactly zero.
//! - One normalised build clock, 0 to 1, drives every stage. The pose is a
//!   pure function of the clock, so seeking to a time gives exactly the
//!   picture that playing to it gives.
//! - Placement sounds fire only when the clock crosses a mark going forwards.
//!   Scaffolding is shown while building and removed when the build ends or
//!   is cancelled.
//! - Dust puffs at each seat for a moment after it lands, as a pure function
//!   of the clock too, and none are left at the end.
//! - Part swap: when a part's material or size changes, the old part stays
//!   until the new one seats, so the craft never has a hole in it.
//! - Reduced motion jumps to the final frame.
//! - The final frame matches a normally loaded craft bit for bit.
//!
//! This is render-only: nothing here is read by the simulation, so the
//! animation can never change a replay.

/// A part's transform relative to its parent: translation in metres.
/// Rotation is left out of the spike; parts stack along their parent's axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub translation: [f32; 3],
}

/// A part in the craft's attachment tree. Index 0 is the root (the engine).
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub parent: Option<usize>,
    pub local: Placement,
    /// Half the part's height, for the overlap checks.
    pub half_height: f32,
}

/// A craft as saved: parts with parents listed before children.
#[derive(Clone, Debug, PartialEq)]
pub struct Craft {
    pub parts: Vec<Part>,
}

impl Craft {
    /// World positions as a normally loaded craft shows them.
    #[must_use]
    pub fn loaded_positions(&self) -> Vec<[f32; 3]> {
        let mut out: Vec<[f32; 3]> = Vec::with_capacity(self.parts.len());
        for p in &self.parts {
            let base = p.parent.map_or([0.0; 3], |i| out[i]);
            out.push(add(base, p.local.translation));
        }
        out
    }

    /// Depth of each part in the attachment tree: its build stage.
    #[must_use]
    pub fn stages(&self) -> Vec<usize> {
        let mut depth: Vec<usize> = Vec::with_capacity(self.parts.len());
        for p in &self.parts {
            depth.push(p.parent.map_or(0, |i| depth[i] + 1));
        }
        depth
    }
}

fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Where a part is at one moment of the build.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PartPose {
    /// Not arrived yet.
    Hidden,
    /// Arriving: shown at this position.
    Moving([f32; 3]),
    /// Seated: exactly its loaded position.
    Seated([f32; 3]),
}

/// The plan for one build: stage windows on the 0 to 1 clock.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildPlan {
    stages: Vec<usize>,
    stage_count: usize,
    loaded: Vec<[f32; 3]>,
    /// How far above its seat a part starts, m.
    pub drop_height: f32,
}

impl BuildPlan {
    #[must_use]
    pub fn new(craft: &Craft) -> Self {
        let stages = craft.stages();
        let stage_count = stages.iter().max().map_or(0, |m| m + 1);
        BuildPlan {
            stages,
            stage_count,
            loaded: craft.loaded_positions(),
            drop_height: 2.0,
        }
    }

    /// The clock window [start, end) of a stage. Stages do not overlap, so a
    /// part only appears once the part holding it up is seated.
    #[must_use]
    pub fn window(&self, stage: usize) -> (f32, f32) {
        let n = self.stage_count.max(1) as f32;
        (stage as f32 / n, (stage + 1) as f32 / n)
    }

    /// Clock values at which a part is seated: the placement sound marks.
    #[must_use]
    pub fn marks(&self) -> Vec<f32> {
        (0..self.stage_count).map(|s| self.window(s).1).collect()
    }

    /// Every part's pose at clock `t`. A pure function of `t`.
    #[must_use]
    pub fn pose_at(&self, t: f32) -> Vec<PartPose> {
        self.stages
            .iter()
            .zip(&self.loaded)
            .map(|(&stage, &seat)| {
                let (start, end) = self.window(stage);
                if t >= end {
                    PartPose::Seated(seat)
                } else if t < start {
                    PartPose::Hidden
                } else {
                    let u = (t - start) / (end - start);
                    PartPose::Moving([seat[0], seat[1] + self.drop_height * offset(u), seat[2]])
                }
            })
            .collect()
    }

    /// Scaffolding stands while the build is running.
    #[must_use]
    pub fn scaffolding_visible(&self, t: f32, cancelled: bool) -> bool {
        !cancelled && t > 0.0 && t < 1.0
    }
}

/// How long a dust puff lasts, as a share of the whole build clock.
pub const DUST_LIFE: f32 = 0.06;

/// A dust puff where a part has just landed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff {
    pub at: [f32; 3],
    /// 0 when it appears, 1 when it is gone.
    pub age: f32,
}

impl BuildPlan {
    /// Dust puffs at clock `t`: one at each part seated within the last
    /// `DUST_LIFE` of the clock. A pure function of `t`; none at the end.
    #[must_use]
    pub fn dust_at(&self, t: f32) -> Vec<Puff> {
        if t >= 1.0 {
            return Vec::new();
        }
        self.stages
            .iter()
            .zip(&self.loaded)
            .filter_map(|(&stage, &seat)| {
                let landed = self.window(stage).1;
                let age = (t - landed) / DUST_LIFE;
                (t >= landed && age < 1.0).then_some(Puff { at: seat, age })
            })
            .collect()
    }
}

/// What to draw while a part is being replaced by a new one (a new material
/// or size) at progress `u` of the swap, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swap {
    /// The old part is drawn at its seat.
    pub old_visible: bool,
    /// The new part, arriving from above its seat.
    pub new_pose: PartPose,
}

/// The part-swap rule: the old part stays until the new one seats.
#[must_use]
pub fn swap_at(seat: [f32; 3], drop_height: f32, u: f32) -> Swap {
    if u >= 1.0 {
        return Swap {
            old_visible: false,
            new_pose: PartPose::Seated(seat),
        };
    }
    let u = u.max(0.0);
    Swap {
        old_visible: true,
        new_pose: PartPose::Moving([seat[0], seat[1] + drop_height * offset(u), seat[2]]),
    }
}

/// Height above the seat, as a share of the drop, for progress `u` in [0, 1).
/// It falls with an ease-out and a small bounce, and it is never below zero,
/// so a part never passes into the one under it.
#[must_use]
pub fn offset(u: f32) -> f32 {
    let rest = 1.0 - u;
    let ease = rest * rest * rest;
    // |sin| bounce scaled by what is left, so it fades to nothing at the seat.
    let bounce = 0.08 * rest * (u * core::f32::consts::PI * 3.0).sin().abs();
    (ease + bounce).max(0.0)
}

/// Plays the build forward in frames, firing a sound for each mark crossed.
#[derive(Clone, Debug)]
pub struct Player {
    pub t: f32,
    pub reduced_motion: bool,
    pub sounds_fired: Vec<f32>,
}

impl Player {
    #[must_use]
    pub fn new(reduced_motion: bool) -> Self {
        Player {
            t: if reduced_motion { 1.0 } else { 0.0 },
            reduced_motion,
            sounds_fired: Vec::new(),
        }
    }

    /// Moves the clock to `to`. Sounds fire only when moving forwards across a
    /// mark; seeking backwards or jumping with `seek` never fires them.
    pub fn advance(&mut self, plan: &BuildPlan, to: f32) {
        let to = to.clamp(0.0, 1.0);
        if !self.reduced_motion && to > self.t {
            for m in plan.marks() {
                if self.t < m && m <= to {
                    self.sounds_fired.push(m);
                }
            }
        }
        self.t = if self.reduced_motion { 1.0 } else { to };
    }

    /// Jumps the clock without sounds, as the timeline scrubber does.
    pub fn seek(&mut self, to: f32) {
        self.t = if self.reduced_motion {
            1.0
        } else {
            to.clamp(0.0, 1.0)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Engine, two tanks, a decoupler, a pair of side boosters on the lower
    /// tank, an upper tank and a capsule.
    fn rocket() -> Craft {
        let p = |parent: Option<usize>, x: f32, y: f32, hh: f32| Part {
            parent,
            local: Placement {
                translation: [x, y, 0.0],
            },
            half_height: hh,
        };
        Craft {
            parts: vec![
                p(None, 0.0, 0.5, 0.5),      // 0 engine
                p(Some(0), 0.0, 2.0, 1.5),   // 1 lower tank
                p(Some(1), 1.2, 0.0, 1.5),   // 2 left booster
                p(Some(1), -1.2, 0.0, 1.5),  // 3 right booster
                p(Some(1), 0.0, 1.75, 0.25), // 4 decoupler
                p(Some(4), 0.0, 1.25, 1.0),  // 5 upper tank
                p(Some(5), 0.0, 1.5, 0.5),   // 6 capsule
            ],
        }
    }

    fn y(p: PartPose) -> Option<f32> {
        match p {
            PartPose::Hidden => None,
            PartPose::Moving(v) | PartPose::Seated(v) => Some(v[1]),
        }
    }

    #[test]
    fn order_follows_the_attachment_tree() {
        assert_eq!(rocket().stages(), vec![0, 1, 2, 2, 2, 3, 4]);
    }

    #[test]
    fn seeking_matches_playing() {
        let plan = BuildPlan::new(&rocket());
        let mut played = Player::new(false);
        for frame in 1..=600 {
            let t = frame as f32 / 600.0;
            played.advance(&plan, t);
            let mut sought = Player::new(false);
            sought.seek(t);
            assert_eq!(
                plan.pose_at(played.t),
                plan.pose_at(sought.t),
                "frame {frame}"
            );
        }
    }

    #[test]
    fn final_frame_is_the_loaded_craft_exactly() {
        let craft = rocket();
        let plan = BuildPlan::new(&craft);
        let final_frame: Vec<[f32; 3]> = plan
            .pose_at(1.0)
            .into_iter()
            .map(|p| match p {
                PartPose::Seated(v) => v,
                other => panic!("not seated at the end: {other:?}"),
            })
            .collect();
        assert_eq!(final_frame, craft.loaded_positions());
    }

    #[test]
    fn no_floating_parts_and_no_part_inside_its_parent() {
        let craft = rocket();
        let plan = BuildPlan::new(&craft);
        let loaded = craft.loaded_positions();
        for t in [0.25, 0.5, 0.75, 1.0 - 1.0 / 60.0] {
            let poses = plan.pose_at(t);
            for (i, part) in craft.parts.iter().enumerate() {
                let (Some(parent), Some(cy)) = (part.parent, y(poses[i])) else {
                    continue;
                };
                // Visible only once the part holding it up is seated.
                assert!(
                    matches!(poses[parent], PartPose::Seated(_)),
                    "part {i} floats at t={t}"
                );
                // Never lower than its seat, so it cannot pass into its parent.
                assert!(cy >= loaded[i][1], "part {i} below its seat at t={t}");
            }
        }
    }

    #[test]
    fn sounds_fire_once_going_forwards_and_never_on_seek() {
        let plan = BuildPlan::new(&rocket());
        let mut p = Player::new(false);
        for frame in 1..=120 {
            p.advance(&plan, frame as f32 / 120.0);
        }
        assert_eq!(p.sounds_fired, plan.marks());
        p.advance(&plan, 0.3); // backwards
        p.seek(0.9);
        assert_eq!(p.sounds_fired.len(), plan.marks().len());
    }

    #[test]
    fn same_result_at_30_and_60_fps() {
        let plan = BuildPlan::new(&rocket());
        let (mut a, mut b) = (Player::new(false), Player::new(false));
        for f in 1..=60 {
            a.advance(&plan, f as f32 / 60.0);
        }
        for f in 1..=120 {
            b.advance(&plan, f as f32 / 120.0);
        }
        assert_eq!(plan.pose_at(a.t), plan.pose_at(b.t));
        assert_eq!(a.sounds_fired, b.sounds_fired);
    }

    #[test]
    fn reduced_motion_and_cancel() {
        let plan = BuildPlan::new(&rocket());
        let mut p = Player::new(true);
        p.advance(&plan, 0.2);
        assert_eq!(p.t, 1.0);
        assert!(p.sounds_fired.is_empty());
        assert!(plan.scaffolding_visible(0.5, false));
        assert!(!plan.scaffolding_visible(0.5, true));
        assert!(!plan.scaffolding_visible(1.0, false));
    }

    /// The skill's seek test: pause at a quarter, halfway and one frame
    /// before the end, at 30 and 60 fps. Playing there frame by frame and
    /// jumping there give the same picture.
    #[test]
    fn seek_test_at_the_fixed_times() {
        let plan = BuildPlan::new(&rocket());
        for fps in [30.0f32, 60.0] {
            let frames = (2.0 * fps) as usize; // a two-second build
            for target in [0.25f32, 0.5, 1.0 - 1.0 / frames as f32] {
                let mut played = Player::new(false);
                let mut f = 0;
                while (f as f32) / (frames as f32) < target {
                    f += 1;
                    played.advance(&plan, f as f32 / frames as f32);
                }
                let mut sought = Player::new(false);
                sought.seek(played.t);
                assert_eq!(
                    plan.pose_at(played.t),
                    plan.pose_at(sought.t),
                    "{fps} fps at {target}"
                );
                assert_eq!(plan.dust_at(played.t), plan.dust_at(sought.t));
            }
        }
    }

    #[test]
    fn dust_comes_after_a_landing_and_is_gone_at_the_end() {
        let plan = BuildPlan::new(&rocket());
        assert!(plan.dust_at(0.0).is_empty());
        let first_landing = plan.marks()[0];
        let just_after = plan.dust_at(first_landing + 0.01);
        assert_eq!(just_after.len(), 1, "the engine's puff");
        assert!(plan.dust_at(first_landing + DUST_LIFE + 0.001).is_empty());
        assert!(plan.dust_at(1.0).is_empty());
        for p in plan.dust_at(0.6) {
            assert!((0.0..1.0).contains(&p.age));
        }
    }

    #[test]
    fn a_swapped_part_never_leaves_a_hole() {
        let seat = [0.0, 2.0, 0.0];
        for i in 0..=100 {
            let u = i as f32 / 100.0;
            let s = swap_at(seat, 2.0, u);
            let new_seated = matches!(s.new_pose, PartPose::Seated(_));
            assert!(s.old_visible || new_seated, "hole at u={u}");
            if let PartPose::Moving(p) = s.new_pose {
                assert!(
                    p[1] >= seat[1],
                    "the new part passes into the old one at u={u}"
                );
            }
        }
        assert_eq!(
            swap_at(seat, 2.0, 1.0),
            Swap {
                old_visible: false,
                new_pose: PartPose::Seated(seat)
            }
        );
    }

    #[test]
    fn offset_is_never_negative_and_starts_at_the_top() {
        assert_eq!(offset(0.0), 1.0);
        for i in 0..1000 {
            assert!(offset(i as f32 / 1000.0) >= 0.0);
        }
    }
}
