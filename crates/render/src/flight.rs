//! Scenes for flying: the craft from its parts, its engine plumes, the pad
//! and the planet, force arrows, and the map view with orbit lines.
//!
//! The renderer never reads the simulation crates. The shell copies what
//! it needs into [`PartView`] and [`FlightView`], so nothing drawn here can
//! change a flight.
//!
//! World frame: the simulation's planet-centred frame moved down by one
//! Earth radius, so the pad is at the origin with y up, as in the build
//! scenes. Flights happen in the x-y plane.

use crate::assembly::{BuildPlan, Craft, Part, PartPose, Placement};
use crate::world::{AXIS_X, AXIS_Y, Camera, Object, Scene, Shape};
use sandbox_tokens::{Rgb, ramp, tokens};

/// Earth's mean radius, m (the simulation's value).
pub const EARTH_RADIUS_M: f64 = 6_371_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    Engine,
    Tank,
    Decoupler,
    Fin,
    NoseCone,
    Payload,
}

/// One part as the renderer draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct PartView {
    pub kind: PartKind,
    /// The part it is attached to, listed before it.
    pub parent: Option<usize>,
    pub material: String,
    /// The propellant pair an engine burns, for its plume colour.
    pub propellant: Option<String>,
    /// Centre in the craft frame (y along the axis), m.
    pub position_m: [f64; 3],
    /// A fin's span; an engine's exit radius.
    pub radius_m: f64,
    /// A fin's root chord.
    pub length_m: f64,
}

/// A craft's pose: where its centre of mass is and which way it points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Centre of mass, planet-centred simulation frame, m.
    pub position_m: [f64; 2],
    /// The craft's axis, radians from +x.
    pub angle_rad: f64,
    /// Centre of mass along the craft axis, m.
    pub com_y_m: f64,
}

/// Forces to draw from the centre of mass, N, in the flight plane.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Arrows {
    pub thrust: [f64; 2],
    pub drag: [f64; 2],
    pub weight: [f64; 2],
    pub side: [f64; 2],
}

/// A piece that came off, drawn with the same parts.
#[derive(Clone, Debug, PartialEq)]
pub struct PieceView {
    pub parts: Vec<usize>,
    pub pose: Pose,
}

/// Everything a flight frame shows.
#[derive(Clone, Debug, PartialEq)]
pub struct FlightView<'a> {
    pub parts: &'a [PartView],
    pub attached: &'a [bool],
    /// Engines burning this frame.
    pub burning: &'a [bool],
    pub pose: Pose,
    pub throttle: f64,
    /// Air pressure outside as a share of sea level, 0 in space: plumes
    /// spread as it falls.
    pub ambient: f64,
    pub pieces: &'a [PieceView],
    /// The part that broke, drawn in the warning colour.
    pub broken: Option<usize>,
    pub selected: Option<usize>,
    pub arrows: Option<Arrows>,
    /// Stress or heat per part, 0 to 1 and over (1 is the limit): parts are
    /// coloured from cool blue-green through yellow to the critical colour.
    pub overlay: Option<&'a [f64]>,
    /// The build clock, 0 to 1, while the craft assembles on the pad.
    /// `Some(1.0)` draws exactly what `None` draws.
    pub building: Option<f32>,
}

/// How far above its seat each part is at build clock `t`, along the
/// craft's axis, m; `None` for parts not there yet. Parts arrive in the
/// order that holds them up: a part comes once its parent is seated.
#[must_use]
pub fn build_offsets(parts: &[PartView], t: f32) -> Vec<Option<f64>> {
    let craft = build_craft(parts);
    let plan = BuildPlan::new(&craft);
    let seats = craft.loaded_positions();
    plan.pose_at(t)
        .into_iter()
        .zip(seats)
        .map(|(pose, seat)| match pose {
            PartPose::Hidden => None,
            PartPose::Moving(at) => Some(f64::from(at[1] - seat[1])),
            PartPose::Seated(_) => Some(0.0),
        })
        .collect()
}

