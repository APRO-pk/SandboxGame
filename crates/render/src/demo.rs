//! The spike's demo world: a launch pad, a tower and the two-stage test rocket
//! built from parts, plus the planet for the space frames. The desktop app and
//! the HUD test frames draw the same scenes.

use crate::assembly::{BuildPlan, Craft, Part, PartPose, Placement};
use crate::world::{Camera, Object, Scene, Shape};
use sandbox_tokens::{Rgb, ramp};

/// Earth radius used by the core sim, m.
pub const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// What a rocket part looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartLook {
    pub name: &'static str,
    pub half_size: [f32; 3],
    pub material: &'static str,
    pub shade: usize,
}

/// The test rocket: parts in build order (parents first) and how each looks.
#[must_use]
pub fn rocket() -> (Craft, Vec<PartLook>) {
    let mut parts = Vec::new();
    let mut looks = Vec::new();
    let mut add = |parent: Option<usize>, t: [f32; 3], look: PartLook| {
        parts.push(Part {
            parent,
            local: Placement { translation: t },
            half_height: look.half_size[1],
        });
        looks.push(look);
        parts.len() - 1
    };
    let look = |name, half_size, material, shade| PartLook {
        name,
        half_size,
        material,
        shade,
    };
    let engine = add(
        None,
        [0.0, 1.5, 0.0],
        look("Stage 1 engine", [1.1, 1.5, 1.1], "steel", 2),
    );
    let tank1 = add(
        Some(engine),
        [0.0, 9.5, 0.0],
        look("Stage 1 tank", [1.6, 8.0, 1.6], "paint_white", 3),
    );
    for (i, (x, z)) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
        .into_iter()
        .enumerate()
    {
        let name = ["Fin A", "Fin B", "Fin C", "Fin D"][i];
        let half = if x == 0.0 {
            [0.08, 1.6, 0.9]
        } else {
            [0.9, 1.6, 0.08]
        };
        add(
            Some(tank1),
            [x * 2.4, -6.0, z * 2.4],
            look(name, half, "paint_accent", 2),
        );
    }
    let inter = add(
        Some(tank1),
        [0.0, 8.6, 0.0],
        look("Interstage", [1.6, 0.6, 1.6], "composite", 1),
    );
    let engine2 = add(
        Some(inter),
        [0.0, 1.4, 0.0],
        look("Stage 2 engine", [0.7, 0.8, 0.7], "steel", 3),
    );
    let tank2 = add(
        Some(engine2),
        [0.0, 4.3, 0.0],
        look("Stage 2 tank", [1.6, 3.5, 1.6], "paint_white", 3),
    );
    let fairing = add(
        Some(tank2),
        [0.0, 5.0, 0.0],
        look("Fairing", [1.6, 1.5, 1.6], "aluminium", 3),
    );
    add(
        Some(fairing),
        [0.0, 2.3, 0.0],
        look("Nose cone", [0.9, 0.8, 0.9], "paint_accent", 3),
    );
    (Craft { parts }, looks)
}

fn color(material: &str, shade: usize) -> Rgb {
    ramp(material)
        .and_then(|r| r.get(shade).copied())
        .unwrap_or(Rgb {
            r: 255,
            g: 0,
            b: 255,
        })
}

/// Which demo backdrop to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    Pad,
    Space,
}

impl Backdrop {
    #[must_use]
    pub fn from_scene_name(name: &str) -> Self {
        if name.starts_with("space") {
            Backdrop::Space
        } else {
            Backdrop::Pad
        }
    }
}

/// How shiny each structural material looks: bare metal catches the sun,
/// paint and composite do not.
#[must_use]
pub fn shine(material: &str) -> f32 {
    match material {
        "steel" | "titanium" => 0.6,
        "aluminium" => 0.45,
        "composite" => 0.15,
        _ => 0.05,
    }
}

