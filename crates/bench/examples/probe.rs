//! Prints what runs in an experiment: `cargo run -p sandbox-bench --example probe -- rate 1200`.
use sandbox_bench::experiments::setup;
use sandbox_bench::species::SPECIES;
use sandbox_bench::{H, Rect, W};

// A developer tool outside the sim: timing how long a tick takes is its job.
#[allow(clippy::disallowed_methods)]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let id = args.get(1).map_or("rate", String::as_str);
    let ticks: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(600);
    let (mut b, inst) = setup(id, 2).expect("experiment");
    let start = std::time::Instant::now();
    for i in 0..ticks {
        b.step();
        if (i + 1) % (ticks / 4).max(1) == 0 {
            println!("tick {}: {:?}", i + 1, b.reactions_run());
        }
    }
    println!(
        "{:.2} ms per tick",
        start.elapsed().as_secs_f64() * 1000.0 / f64::from(ticks)
    );
    let all = Rect::new(0, 0, W, H);
    for (i, s) in SPECIES.iter().enumerate() {
        let n = b.moles(all, i as u8);
        if n > 0.0 && i > 2 {
            println!("{:>10}: {:.4} mol", s.id, n);
        }
    }
    for (name, x, y) in &inst.thermometers {
        println!("thermometer {name}: {:.1} K", b.temperature_k(*x, *y));
    }
    for (name, r) in &inst.gas {
        println!("gas {name}: {:.2} mL", b.gas_ml(*r));
    }
}