/// The parts as an attachment tree for the build clock.
fn build_craft(parts: &[PartView]) -> Craft {
    #[allow(clippy::cast_possible_truncation)]
    let f = |v: [f64; 3]| v.map(|x| x as f32);
    Craft {
        parts: parts
            .iter()
            .map(|p| {
                let here = f(p.position_m);
                let base = p
                    .parent
                    .and_then(|i| parts.get(i))
                    .map_or([0.0; 3], |q| f(q.position_m));
                Part {
                    parent: p.parent,
                    local: Placement {
                        translation: [here[0] - base[0], here[1] - base[1], here[2] - base[2]],
                    },
                    #[allow(clippy::cast_possible_truncation)]
                    half_height: (p.length_m * 0.5) as f32,
                }
            })
            .collect(),
    }
}

/// Scaffolding and dust while the craft assembles.
fn build_extras(v: &FlightView<'_>, t: f32, out: &mut Vec<Object>) {
    if !(t > 0.0 && t < 1.0) {
        return;
    }
    let top = v
        .parts
        .iter()
        .map(|p| p.position_m[1] + p.length_m * 0.5)
        .fold(0.0, f64::max);
    let base = place(&v.pose, [0.0, 0.0, 0.0]);
    for (x, z) in [(-4.0, -4.0), (4.0, -4.0), (-4.0, 4.0), (4.0, 4.0)] {
        out.push(Object {
            shape: Shape::Box,
            center: [base[0] + x, base[1] + top * 0.5 + 1.0, z],
            half_size: [0.15, top * 0.5 + 1.0, 0.15],
            color: shade("steel", 2),
            pickable: false,
            shine: 0.4,
            casts_shadow: true,
            right: AXIS_X,
            up: AXIS_Y,
        });
    }
    // The same plan as the build, so puffs land with their parts.
    let plan = BuildPlan::new(&build_craft(v.parts));
    for puff in plan.dust_at(t) {
        let r = 1.0 + 2.5 * f64::from(puff.age);
        let at = place(&v.pose, puff.at.map(f64::from));
        out.push(Object {
            shape: Shape::Sphere,
            center: at,
            half_size: [r, r * 0.5, r],
            color: shade("sand_coast", 1),
            pickable: false,
            shine: 0.0,
            casts_shadow: false,
            right: AXIS_X,
            up: AXIS_Y,
        });
    }
}

fn hex(s: &str) -> Rgb {
    Rgb::parse(s).unwrap_or(Rgb {
        r: 255,
        g: 0,
        b: 255,
    })
}

fn shade(name: &str, i: usize) -> Rgb {
    ramp(name).and_then(|r| r.get(i).copied()).unwrap_or(Rgb {
        r: 255,
        g: 0,
        b: 255,
    })
}

