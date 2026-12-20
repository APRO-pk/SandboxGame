//! Follows the spirit burner: `cargo run -p sandbox-bench --example burner -- 1800`.
use sandbox_bench::experiments::setup;
use sandbox_bench::species::{self, SPECIES};
use sandbox_bench::{Rect, W};

fn main() {
    let ticks: u32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1800);
    let (mut b, _) = setup("fuel_heat", 2).expect("experiment");
    let floor = sandbox_bench::H - 6;
    let dish = Rect::new(149, floor - 11, 171, floor - 1);
    for i in 0..=ticks {
        if i % 120 == 0 {
            let v = b.view();
            let flame = v
                .cells
                .iter()
                .filter(|c| c[0] == sandbox_bench::view::FLAME)
                .count();
            let lit: Vec<usize> = (0..v.cells.len())
                .filter(|k| v.cells[*k][0] == sandbox_bench::view::FLAME)
                .collect();
            let (mut xs, mut ys) = (0usize, 0usize);
            for k in &lit {
                xs += k % W;
                ys += k / W;
            }
            let n = lit.len().max(1);
            let around = Rect::new(150, floor - 26, 171, floor - 13);
            let mut o2 = 0u32;
            let mut cells = 0u32;
            let mut hot = 0.0f64;
            for y in around.y0..around.y1 {
                for x in around.x0..around.x1 {
                    let c = b.cell(x, y);
                    cells += 1;
                    if c.sp == sandbox_bench::species::AIR {
                        o2 += u32::from(c.o2);
                    }
                    hot = hot.max(c.t);
                }
            }
            let mut wide = (0u64, 0u64);
            for y in floor - 74..floor {
                for x in 131..189 {
                    let c = b.cell(x, y);
                    if c.sp == sandbox_bench::species::AIR {
                        wide.0 += u64::from(c.o2);
                    }
                    wide.1 += 1;
                }
            }
            let mut side = (0u64, 0u64, 0u64);
            for y in floor - 74..floor {
                for x in 90..125 {
                    let c = b.cell(x, y);
                    if c.sp == sandbox_bench::species::AIR {
                        side.0 += u64::from(c.o2);
                        side.2 += 1;
                    }
                    side.1 += 1;
                }
            }
            print!("side {:>4} ({:>4} air) ", side.0 / side.1, side.2);
            print!(
                "O2 wick {:>4} under can {:>4} max T {:>5.0} | ",
                o2 / cells,
                wide.0 / wide.1,
                hot
            );
            println!(
                "t {:>5.1}s liquid {:>3.0} vapour {:>3.0} (in dish {:>3.0}) flame cells {:>3} at ({},{}) wick tip {:.0} K",
                f64::from(i) / 60.0,
                b.moles(dish, species::ETHANOL) / species::PACKET_MOL,
                b.moles(
                    Rect::new(0, 0, W, sandbox_bench::H),
                    species::ETHANOL_VAPOUR
                ) / species::PACKET_MOL,
                b.moles(dish, species::ETHANOL_VAPOUR) / species::PACKET_MOL,
                flame,
                xs / n,
                ys / n,
                b.temperature_k(160, floor - 13),
            );
        }
        b.step();
    }
    let _ = SPECIES.len();
}
