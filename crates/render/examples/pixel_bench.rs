//! Renders the test bench with the GPU pixel pass and saves it as a PNG:
//! `cargo run -p sandbox-render --example pixel_bench -- out.png`
use sandbox_render::{gpu, pixel};

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "pixel_bench.png".into());
    let Some((adapter, device, queue)) = gpu::headless() else {
        eprintln!("no GPU adapter");
        std::process::exit(1);
    };
    let (grid, lights) = pixel::test_bench();
    let scale = 4;
    let rgba = pixel::render(&device, &queue, &grid, &lights, scale);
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
