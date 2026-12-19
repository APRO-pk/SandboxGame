//! replaycheck record <out.json> [seed] [ticks]   record the scripted ascent
//! replaycheck verify <replay.json>...            re-run and compare hashes

use sandbox_core::replay::record;
use sandbox_core::rocket::scripted_input;
use sandbox_formats::replay::ReplayFile;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("record") if args.len() >= 2 => {
            let seed = args
                .get(2)
                .and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok())
                .unwrap_or(0x5A4D_B0C5);
            let ticks = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(10_000);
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
                "usage: replaycheck record <out.json> [seed-hex] [ticks] | verify <replay.json>..."
            );
            ExitCode::from(2)
        }
    }
}
