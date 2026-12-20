//! replaycheck record <out.json> [seed] [ticks]   record the scripted ascent
//! replaycheck verify <replay.json>...            re-run and compare hashes
//! replaycheck bench <out.txt>                     run every bench experiment
//!                                                 and write its final hash
//! replaycheck bench-verify <bench.txt>...         re-run and compare

use sandbox_core::replay::record;
use sandbox_core::rocket::scripted_input;
use sandbox_formats::replay::ReplayFile;
use std::process::ExitCode;

/// Seed and length of each bench run: ten seconds of every experiment.
const BENCH_SEED: u64 = 7;
const BENCH_TICKS: u32 = 600;

/// Every bench experiment's state hash after `BENCH_TICKS`, as lines of
/// "id hash".
fn bench_hashes() -> String {
    let mut out = String::new();
    for e in &sandbox_bench::experiments::EXPERIMENTS {
        let Some((mut b, _)) = sandbox_bench::experiments::setup(e.id, BENCH_SEED) else {
            continue;
        };
        for _ in 0..BENCH_TICKS {
            b.step();
        }
        out.push_str(&format!("{} {:016x}\n", e.id, b.state_hash()));
    }
    out
}

fn bench_verify(paths: &[String]) -> ExitCode {
    let here = bench_hashes();
    let mut ok = true;
    for path in paths {
        match std::fs::read_to_string(path) {
            Ok(theirs) if theirs == here => println!("verified   {path}"),
            Ok(theirs) => {
                ok = false;
                println!("UNVERIFIED {path}");
                for (a, b) in theirs.lines().zip(here.lines()) {
                    if a != b {
                        println!("  recorded {a}\n  here     {b}");
                    }
                }
            }
            Err(e) => {
                ok = false;
                println!("UNVERIFIED {path}  {e}");
            }
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("record") if args.len() >= 2 => {
            let seed = args
                .get(2)
                .and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok())
                .unwrap_or(0x5A4D_B0C5);
            let ticks = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(40_000);
            let rec = record(seed, ticks, scripted_input);
            let file = ReplayFile::from_recording(&rec, env!("CARGO_PKG_VERSION"));
            if let Err(e) = std::fs::write(&args[1], file.to_json() + "\n") {
                eprintln!("cannot write {}: {e}", args[1]);
                return ExitCode::FAILURE;
            }
            println!(
                "recorded {} ticks, {} events, {} checkpoints to {}",
                rec.ticks,
                rec.events.len(),
                rec.checkpoints.len(),
                args[1]
            );
            ExitCode::SUCCESS
        }
        Some("bench") if args.len() >= 2 => {
            let h = bench_hashes();
            if let Err(e) = std::fs::write(&args[1], &h) {
                eprintln!("cannot write {}: {e}", args[1]);
                return ExitCode::FAILURE;
            }
            print!("{h}");
            ExitCode::SUCCESS
        }
        Some("bench-verify") if args.len() >= 2 => bench_verify(&args[1..]),
        Some("verify") if args.len() >= 2 => {
            let mut ok = true;
            for path in &args[1..] {
                match sandbox_server::verify_file(path) {
                    Ok(h) => println!("verified   {path}  final state {h:016x}"),
                    Err(e) => {
                        println!("UNVERIFIED {path}  {e}");
                        ok = false;
                    }
                }
            }
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        _ => {
            eprintln!(
                "usage: replaycheck record <out.json> [seed-hex] [ticks] | verify <replay.json>... \\
                 | bench <out.txt> | bench-verify <bench.txt>..."
            );
            ExitCode::from(2)
        }
    }
}