fn accent(name: &str) -> Rgb {
    tokens().accents.get(name).map_or(hex(""), |h| hex(h))
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn len(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// Simulation frame to world frame.
#[must_use]
pub fn to_world(p: [f64; 2]) -> [f64; 3] {
    [p[0], p[1] - EARTH_RADIUS_M, 0.0]
}

/// The craft's axis and its sideways axis in the world.
fn axes(angle: f64) -> ([f64; 3], [f64; 3]) {
    let (s, c) = angle.sin_cos();
    ([c, s, 0.0], [s, -c, 0.0])
}

/// World position of a point given in the craft frame.
fn place(pose: &Pose, local: [f64; 3]) -> [f64; 3] {
    let (d, r) = axes(pose.angle_rad);
    let origin = to_world(pose.position_m);
    add(
        origin,
        add(
            add(scale(d, local[1] - pose.com_y_m), scale(r, local[0])),
            [0.0, 0.0, local[2]],
        ),
    )
}

/// The overlay ramp: bluish green at no load, yellow at half, orange at
/// 0.8 and the critical colour at the limit.
#[must_use]
pub fn overlay_color(v: f64) -> Rgb {
    let stops = [
        (0.0, accent("bluish_green")),
        (0.5, accent("yellow")),
        (0.8, accent("orange")),
        (1.0, hex(&tokens().status["critical"])),
    ];
    let v = if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        1.0
    };
    for w in stops.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if v <= b {
            let t = ((v - a) / (b - a)) as f32;
            let mix = |x: u8, y: u8| {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let m = (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
                m
            };
            return Rgb {
                r: mix(ca.r, cb.r),
                g: mix(ca.g, cb.g),
                b: mix(ca.b, cb.b),
            };
        }
    }
    stops[3].1
}

fn part_color(p: &PartView) -> Rgb {
    match p.kind {
        PartKind::Tank => shade("paint_white", 3),
        PartKind::Payload => shade(&p.material, 2),
        PartKind::NoseCone => shade("paint_accent", 3),
        PartKind::Decoupler => shade("steel", 1),
        PartKind::Engine => shade(&p.material, 2),
        PartKind::Fin => shade("paint_accent", 2),
    }
}

fn shine(material: &str) -> f32 {
    crate::demo::shine(material)
}

/// One part as an object at `pose`; `visible` false keeps its slot empty.
fn part_object(p: &PartView, pose: &Pose, visible: bool, color: Rgb) -> Object {
    let (d, r) = axes(pose.angle_rad);
    let center = place(pose, p.position_m);
    let (shape, half, right) = match p.kind {
        PartKind::Tank | PartKind::Payload | PartKind::Decoupler => (
            Shape::Cylinder,
            [p.radius_m, p.length_m * 0.5, p.radius_m],
            r,
        ),
        PartKind::NoseCone => (Shape::Cone, [p.radius_m, p.length_m * 0.5, p.radius_m], r),
        PartKind::Engine => (Shape::Bell, [p.radius_m, p.length_m * 0.5, p.radius_m], r),
        PartKind::Fin => {
            // Flat, pointing out from the axis.
            let [x, _, z] = p.position_m;
            let out = (x * x + z * z).sqrt().max(1e-9);
            let outward = add(scale(r, x / out), [0.0, 0.0, z / out]);
            (
                Shape::Box,
                [p.radius_m * 0.5, p.length_m * 0.5, 0.06],
                outward,
            )
        }
    };
    Object {
        shape,
        center,
        half_size: if visible { half } else { [0.0; 3] },
        color,
        pickable: visible,
        shine: shine(&p.material),
        casts_shadow: visible,
        right,
        up: d,
    }
}

/// The plume under a burning engine: longer with throttle, wider and
/// longer as the air thins.
fn plume(p: &PartView, pose: &Pose, throttle: f64, ambient: f64) -> Object {
    let (d, r) = axes(pose.angle_rad);
    let vac = (1.0 - ambient).clamp(0.0, 1.0);
    let length = p.length_m * (1.5 + 3.0 * throttle) * (1.0 + 2.0 * vac);
    let radius = p.radius_m * (0.8 + 1.6 * vac);
    let exit = p.position_m[1] - p.length_m * 0.5;
    let at = [p.position_m[0], exit - length * 0.5, p.position_m[2]];
    let ramp_name = match p.propellant.as_deref() {
        Some("lox_lh2") => "plume_hydrolox",
        Some("lox_methane") => "plume_methalox",
        _ => "plume_kerolox",
    };
    Object {
        shape: Shape::Cone,
        center: place(pose, at),
        half_size: [radius, length * 0.5, radius],
        color: shade(ramp_name, 3),
        pickable: false,
        shine: -1.0,
        casts_shadow: false,
        right: r,
        // Point down, away from the engine.
        up: scale(d, -1.0),
    }
}

/// An arrow from `from` along `v` (world), `length` long.
fn arrow(out: &mut Vec<Object>, from: [f64; 3], v: [f64; 3], length: f64, color: Rgb) {
    let l = len(v);
    if l < 1e-9 || length < 0.05 {
        return;
    }
    let dir = scale(v, 1.0 / l);
    let side = {
        let c = [dir[1], -dir[0], 0.0];
        if len(c) < 1e-6 {
            AXIS_X
        } else {
            scale(c, 1.0 / len(c))
        }
    };
    let w = (length * 0.012).max(0.05);
    let shaft = length * 0.8;
    let glow = |shape, center, half_size| Object {
        shape,
        center,
        half_size,
        color,
        pickable: false,
        shine: -1.0,
        casts_shadow: false,
        right: side,
        up: dir,
    };
    out.push(glow(
        Shape::Cylinder,
        add(from, scale(dir, shaft * 0.5)),
        [w, shaft * 0.5, w],
    ));
    out.push(glow(
        Shape::Cone,
        add(from, scale(dir, shaft + length * 0.1)),
        [w * 2.5, length * 0.1, w * 2.5],
    ));
}

/// The pad, the planet and the light, shared by flight scenes.
fn ground(objects: &mut Vec<Object>, camera_altitude_m: f64) {
    // Sand near the ground, fading to the ocean-blue planet from orbit.
    let t = ((camera_altitude_m - 20_000.0) / 60_000.0).clamp(0.0, 1.0);
    let sand = shade("sand_coast", 2).to_linear();
    let sea = Rgb {
        r: 46,
        g: 92,
        b: 150,
    }
    .to_linear();
    let mix = |a: f32, b: f32| a + (b - a) * t as f32;
    let lin = [
        mix(sand[0], sea[0]),
        mix(sand[1], sea[1]),
        mix(sand[2], sea[2]),
    ];
    let back = |c: f32| {
        let s = if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (s * 255.0).round().clamp(0.0, 255.0) as u8
    };
    objects.push(Object {
        shape: Shape::Planet,
        center: [0.0, -EARTH_RADIUS_M, 0.0],
        half_size: [EARTH_RADIUS_M; 3],
        color: Rgb {
            r: back(lin[0]),
            g: back(lin[1]),
            b: back(lin[2]),
        },
        pickable: false,
        shine: 0.05,
        casts_shadow: false,
        right: AXIS_X,
        up: AXIS_Y,
    });
    let prop = |center, half_size, color, shine| Object {
        shape: Shape::Box,
        center,
        half_size,
        color,
        pickable: false,
        shine,
        casts_shadow: true,
        right: AXIS_X,
        up: AXIS_Y,
    };
    objects.push(prop(
        [0.0, 0.25, 0.0],
        [14.0, 0.25, 14.0],
        shade("ground_pad", 3),
        0.05,
    ));
    objects.push(prop(
        [-9.0, 30.0, 0.0],
        [1.5, 30.0, 1.5],
        shade("steel", 1),
        0.4,
    ));
}

/// Objects for a flight. Object `i` for `i < parts.len()` is part `i` of
/// the craft (empty when it has come off), so a pick index or an anchor
/// index is a part index.
#[must_use]
pub fn flight_objects(v: &FlightView<'_>, camera_altitude_m: f64) -> Vec<Object> {
    let mut objects = Vec::with_capacity(v.parts.len() * 2 + 16);
    let offsets = v.building.map(|t| build_offsets(v.parts, t));
    for (i, p) in v.parts.iter().enumerate() {
        let mut on = v.attached.get(i).copied().unwrap_or(false);
        let mut p = p;
        let raised;
        if let Some(o) = &offsets {
            match o.get(i).copied().flatten() {
                None => on = false,
                Some(dy) if dy != 0.0 => {
                    let mut q = p.clone();
                    q.position_m[1] += dy;
                    raised = q;
                    p = &raised;
                }
                Some(_) => {}
            }
        }
        let color = if v.broken == Some(i) {
            hex(&tokens().status["critical"])
        } else if v.selected == Some(i) {
            accent("yellow")
        } else if let Some(o) = v.overlay {
            overlay_color(o.get(i).copied().unwrap_or(0.0))
        } else {
            part_color(p)
        };
        objects.push(part_object(p, &v.pose, on, color));
    }
    for piece in v.pieces {
        for &i in &piece.parts {
            if let Some(p) = v.parts.get(i) {
                objects.push(part_object(p, &piece.pose, true, part_color(p)));
            }
        }
    }
    if let Some(t) = v.building {
        build_extras(v, t, &mut objects);
    }
    if v.throttle > 0.0 {
        for (i, p) in v.parts.iter().enumerate() {
            if p.kind == PartKind::Engine
                && v.burning.get(i).copied().unwrap_or(false)
                && v.attached.get(i).copied().unwrap_or(false)
            {
                objects.push(plume(p, &v.pose, v.throttle, v.ambient));
            }
        }
    }
    if let Some(a) = v.arrows {
        let size = craft_length(v);
        let from = to_world(v.pose.position_m);
        let biggest = [a.thrust, a.drag, a.weight, a.side]
            .iter()
            .map(|f| f[0].hypot(f[1]))
            .fold(1.0, f64::max);
        for (f, c) in [
            (a.thrust, accent("orange")),
            (a.drag, accent("sky_blue")),
            (a.weight, accent("yellow")),
            (a.side, accent("reddish_purple")),
        ] {
            let m = f[0].hypot(f[1]);
            // Square-root scale: small forces stay visible next to thrust.
            let l = size * 0.9 * (m / biggest).sqrt();
            arrow(&mut objects, from, [f[0], f[1], 0.0], l, c);
        }
    }
    ground(&mut objects, camera_altitude_m);
    objects
}

/// Length of the attached craft along its axis, m.
fn craft_length(v: &FlightView<'_>) -> f64 {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for (p, a) in v.parts.iter().zip(v.attached) {
        if *a && p.kind != PartKind::Fin {
            lo = lo.min(p.position_m[1] - p.length_m * 0.5);
            hi = hi.max(p.position_m[1] + p.length_m * 0.5);
        }
    }
    if hi > lo { hi - lo } else { 10.0 }
}

