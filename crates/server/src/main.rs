//! `sandbox-server verify <replay.json>...` re-runs each replay with
//! sandbox-core and checks every state hash. Exit code 0 only if all verify.
//! The HTTP server arrives in phase 4; this is the part that marks a run.

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((cmd, files)) = args.split_first() else {
        eprintln!("usage: sandbox-server verify <replay.json>...");
        return ExitCode::from(2);
    };
    if cmd != "verify" || files.is_empty() {
        eprintln!("usage: sandbox-server verify <replay.json>...");
        return ExitCode::from(2);
    }
    let mut ok = true;
    for path in files {
        match sandbox_server::verify_file(path) {
            Ok(final_hash) => println!("verified   {path}  final state {final_hash:016x}"),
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
