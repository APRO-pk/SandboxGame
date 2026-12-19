//! The same per-tick work in hecs and bevy_ecs: 500 part entities with a
//! mass, a height and a load, and one pass that sums the mass above each part.

use crate::{PARTS, Timing, time_steps};
use sandbox_core::hash::StateHasher;

#[derive(Clone, Copy, bevy_ecs::component::Component)]
struct Mass(f64);
#[derive(Clone, Copy, bevy_ecs::component::Component)]
struct Height(u32);
#[derive(Clone, Copy, bevy_ecs::component::Component)]
struct Load(f64);

fn finish(loads: &[f64]) -> u64 {
    let mut h = StateHasher::default();
    for l in loads {
        h.f64(*l);
    }
    h.finish()
}

pub fn run_hecs() -> (Timing, u64) {
    let mut world = hecs::World::new();
    for i in 0..PARTS {
        world.spawn((Mass(100.0), Height(i as u32), Load(0.0)));
    }
    let mut out = vec![0.0; PARTS];
    let t = time_steps(|| {
        // Sorted by height so the pass never depends on storage order.
        let mut rows: Vec<(u32, f64)> = world
            .query_mut::<(&Height, &Mass)>()
            .into_iter()
            .map(|(h, m)| (h.0, m.0))
            .collect();
        rows.sort_unstable_by_key(|r| r.0);
        let mut above = 0.0;
        for (h, m) in rows.iter().rev() {
            above += m;
            out[*h as usize] = above * 9.81;
        }
        for (h, l) in world.query_mut::<(&Height, &mut Load)>() {
            l.0 = out[h.0 as usize];
        }
    });
    (t, finish(&out))
}

pub fn run_bevy() -> (Timing, u64) {
    let mut world = bevy_ecs::world::World::new();
    for i in 0..PARTS {
        world.spawn((Mass(100.0), Height(i as u32), Load(0.0)));
    }
    let mut read = world.query::<(&Height, &Mass)>();
    let mut write = world.query::<(&Height, &mut Load)>();
    let mut out = vec![0.0; PARTS];
    let t = time_steps(|| {
        let mut rows: Vec<(u32, f64)> = read.iter(&world).map(|(h, m)| (h.0, m.0)).collect();
        rows.sort_unstable_by_key(|r| r.0);
        let mut above = 0.0;
        for (h, m) in rows.iter().rev() {
            above += m;
            out[*h as usize] = above * 9.81;
        }
        for (h, mut l) in write.iter_mut(&mut world) {
            l.0 = out[h.0 as usize];
        }
    });
    (t, finish(&out))
}