/// The chase camera: `yaw` and `pitch` (degrees) round the craft, measured
/// from the local horizon, `distance` m away.
#[must_use]
pub fn chase_camera(pose: &Pose, yaw_deg: f64, pitch_deg: f64, distance_m: f64) -> Camera {
    let target = to_world(pose.position_m);
    let r = pose.position_m[0].hypot(pose.position_m[1]).max(1.0);
    let up = [pose.position_m[0] / r, pose.position_m[1] / r, 0.0];
    let east = [up[1], -up[0], 0.0];
    let north = [0.0, 0.0, 1.0];
    let (y, p) = (yaw_deg.to_radians(), pitch_deg.to_radians());
    let offset = add(
        add(
            scale(east, p.cos() * y.sin()),
            scale(north, p.cos() * y.cos()),
        ),
        scale(up, p.sin()),
    );
    Camera {
        position: add(target, scale(offset, distance_m)),
        look_at: target,
        fov_deg: 50.0,
        up,
    }
}

/// A flight frame.
#[must_use]
pub fn flight_scene(v: &FlightView<'_>, camera: Camera, sun_elevation_deg: f64) -> Scene {
    let cam_alt = len(add(camera.position, [0.0, EARTH_RADIUS_M, 0.0])) - EARTH_RADIUS_M;
    let objects = flight_objects(v, cam_alt);
    let focus = to_world(v.pose.position_m);
    Scene {
        camera,
        sun_elevation_deg,
        objects,
        altitude_m: cam_alt,
        shadow_focus: focus,
        shadow_radius_m: craft_length(v).max(20.0) * 1.5,
    }
}

