//! `sandbox-server serve [--data DIR] [--port N] [--utc-offset-min N]`
//!   runs the school server; the first start makes the teacher key.
//! `sandbox-server teacher-key [--data DIR]` prints the teacher key.
//! `sandbox-server verify <replay.json>...` re-runs replays (exit 0 only if
//!   all verify), as CI does across operating systems.

use sandbox_server::{DEFAULT_PORT, DEFAULT_UTC_OFFSET_MIN, db::Db};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage:
  sandbox-server serve [--data DIR] [--port N] [--utc-offset-min N]
  sandbox-server teacher-key [--data DIR]
  sandbox-server verify <replay.json>...";

struct Opts {
    data: PathBuf,
    port: u16,
    offset: i32,
}

fn opts(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts {
        data: PathBuf::from("school-data"),
        port: DEFAULT_PORT,
        offset: DEFAULT_UTC_OFFSET_MIN,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let v = it.next().ok_or_else(|| format!("{a} needs a value"))?;
        match a.as_str() {
            "--data" => o.data = PathBuf::from(v),
            "--port" => o.port = v.parse().map_err(|_| "--port takes a number")?,
            "--utc-offset-min" => {
                o.offset = v.parse().map_err(|_| "--utc-offset-min takes minutes")?
            }
            _ => return Err(format!("unknown option {a}")),
        }
    }
    Ok(o)
}

fn open(o: &Opts) -> Result<Db, String> {
    std::fs::create_dir_all(&o.data)
        .map_err(|e| format!("cannot make {}: {e}", o.data.display()))?;
    Db::open(&o.data.join("school.db"))
}

fn serve(o: &Opts) -> Result<(), String> {
    let state = sandbox_server::state(open(o)?, o.offset)?;
    let key = state.teacher_key.clone();
    let rt = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    rt.block_on(async move {
        let listener = tokio::net::TcpListener::bind(("0.0.0.0", o.port))
            .await
            .map_err(|e| format!("cannot listen on port {}: {e}", o.port))?;
        println!("School server on port {}.", o.port);
        println!("Teacher key: {key}");
        println!("Students join with the server's address and their class code. Ctrl+C stops it.");
        axum::serve(listener, sandbox_server::api::router(state))
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await
            .map_err(|e| e.to_string())
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((cmd, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let result = match cmd.as_str() {
        "serve" => opts(rest).and_then(|o| serve(&o)),
        "teacher-key" => opts(rest).and_then(|o| {
            let db = open(&o)?;
            let (_, key) = sandbox_server::keys(&db)?;
            println!("{key}");
            Ok(())
        }),
        "verify" if !rest.is_empty() => {
            let mut ok = true;
            for path in rest {
                match sandbox_server::verify_file(path) {
                    Ok(h) => println!("verified   {path}  final state {h:016x}"),
                    Err(e) => {
                        println!("UNVERIFIED {path}  {e}");
                        ok = false;
                    }
                }
            }
            return if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            };
        }
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
