//! Follows the methane jar: `cargo run -p sandbox-bench --example jar`.
use sandbox_bench::experiments::setup;
use sandbox_bench::species as sp;
use sandbox_bench::{H, Rect};

fn main() {
    let (mut b, _) = setup("methane_air", 11).expect("experiment");
    let jar = Rect::new(206, 0, 256, H);
    let open = Rect::new(40, 0, 140, H);
    for i in 0..=3600u32 {
        if i % 300 == 0 {
            let r = b.reactions_run();
            let g = |n: &str| r.get(n).copied().unwrap_or(0);
            let p = sp::PACKET_MOL;
            println!(
                "t {:>4.0}s complete {:>4} poorly {:>3} soot {:>3} | CO jar {:>3.0} open {:>3.0} | soot jar {:>3.0} open {:>3.0}",
                f64::from(i) / 60.0,
                g("methane_burns"),
                g("methane_burns_poorly"),
                g("methane_soot"),
                b.moles(jar, sp::CO) / p,
                b.moles(open, sp::CO) / p,
                b.moles(jar, sp::SOOT) / p,
                b.moles(open, sp::SOOT) / p,
            );
        }
        b.step();
    }
}
