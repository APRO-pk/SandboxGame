//! `benchbudget <budgets.json>`: reads each benchmark's mean from
//! `target/criterion/<name>/new/estimates.json` and fails if any is over its
//! budget. Budgets are generous on purpose: CI machines are slower and noisier
//! than a laptop, and the point is to catch a change that is many times slower.

use std::collections::BTreeMap;
use std::process::ExitCode;

#[derive(serde::Deserialize)]
struct Budgets {
    /// Benchmark name to its budget in nanoseconds.
    budgets_ns: BTreeMap<String, f64>,
}

#[derive(serde::Deserialize)]
struct Estimates {
    mean: Estimate,
}

#[derive(serde::Deserialize)]
struct Estimate {
    point_estimate: f64,
}

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: benchbudget <budgets.json>");
        return ExitCode::FAILURE;
    };
    let budgets: Budgets = match std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
    {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let root = std::env::var("CARGO_TARGET_DIR").unwrap_or_else(|_| "target".into());
    let mut ok = true;
    for (name, budget) in &budgets.budgets_ns {
        let file = format!("{root}/criterion/{name}/new/estimates.json");
        let mean = std::fs::read_to_string(&file)
            .ok()
            .and_then(|s| serde_json::from_str::<Estimates>(&s).ok())
            .map(|e| e.mean.point_estimate);
        match mean {
            Some(m) if m <= *budget => println!("ok   {name}: {m:.0} ns (budget {budget:.0})"),
            Some(m) => {
                println!("OVER {name}: {m:.0} ns (budget {budget:.0})");
                ok = false;
            }
            None => {
                println!("MISSING {name}: no {file}");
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
