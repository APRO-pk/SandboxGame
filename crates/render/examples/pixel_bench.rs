//! Renders a bench with the GPU pixel pass and saves it as a PNG.
//!
//! - `cargo run -p sandbox-render --example pixel_bench -- out.png`: the
//!   spike's test bench.
//! - `cargo run -p sandbox-render --example pixel_bench -- out.png fuel_heat 600`:
//!   one of the lab experiments after that many ticks.
use sandbox_bench::{experiments, species::SPECIES, view};
use sandbox_render::{gpu, pixel};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| "pixel_bench.png".into());
    let Some((adapter, device, queue)) = gpu::headless() else {
        eprintln!("no GPU adapter");
        std::process::exit(1);
    };
    let (cells, palette, lights) = match args.get(2) {
        None => {
            let (grid, lights) = pixel::test_bench();
            (pixel::cells_of(&grid), pixel::palette(), lights)
        }
        Some(id) => {
            let ticks: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(600);
            let (mut b, _) = experiments::setup(id, 1).expect("no such experiment");
            for _ in 0..ticks {
                b.step();
            }
            let v = b.view();
            let mut names: Vec<&str> = SPECIES.iter().map(|s| s.ramp).collect();
            names.push("flame_bench");
            assert_eq!(names.len(), view::MATERIALS);
            let lights = v
                .lights
                .iter()
                .map(|l| pixel::Light {
                    x: l.x,
                    y: l.y,
                    radius: l.radius,
                    intensity: l.intensity,
                })
                .collect();
            (v.cells, pixel::palette_of(&names), lights)
        }
    };
    let scale = 4;
    let rgba = pixel::render(&device, &queue, &cells, &palette, &lights, scale);
    let file = std::fs::File::create(&out).expect("create file");
    let mut enc = png::Encoder::new(
        std::io::BufWriter::new(file),
        pixel::ART.0 * scale,
        pixel::ART.1 * scale,
    );
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .and_then(|mut w| w.write_image_data(&rgba))
        .expect("write png");
    println!(
        "{} via {:?}: wrote {out}",
        adapter.get_info().name,
        adapter.get_info().backend
    );
}
