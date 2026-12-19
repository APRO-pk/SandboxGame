//! A 500-part tower of 1 m cubes, each fixed to the one below, standing on a
//! fixed pad and then pushed by a thrust on the bottom part (a crude rocket).

use crate::{PARTS, TICKS, Timing, time_steps};
use rapier3d_f64::prelude::*;
use sandbox_core::hash::StateHasher;

struct World {
    bodies: RigidBodySet,
    colliders: ColliderSet,
    joints: ImpulseJointSet,
    multibody: MultibodyJointSet,
    soft: SoftBodySet,
    islands: IslandManager,
    broad: BroadPhaseBvh,
    narrow: NarrowPhase,
    ccd: CCDSolver,
    pipeline: PhysicsPipeline,
    params: IntegrationParameters,
    handles: Vec<RigidBodyHandle>,
}

fn build(multibody: bool) -> World {
    build_n(multibody, PARTS)
}

fn build_n(multibody: bool, parts: usize) -> World {
    let mut bodies = RigidBodySet::new();
    let mut colliders = ColliderSet::new();
    let mut joints = ImpulseJointSet::new();
    let mut multibody_set = MultibodyJointSet::new();
    let pad = bodies.insert(RigidBodyBuilder::fixed().translation(Vector::new(0.0, -0.5, 0.0)));
    colliders.insert_with_parent(ColliderBuilder::cuboid(10.0, 0.5, 10.0), pad, &mut bodies);
    let mut handles = Vec::with_capacity(parts);
    let mut below: Option<RigidBodyHandle> = None;
    for i in 0..parts {
        let h = bodies.insert(RigidBodyBuilder::dynamic().translation(Vector::new(
            0.0,
            0.5 + i as f64,
            0.0,
        )));
        colliders.insert_with_parent(
            ColliderBuilder::cuboid(0.5, 0.5, 0.5).density(100.0),
            h,
            &mut bodies,
        );
        if let Some(b) = below {
            let joint = FixedJointBuilder::new()
                .local_anchor1(Vector::new(0.0, 0.5, 0.0))
                .local_anchor2(Vector::new(0.0, -0.5, 0.0));
            if multibody {
                multibody_set.insert(b, h, joint, true);
            } else {
                joints.insert(b, h, joint, true);
            }
        }
        below = Some(h);
        handles.push(h);
    }
    World {
        bodies,
        colliders,
        joints,
        multibody: multibody_set,
        soft: SoftBodySet::new(),
        islands: IslandManager::new(),
        broad: BroadPhaseBvh::new(),
        narrow: NarrowPhase::new(),
        ccd: CCDSolver::new(),
        pipeline: PhysicsPipeline::new(),
        params: IntegrationParameters {
            dt: 1.0 / 60.0,
            ..Default::default()
        },
        handles,
    }
}

fn stretch(w: &World) -> f64 {
    let top = w.bodies[w.handles[PARTS - 1]].translation().y;
    let bottom = w.bodies[w.handles[0]].translation().y;
    top - bottom - (PARTS as f64 - 1.0)
}

fn go(multibody: bool) -> (Timing, u64, String) {
    let mut w = build(multibody);
    let mut tick = 0;
    let mut before_thrust = 0.0;
    let timing = time_steps(|| {
        if tick == TICKS / 3 {
            before_thrust = stretch(&w);
            // Engine start: a thrust 1.5 times the craft's weight on the bottom part.
            let weight = PARTS as f64 * 100.0 * 9.81;
            let bottom = w.handles[0];
            if let Some(b) = w.bodies.get_mut(bottom) {
                b.add_force(Vector::new(0.0, 1.5 * weight, 0.0), true);
            }
        }
        w.pipeline.step(
            Vector::new(0.0, -9.81, 0.0),
            &w.params,
            &mut w.islands,
            &mut w.broad,
            &mut w.narrow,
            &mut w.bodies,
            &mut w.colliders,
            &mut w.joints,
            &mut w.multibody,
            &mut w.soft,
            &mut w.ccd,
            &(),
            &(),
        );
        tick += 1;
    });
    let mut h = StateHasher::default();
    for handle in &w.handles {
        let t = w.bodies[*handle].translation();
        h.f64(t.x);
        h.f64(t.y);
        h.f64(t.z);
    }
    // How far the joints let the stack stretch (+) or sag (-): top minus
    // bottom should stay at exactly PARTS - 1 metres.
    (
        timing,
        h.finish(),
        format!(
            "{before_thrust:+.3} m standing, {:+.3} m under thrust",
            stretch(&w)
        ),
    )
}

pub fn run() -> (Timing, u64, String) {
    go(false)
}

pub fn run_multibody() -> (Timing, u64, String) {
    go(true)
}

/// Cross-platform check for rapier with `enhanced-determinism`: a 20-part
/// multibody tower with thrust, 300 ticks. CI runs this on all four OSes; a
/// different bit anywhere changes the hash.
pub fn small_scene_hash() -> u64 {
    let mut w = build_n(true, 20);
    for tick in 0..300 {
        if tick == 100 {
            let weight = 20.0 * 100.0 * 9.81;
            let bottom = w.handles[0];
            if let Some(b) = w.bodies.get_mut(bottom) {
                b.add_force(Vector::new(0.3 * weight, 1.5 * weight, 0.0), true);
            }
        }
        w.pipeline.step(
            Vector::new(0.0, -9.81, 0.0),
            &w.params,
            &mut w.islands,
            &mut w.broad,
            &mut w.narrow,
            &mut w.bodies,
            &mut w.colliders,
            &mut w.joints,
            &mut w.multibody,
            &mut w.soft,
            &mut w.ccd,
            &(),
            &(),
        );
    }
    let mut h = StateHasher::default();
    for handle in &w.handles {
        let b = &w.bodies[*handle];
        let t = b.translation();
        let r = b.rotation();
        for v in [t.x, t.y, t.z, r.x, r.y, r.z, r.w] {
            h.f64(v);
        }
    }
    h.finish()
}

#[cfg(test)]
mod tests {
    #[test]
    fn rapier_scene_is_identical_on_every_platform() {
        let h = super::small_scene_hash();
        assert_eq!(
            h,
            super::small_scene_hash(),
            "not even repeatable on one machine"
        );
        assert_eq!(h, PINNED, "hash {h:#018x}");
    }

    const PINNED: u64 = 0xcadf_9f68_9269_11f5;
}