/// A line on the map: points in the simulation frame and a colour.
#[derive(Clone, Debug, PartialEq)]
pub struct MapLine {
    pub points: Vec<[f64; 2]>,
    pub color: Rgb,
}

/// A marker on the map (the craft, a high or low point, a planned burn).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapMark {
    pub at: [f64; 2],
    pub color: Rgb,
    /// Size as a share of the view's width.
    pub size: f64,
}

/// The map is drawn in kilometres: at metre scale the planet seen from
/// 20,000 km away loses so much float precision that it speckles.
pub const MAP_SCALE: f64 = 1e-3;

/// The map: the planet seen from above the flight plane, the orbits as
/// lines and markers. Objects `0..marks.len()` are the marks, so an
/// anchor index is a mark index (for labels in the HUD).
#[must_use]
pub fn map_scene(lines: &[MapLine], marks: &[MapMark], reach_m: f64, zoom: f64) -> Scene {
    let k = MAP_SCALE;
    let planet = EARTH_RADIUS_M * k;
    let at = |p: [f64; 2]| [p[0] * k, p[1] * k, 0.0];
    let distance = (reach_m.max(EARTH_RADIUS_M) * k * 3.3 / zoom.max(0.1)).max(planet * 1.2);
    let camera = Camera {
        position: [0.0, 0.0, distance],
        look_at: [0.0, 0.0, 0.0],
        fov_deg: 40.0,
        up: AXIS_Y,
    };
    let width = distance * 0.73;
    let mut objects = Vec::new();
    for m in marks {
        let r = width * m.size;
        objects.push(Object {
            shape: Shape::Sphere,
            center: add(at(m.at), [0.0, 0.0, r]),
            half_size: [r; 3],
            color: m.color,
            pickable: false,
            shine: -1.0,
            casts_shadow: false,
            right: AXIS_X,
            up: AXIS_Y,
        });
    }
    let w = width / 300.0;
    for line in lines {
        for pair in line.points.windows(2) {
            let (a, b) = (at(pair[0]), at(pair[1]));
            let d = [b[0] - a[0], b[1] - a[1], 0.0];
            let l = len(d);
            if l < 1e-3 {
                continue;
            }
            let up = scale(d, 1.0 / l);
            objects.push(Object {
                shape: Shape::Cylinder,
                center: add(scale(add(a, b), 0.5), [0.0, 0.0, w]),
                half_size: [w, l * 0.5, w],
                color: line.color,
                pickable: false,
                shine: -1.0,
                casts_shadow: false,
                right: [up[1], -up[0], 0.0],
                up,
            });
        }
    }
    objects.push(Object {
        shape: Shape::Planet,
        center: [0.0; 3],
        half_size: [planet; 3],
        color: Rgb {
            r: 46,
            g: 92,
            b: 150,
        },
        pickable: false,
        shine: 0.1,
        casts_shadow: false,
        right: AXIS_X,
        up: AXIS_Y,
    });
    Scene {
        camera,
        sun_elevation_deg: 40.0,
        objects,
        // Far above the air: the sky is black.
        altitude_m: 1e9,
        shadow_focus: [0.0, 0.0, distance * 4.0],
        shadow_radius_m: 1.0,
    }
}

