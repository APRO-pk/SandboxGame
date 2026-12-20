//! Renders the phase 3 scenes offscreen with the same bridge the app uses,
//! for checking the look without a window:
//! `cargo run -p sandbox-desktop --example flight_frames -- out_dir`.
//!
//! Frames: the template half built and finished on the pad, lift-off, the
//! climb with force arrows, staging, the craft in orbit, the map with a
//! planned burn, and a craft breaking up in a hard turn.

use sandbox_chem::Tables;
use sandbox_core::flight::{Flight, Status};
use sandbox_core::rocket::Input;
use sandbox_desktop_lib::game::{self, Design};
use sandbox_render::flight::{self as scenes, FlightView, chase_camera};
use sandbox_render::{gpu, world};
use sandbox_sim::{Pilot, Session};

const SIZE: (u32, u32) = (1280, 720);

fn view<'a>(
    d: &'a Design,
    f: &'a Flight,
    burning: &'a [bool],
    pieces: &'a [scenes::PieceView],
    arrows: bool,
) -> FlightView<'a> {
    FlightView {
        parts: &d.parts,
        attached: &f.attached,
        burning,
        pose: game::pose(f),
        throttle: f.readout.throttle,
        ambient: game::ambient(f),
        pieces,
        broken: f.failure.map(|x| x.body),
        selected: None,
        arrows: arrows.then(|| game::arrows(f)),
        overlay: None,
        building: None,
    }
}

fn flight_scene(
    d: &Design,
    f: &Flight,
    yaw: f64,
    pitch: f64,
    dist: f64,
    arrows: bool,
) -> world::Scene {
    let burning: Vec<bool> = f
        .lit
        .iter()
        .zip(&f.attached)
        .map(|(l, a)| *l && *a && f.can_thrust())
        .collect();
    let pieces = game::pieces(f);
    let v = view(d, f, &burning, &pieces, arrows);
    let cam = chase_camera(&v.pose, yaw, pitch, dist);
    scenes::flight_scene(&v, cam, 55.0)
}

fn save(
    renderer: &mut world::WorldRenderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    scene: &world::Scene,
    path: &std::path::Path,
) {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: SIZE.0,
            height: SIZE.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let tv = target.create_view(&Default::default());
    renderer.render(
        device,
        queue,
        &tv,
        SIZE,
        scene,
        &[],
        world::RenderOptions::full(),
    );
    let rgba = gpu::read_rgba(device, queue, &target, SIZE);
    let file = std::fs::File::create(path).expect("create png");
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), SIZE.0, SIZE.1);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .and_then(|mut w| w.write_image_data(&rgba))
        .expect("write png");
    println!("{}", path.display());
}

fn main() {
    let out = std::path::PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "flight_frames".into()),
    );
    std::fs::create_dir_all(&out).expect("out dir");
    let Some((_, device, queue)) = gpu::headless() else {
        eprintln!("no GPU adapter");
        std::process::exit(1);
    };
    let mut r = world::WorldRenderer::new(&device, wgpu::TextureFormat::Rgba8UnormSrgb);
    let tables = Tables::builtin().expect("tables");
    let d = Design::template("kerosene_orbiter", &tables).expect("template");
    let vehicle = d.assembly.as_ref().expect("assembles").vehicle.clone();

    // The builder: half built, then finished.
    let pad = Flight::new(vehicle.clone(), 0);
    let all = vec![true; d.parts.len()];
    let none = vec![false; d.parts.len()];
    for (name, t) in [("01_build_half", Some(0.55_f32)), ("02_build_done", None)] {
        let v = FlightView {
            parts: &d.parts,
            attached: &all,
            burning: &none,
            pose: game::pose(&pad),
            throttle: 0.0,
            ambient: 1.0,
            pieces: &[],
            broken: None,
            selected: None,
            arrows: None,
            overlay: None,
            building: t,
        };
        let cam = chase_camera(&v.pose, 30.0, 12.0, 70.0);
        save(
            &mut r,
            &device,
            &queue,
            &scenes::flight_scene(&v, cam, 55.0),
            &out.join(format!("{name}.png")),
        );
    }

    // The flight, on the autopilot, with frames at chosen moments.
    let mut s = Session::new(vehicle.clone(), d.craft.content_hash());
    s.pilot = Pilot::ToOrbit;
    let mut shots: Vec<(u64, &str, f64, f64, f64, bool)> = vec![
        (90, "03_liftoff", 30.0, 5.0, 90.0, false),
        (60 * 45, "04_climb_forces", 70.0, 5.0, 110.0, true),
    ];
    let mut staged_shot = false;
    let input = Input::default();
    for _ in 0..60 * 1200 {
        s.frame(input);
        let f = &s.flight;
        if let Some(&(t, name, yaw, pitch, dist, arrows)) = shots.first()
            && f.tick.0 >= t
        {
            save(
                &mut r,
                &device,
                &queue,
                &flight_scene(&d, f, yaw, pitch, dist, arrows),
                &out.join(format!("{name}.png")),
            );
            shots.remove(0);
        }
        if !staged_shot && !f.debris.is_empty() && f.tick.0 > 0 {
            // A couple of seconds after separation.
            staged_shot = true;
            shots.insert(0, (f.tick.0 + 90, "05_staging", 60.0, 10.0, 120.0, false));
        }
        if game::phase(f, false) == sandbox_desktop_lib::ipc::Phase::Orbit && f.input.throttle == 0
        {
            save(
                &mut r,
                &device,
                &queue,
                &flight_scene(&d, f, 20.0, 15.0, 60.0, false),
                &out.join("06_orbit.png"),
            );
            let p = game::plan_at(f, true, 120.0, 0.0).expect("plan");
            s.set_plan(Some(p));
            let (lines, marks, reach) = game::map_items(&s, &s.flight);
            save(
                &mut r,
                &device,
                &queue,
                &scenes::map_scene(&lines, &marks, reach, 1.0),
                &out.join("07_map_plan.png"),
            );
            break;
        }
    }
    println!(
        "orbit {:?} km",
        s.flight
            .apsides_altitude_m()
            .map(|(a, b)| (a / 1000.0, b / 1000.0))
    );

    // A hard turn at max-q: the craft breaks up.
    let mut f = Flight::new(vehicle, 3);
    let mut i = Input {
        throttle: 255,
        pitch_mdeg: 0,
        stage: true,
    };
    let mut broke = None;
    for _ in 0..60 * 120 {
        if f.tick.0 > 60 * 30 {
            i.pitch_mdeg = 60_000;
        }
        f.step(i);
        i.stage = false;
        if f.status == Status::BrokeUp && broke.is_none() {
            broke = Some(f.tick.0);
        }
        if broke.is_some_and(|b| f.tick.0 >= b + 45) {
            break;
        }
    }
    save(
        &mut r,
        &device,
        &queue,
        &flight_scene(&d, &f, 80.0, 10.0, 140.0, false),
        &out.join("08_break_up.png"),
    );
    if let Some(x) = f.failure {
        println!(
            "broke: {} in {:?}, {:.0} % of limit",
            f.vehicle.bodies[x.body].name,
            x.kind,
            x.share * 100.0
        );
    }
}
