//! `tablegen check [file]`: loads a propellant table through `sandbox-chem`
//! and prints what the game will see. The tables themselves are built by
//! `tools/tablegen/tablegen.py` with Cantera, offline (see
//! docs/licences/chemistry.md).

use sandbox_chem::Tables;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) != Some("check") {
        eprintln!("usage: tablegen check [assets/chem/propellants.json]");
        eprintln!(
            "To rebuild the tables: python tools/tablegen/tablegen.py assets/chem/propellants.json"
        );
        return ExitCode::FAILURE;
    }
    let tables = match args.get(2) {
        Some(path) => std::fs::read_to_string(path)
            .map_err(|e| format!("{path}: {e}"))
            .and_then(|s| Tables::parse(&s).map_err(|e| format!("{e:?}"))),
        None => Tables::builtin().map_err(|e| format!("{e:?}")),
    };
    let tables = match tables {
        Ok(t) => t,
        Err(e) => {
            eprintln!("refused: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!("content hash {:016x}", tables.content_hash());
    for p in &tables.pairs {
        let of = p.mixture_ratios[p.mixture_ratios.len() / 2];
        match tables.engine(&p.id, of, 7.0e6, 50.0) {
            Ok(e) => println!(
                "{:<16} O/F {of:<4} 7 MPa, area ratio 50: c* {:.0} m/s, Isp vacuum {:.1} s, sea level {:.1} s, Tc {:.0} K",
                p.id,
                e.c_star_m_s,
                e.isp_vacuum_s,
                e.isp_at(101_325.0),
                e.chamber_temperature_k
            ),
            Err(e) => println!("{:<16} {e:?}", p.id),
        }
    }
    ExitCode::SUCCESS
}