/// The map's colours: the orbit now, a planned one, the craft, the high and
/// low points.
#[must_use]
pub fn map_colors() -> (Rgb, Rgb, Rgb, Rgb, Rgb) {
    (
        accent("sky_blue"),
        accent("yellow"),
        hex("#FFFFFF"),
        accent("orange"),
        accent("bluish_green"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stack() -> Vec<PartView> {
        let part = |kind, y: f64, r: f64, l: f64| PartView {
            kind,
            parent: None,
            material: "aluminium".into(),
            propellant: Some("lox_kerosene".into()),
            position_m: [0.0, y, 0.0],
            radius_m: r,
            length_m: l,
        };
        vec![
            part(PartKind::Engine, 1.0, 0.6, 2.0),
            part(PartKind::Tank, 6.0, 1.25, 8.0),
            part(PartKind::NoseCone, 11.5, 1.25, 3.0),
        ]
    }

    #[test]
    fn part_objects_come_first_and_stand_on_the_pad() {
        let parts = stack();
        let attached = [true; 3];
        let burning = [true, false, false];
        let pose = Pose {
            position_m: [0.0, EARTH_RADIUS_M + 6.0],
            angle_rad: core::f64::consts::FRAC_PI_2,
            com_y_m: 6.0,
        };
        let v = FlightView {
            parts: &parts,
            attached: &attached,
            burning: &burning,
            pose,
            throttle: 1.0,
            ambient: 1.0,
            pieces: &[],
            broken: None,
            selected: None,
            arrows: None,
            overlay: None,
            building: None,
        };
        let o = flight_objects(&v, 10.0);
        assert_eq!(o[0].shape, Shape::Bell);
        assert!((o[0].center[1] - 1.0).abs() < 1e-6, "{:?}", o[0].center);
        assert!((o[2].center[1] - 11.5).abs() < 1e-6);
        // A plume hangs under the engine and glows.
        let flame = o.iter().find(|x| x.shine < 0.0).expect("plume");
        assert!(flame.center[1] < 0.0 && flame.up[1] < -0.99);
    }

    fn chain() -> Vec<PartView> {
        let mut p = stack();
        p[1].parent = Some(0);
        p[2].parent = Some(1);
        p
    }

    #[test]
    fn the_build_ends_on_the_loaded_craft() {
        let parts = chain();
        let pose = Pose {
            position_m: [0.0, EARTH_RADIUS_M + 6.0],
            angle_rad: core::f64::consts::FRAC_PI_2,
            com_y_m: 6.0,
        };
        let view = |building| FlightView {
            parts: &parts,
            attached: &[true; 3],
            burning: &[false; 3],
            pose,
            throttle: 0.0,
            ambient: 1.0,
            pieces: &[],
            broken: None,
            selected: None,
            arrows: None,
            overlay: None,
            building,
        };
        assert_eq!(
            flight_objects(&view(Some(1.0)), 10.0),
            flight_objects(&view(None), 10.0)
        );
        // At the start nothing is there; half way the engine is seated and
        // the nose has not come yet.
        let o = build_offsets(&parts, 0.0);
        assert!(o.iter().all(|x| x.is_none() || x.is_some_and(|d| d > 0.0)));
        let o = build_offsets(&parts, 0.5);
        assert_eq!(o[0], Some(0.0));
        assert_eq!(o[2], None);
    }

    #[test]
    fn a_tilted_craft_tilts_its_parts() {
        let parts = stack();
        let pose = Pose {
            position_m: [0.0, EARTH_RADIUS_M + 1_000.0],
            angle_rad: 0.0,
            com_y_m: 6.0,
        };
        let v = FlightView {
            parts: &parts,
            attached: &[true; 3],
            burning: &[false; 3],
            pose,
            throttle: 0.0,
            ambient: 1.0,
            pieces: &[],
            broken: None,
            selected: None,
            arrows: None,
            overlay: None,
            building: None,
        };
        let o = flight_objects(&v, 1_000.0);
        // Pointing along +x: the nose is 5.5 m east of the centre of mass.
        assert!((o[2].center[0] - 5.5).abs() < 1e-6);
        assert!((o[2].up[0] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn the_chase_camera_keeps_the_local_vertical_up() {
        let pose = Pose {
            position_m: [EARTH_RADIUS_M, 0.0],
            angle_rad: 0.0,
            com_y_m: 0.0,
        };
        let c = chase_camera(&pose, 30.0, 10.0, 80.0);
        assert!((c.up[0] - 1.0).abs() < 1e-9);
        let d = len([
            c.position[0] - c.look_at[0],
            c.position[1] - c.look_at[1],
            c.position[2] - c.look_at[2],
        ]);
        assert!((d - 80.0).abs() < 1e-6);
    }
}