/// The demo scene mid-build: `build_t` is the normalised build clock (1 or
/// more for a finished craft); `rocket_lift_m` moves the rocket up.
/// Object `i < parts` is rocket part `i`, so a pick index is a part index.
#[must_use]
pub fn scene(
    backdrop: Backdrop,
    camera: Camera,
    sun_elevation_deg: f64,
    build_t: f32,
    rocket_lift_m: f64,
) -> Scene {
    let (craft, _) = rocket();
    let plan = BuildPlan::new(&craft);
    let extras = Extras {
        scaffolding: plan.scaffolding_visible(build_t, false),
        dust: plan.dust_at(build_t),
    };
    from_poses(
        backdrop,
        camera,
        sun_elevation_deg,
        plan.pose_at(build_t),
        rocket_lift_m,
        &extras,
    )
}

/// The same scene with the craft loaded normally, with no build animation.
/// The last frame of the build must match this exactly (the phase 2 gate).
#[must_use]
pub fn loaded_scene(
    backdrop: Backdrop,
    camera: Camera,
    sun_elevation_deg: f64,
    rocket_lift_m: f64,
) -> Scene {
    let (craft, _) = rocket();
    let poses = craft
        .loaded_positions()
        .into_iter()
        .map(PartPose::Seated)
        .collect();
    from_poses(
        backdrop,
        camera,
        sun_elevation_deg,
        poses,
        rocket_lift_m,
        &Extras {
            scaffolding: false,
            dust: Vec::new(),
        },
    )
}

/// Build-only things around the craft.
struct Extras {
    scaffolding: bool,
    dust: Vec<crate::assembly::Puff>,
}

