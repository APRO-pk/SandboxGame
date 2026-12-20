//! The phase 2 gate for the build animation: the last frame of the build must
//! match a normally loaded rocket in the picture, the shadows and picking.
//! Skips (passes with a note) when there is no GPU adapter at all.
use sandbox_render::demo::{self, Backdrop};
use sandbox_render::gpu;
use sandbox_render::world::{Camera, RenderOptions, Scene, WorldRenderer};

const SIZE: (u32, u32) = (320, 240);

fn draw(
    r: &mut WorldRenderer,
    d: &wgpu::Device,
    q: &wgpu::Queue,
    s: &Scene,
    o: RenderOptions,
) -> Vec<u8> {
    let target = d.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: SIZE.0,
            height: SIZE.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&Default::default());
    r.render(d, q, &view, SIZE, s, &[], o);
    gpu::read_rgba(d, q, &target, SIZE)
}

#[test]
fn last_build_frame_matches_the_loaded_rocket() {
    let Some((_, device, queue)) = gpu::headless() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = WorldRenderer::new(&device, wgpu::TextureFormat::Rgba8UnormSrgb);
    let cam = Camera {
        position: [42.0, 9.0, 55.0],
        look_at: [0.0, 12.0, 0.0],
        fov_deg: 50.0,
        up: [0.0, 1.0, 0.0],
    };
    for sun in [70.0, 8.0] {
        let built = demo::scene(Backdrop::Pad, cam, sun, 1.0, 0.0);
        let loaded = demo::loaded_scene(Backdrop::Pad, cam, sun, 0.0);
        for o in [RenderOptions::full(), RenderOptions::low_detail()] {
            let a = draw(&mut r, &device, &queue, &built, o);
            let b = draw(&mut r, &device, &queue, &loaded, o);
            assert!(
                a == b,
                "sun {sun}, {o:?}: the last build frame differs from the loaded rocket"
            );
        }
        // Shadows on and off must differ, or the check above proves nothing
        // about shadows.
        let lit = draw(&mut r, &device, &queue, &loaded, RenderOptions::full());
        let flat = draw(
            &mut r,
            &device,
            &queue,
            &loaded,
            RenderOptions::low_detail(),
        );
        assert!(lit != flat, "sun {sun}: shadows change nothing");
        for y in (0..SIZE.1).step_by(8) {
            for x in (0..SIZE.0).step_by(8) {
                let px = (f64::from(x) + 0.5, f64::from(y) + 0.5);
                assert_eq!(
                    built.pick(SIZE, px),
                    loaded.pick(SIZE, px),
                    "pick at {px:?}"
                );
            }
        }
    }
}
