//! Renders the six HUD test frames to PNGs, with and without the glass blur:
//! `cargo run -p sandbox-render --example hud_frames -- <out dir>`
use sandbox_render::{demo, gpu, scenes, world};

const SIZE: (u32, u32) = (1280, 720);

fn main() {
    let out = std::path::PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "hud_frames".into()),
    );
    std::fs::create_dir_all(&out).expect("create out dir");
    let Some((adapter, device, queue)) = gpu::headless() else {
        eprintln!("no GPU adapter");
        std::process::exit(1);
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = world::WorldRenderer::new(&device, format);
    let mut anchors = Vec::new();
    for f in scenes::hud_frames() {
        let cam = world::Camera {
            position: f.camera.position_m,
            look_at: f.camera.look_at_m,
            fov_deg: f.camera.fov_deg,
            up: [0.0, 1.0, 0.0],
        };
        let backdrop = demo::Backdrop::from_scene_name(&f.scene);
        // Space frames put the finished rocket in front of the camera.
        let lift = if backdrop == demo::Backdrop::Space {
            300_000.0 - 12.0
        } else {
            0.0
        };
        let mut scene = demo::scene(backdrop, cam, f.sun_elevation_deg, 1e6, lift);
        if backdrop == demo::Backdrop::Space {
            for o in scene.objects.iter_mut().take(demo::rocket().0.parts.len()) {
                o.center[2] += 30.0;
            }
        }
        // The selected part is the stage 1 tank. The panel layout matches the
        // app's HUD at 1280 x 720: toolbar, flight gauges, and the inspector
        // placed beside the anchor the way App.svelte places it.
        let (_, looks) = demo::rocket();
        let tank = looks
            .iter()
            .position(|l| l.name == "Stage 1 tank")
            .unwrap_or(0);
        let anchor = cam
            .project(SIZE, scene.objects[tank].center)
            .unwrap_or((640.0, 360.0));
        let ix = (anchor.0 + 24.0).clamp(8.0, 1280.0 - 248.0) as f32;
        let iy = (anchor.1 - 40.0).clamp(80.0, 720.0 - 160.0) as f32;
        let panels: [world::Rect; 3] = [
            [16.0, 16.0, 207.0, 81.0],
            [16.0, 568.0, 240.0, 136.0],
            [ix, iy, 240.0, 104.0],
        ];
        anchors.push(format!("\"{}\": [{:.1}, {:.1}]", f.id, anchor.0, anchor.1));
        for blur in [false, true] {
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
            let view = target.create_view(&Default::default());
            let t0 = std::time::Instant::now();
            renderer.render(
                &device,
                &queue,
                &view,
                SIZE,
                &scene,
                &panels,
                world::RenderOptions {
                    blur,
                    ..world::RenderOptions::full()
                },
            );
            let rgba = gpu::read_rgba(&device, &queue, &target, SIZE);
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            let name = format!("{}{}.png", f.id, if blur { "_blur" } else { "" });
            let file = std::fs::File::create(out.join(&name)).expect("create png");
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), SIZE.0, SIZE.1);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header()
                .and_then(|mut w| w.write_image_data(&rgba))
                .expect("write png");
            println!("{name}: {ms:.1} ms");
        }
    }
    std::fs::write(
        out.join("anchors.json"),
        format!("{{{}}}\n", anchors.join(", ")),
    )
    .expect("write anchors");
    println!(
        "via {} ({:?})",
        adapter.get_info().name,
        adapter.get_info().backend
    );
}