fn from_poses(
    backdrop: Backdrop,
    camera: Camera,
    sun_elevation_deg: f64,
    poses: Vec<PartPose>,
    rocket_lift_m: f64,
    extras: &Extras,
) -> Scene {
    let (_, looks) = rocket();
    let mut objects = Vec::new();
    for (pose, look) in poses.into_iter().zip(&looks) {
        let (pos, visible) = match pose {
            PartPose::Hidden => ([0.0; 3], false),
            PartPose::Moving(p) | PartPose::Seated(p) => (p, true),
        };
        objects.push(Object {
            shape: Shape::Box,
            center: [
                f64::from(pos[0]),
                f64::from(pos[1]) + rocket_lift_m,
                f64::from(pos[2]),
            ],
            // A hidden part keeps its slot (so indices match parts) but has no size.
            half_size: if visible {
                look.half_size.map(f64::from)
            } else {
                [0.0; 3]
            },
            color: if visible {
                color(look.material, look.shade)
            } else {
                Rgb { r: 0, g: 0, b: 0 }
            },
            pickable: visible,
            shine: shine(look.material),
            casts_shadow: visible,
        });
    }
    let prop =
        |center: [f64; 3], half_size: [f64; 3], c: Rgb, shine: f32, casts_shadow: bool| Object {
            shape: Shape::Box,
            center,
            half_size,
            color: c,
            pickable: false,
            shine,
            casts_shadow,
        };
    if extras.scaffolding {
        // Four thin poles and three rings of rails around the rocket.
        for (x, z) in [(3.2, 3.2), (-3.2, 3.2), (3.2, -3.2), (-3.2, -3.2)] {
            objects.push(prop(
                [x, 17.0, z],
                [0.12, 17.0, 0.12],
                color("steel", 3),
                0.3,
                true,
            ));
        }
        for k in 0..3 {
            let y = 8.0 + f64::from(k) * 10.0;
            for (c, h) in [
                ([0.0, y, 3.2], [3.2, 0.08, 0.08]),
                ([0.0, y, -3.2], [3.2, 0.08, 0.08]),
                ([3.2, y, 0.0], [0.08, 0.08, 3.2]),
                ([-3.2, y, 0.0], [0.08, 0.08, 3.2]),
            ] {
                objects.push(prop(c, h, color("steel", 3), 0.3, true));
            }
        }
    }
    for puff in &extras.dust {
        // A puff grows and drops away as it ages; it casts no shadow.
        let r = 0.4 + 1.2 * f64::from(puff.age);
        let y = f64::from(puff.at[1]) - 0.5 * f64::from(puff.age) + rocket_lift_m;
        objects.push(Object {
            shape: Shape::Sphere,
            center: [f64::from(puff.at[0]), y, f64::from(puff.at[2])],
            half_size: [r, r * 0.5, r],
            color: color("sand_coast", 3),
            pickable: false,
            shine: 0.0,
            casts_shadow: false,
        });
    }
    match backdrop {
        Backdrop::Pad => {
            objects.push(prop(
                [0.0, -1.0, 0.0],
                [3000.0, 1.0, 3000.0],
                color("sand_coast", 2),
                0.0,
                false,
            ));
            objects.push(prop(
                [0.0, 0.25, 0.0],
                [14.0, 0.25, 14.0],
                color("ground_pad", 3),
                0.05,
                true,
            ));
            objects.push(prop(
                [-7.0, 25.0, 0.0],
                [1.5, 25.0, 1.5],
                color("steel", 1),
                0.4,
                true,
            ));
            for k in 0..5 {
                let y = 8.0 + f64::from(k) * 9.0;
                objects.push(prop(
                    [-4.2, y, 0.0],
                    [2.6, 0.25, 0.4],
                    color("steel", 2),
                    0.4,
                    true,
                ));
            }
        }
        Backdrop::Space => objects.push(Object {
            shape: Shape::Sphere,
            center: [0.0, -EARTH_RADIUS_M, 0.0],
            half_size: [EARTH_RADIUS_M; 3],
            color: Rgb {
                r: 46,
                g: 92,
                b: 150,
            },
            pickable: false,
            shine: 0.1,
            casts_shadow: false,
        }),
    }
    Scene {
        camera,
        sun_elevation_deg,
        objects,
        altitude_m: camera.position[1].max(0.0),
        shadow_focus: [0.0, 14.0 + rocket_lift_m, 0.0],
        shadow_radius_m: 40.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_has_a_look_and_a_real_material() {
        let (craft, looks) = rocket();
        assert_eq!(craft.parts.len(), looks.len());
        for l in &looks {
            assert!(
                ramp(l.material).is_some_and(|r| l.shade < r.len()),
                "{}",
                l.name
            );
        }
    }

    #[test]
    fn pick_index_is_part_index() {
        let cam = Camera {
            position: [12.0, 20.0, 14.0],
            look_at: [0.0, 22.0, 0.0],
            fov_deg: 45.0,
        };
        let s = scene(Backdrop::Pad, cam, 70.0, 1e6, 0.0);
        let (craft, looks) = rocket();
        let tank = looks.iter().position(|l| l.name == "Stage 1 tank").unwrap();
        let p = craft.loaded_positions()[tank];
        // Aim at the tank's side facing the camera, below the parts above it.
        let px = cam
            .project(
                (1280, 720),
                [
                    f64::from(p[0]) + 1.0,
                    f64::from(p[1]),
                    f64::from(p[2]) + 1.0,
                ],
            )
            .unwrap();
        assert_eq!(s.pick((1280, 720), px), Some(tank));
    }

    #[test]
    fn the_finished_build_is_the_loaded_scene() {
        let cam = Camera {
            position: [42.0, 9.0, 55.0],
            look_at: [0.0, 12.0, 0.0],
            fov_deg: 50.0,
        };
        assert_eq!(
            scene(Backdrop::Pad, cam, 70.0, 1.0, 0.0),
            loaded_scene(Backdrop::Pad, cam, 70.0, 0.0)
        );
        // Mid-build there is scaffolding, so the scenes differ.
        assert_ne!(
            scene(Backdrop::Pad, cam, 70.0, 0.5, 0.0),
            loaded_scene(Backdrop::Pad, cam, 70.0, 0.0)
        );
    }

    #[test]
    fn unbuilt_parts_cannot_be_picked() {
        let cam = Camera {
            position: [42.0, 9.0, 55.0],
            look_at: [0.0, 12.0, 0.0],
            fov_deg: 50.0,
        };
        let s = scene(Backdrop::Pad, cam, 70.0, 0.0, 0.0);
        let (craft, _) = rocket();
        assert!(
            s.objects[..craft.parts.len()]
                .iter()
                .skip(1)
                .all(|o| !o.pickable)
        );
    }
}
