//! Prints the scripted ascent every 10 seconds: `cargo run -p sandbox-core --example ascent`.
use sandbox_core::rocket::{World, scripted_input};

fn main() {
    let mut w = World::test_rocket(0x5A4D_B0C5);
    for _ in 0..(40_000
        + std::env::args()
            .nth(1)
            .and_then(|a| a.parse::<u64>().ok())
            .unwrap_or(0))
    {
        if w.tick.0.is_multiple_of(
            std::env::args()
                .nth(2)
                .and_then(|a| a.parse::<u64>().ok())
                .unwrap_or(600),
        ) {
            println!(
                "t={:>5.0}s alt={:>8.1}km speed={:>7.1}m/s stage={} prop={:?} {:?} apsides={:?} thr={}",
                w.tick.seconds(),
                w.altitude_m() / 1000.0,
                w.velocity.length(),
                w.active,
                w.stages.map(|s| s.propellant_kg as i64),
                w.status,
                w.apsides_altitude_m()
                    .map(|(a, b)| ((a / 1000.0) as i64, (b / 1000.0) as i64)),
                w.input.throttle
            );
        }
        let i = scripted_input(&w);
        w.step(i);
    }
}
