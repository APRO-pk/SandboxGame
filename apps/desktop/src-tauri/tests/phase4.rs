//! The phase 4 check, end to end on one computer: a real school server, a
//! teacher who makes a class and a mission with the app's mission form, a
//! class of 30 students who fly real rockets and hand the runs in with the
//! app's client code, and the dashboard the teacher reads.
//!
//! Along the way the server goes down: a student's run waits in the app's
//! queue and is sent when the server is back, and still marked.
//!
//! `WRITE_FIXTURE=1` also renders each design's thumbnail and writes the
//! dashboard to `ui/tests/visual/fixtures/dashboard.json`, which the visual
//! tests draw and check for readability.

use sandbox_chem::Tables;
use sandbox_class::make_run;
use sandbox_core::rocket::Input;
use sandbox_desktop_lib::classroom::{self, Client, NetError, Queued, blank_form, mission_of};
use sandbox_desktop_lib::dashboard_of;
use sandbox_desktop_lib::files::Library;
use sandbox_desktop_lib::thumbs::{Thumbs, data_url};
use sandbox_formats::craft::{CraftFile, PartKind};
use sandbox_formats::mission::MissionFile;
use sandbox_formats::run::RunFile;
use sandbox_server::db::Db;
use sandbox_sim::{Pilot, Session};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

const STUDENTS: usize = 30;

struct Server {
    base: String,
    teacher: String,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Server {
    /// Starts the server on `port` (0 for any) over the database at `db`.
    fn start(db: &Path, port: u16) -> Server {
        let state = sandbox_server::state(Db::open(db).unwrap(), 300).unwrap();
        let teacher = state.teacher_key.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let thread = std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async move {
                let l = tokio::net::TcpListener::bind(("127.0.0.1", port))
                    .await
                    .unwrap();
                tx.send(l.local_addr().unwrap()).unwrap();
                axum::serve(l, sandbox_server::api::router(state))
                    .with_graceful_shutdown(async {
                        let _ = stopped.await;
                    })
                    .await
                    .unwrap();
            });
        });
        let addr = rx.recv().unwrap();
        Server {
            base: format!("http://{addr}"),
            teacher,
            stop: Some(stop),
            thread: Some(thread),
        }
    }

    fn port(&self) -> u16 {
        self.base.rsplit(':').next().unwrap().parse().unwrap()
    }

    fn stop(mut self) {
        let _ = self.stop.take().unwrap().send(());
        self.thread.take().unwrap().join().unwrap();
    }
}

/// The designs the class builds: a template, then a change to the top
/// tank's fill.
fn design(i: usize) -> (&'static str, Option<f64>) {
    match i % 6 {
        0 | 1 => ("kerosene_orbiter", None),
        2 => ("hydrogen_orbiter", None),
        3 => ("kerosene_orbiter", Some(0.55)),
        4 => ("hydrogen_orbiter", Some(0.9)),
        _ => ("sounding_rocket", None),
    }
}

fn craft_of(template: &str, top_fill: Option<f64>) -> CraftFile {
    let (_, mut c) = sandbox_parts::kit::templates()
        .into_iter()
        .find(|(t, _)| *t == template)
        .unwrap();
    if let Some(f) = top_fill
        && let Some(PartKind::Tank { fill, .. }) = c
            .parts
            .iter_mut()
            .rev()
            .map(|p| &mut p.kind)
            .find(|k| matches!(k, PartKind::Tank { .. }))
    {
        *fill = f;
    }
    c
}

/// Flies `craft` on the autopilot for 12 minutes under the mission's laws,
/// as a student pressing "Autopilot to orbit" would, and makes the run file.
fn fly(m: &MissionFile, craft: &CraftFile, student: &str, seed: u64, tables: &Tables) -> RunFile {
    let a = sandbox_parts::assemble(craft, tables).unwrap();
    let mut s = Session::with_laws(a.vehicle, seed, sandbox_class::verify::laws_of(m));
    s.pilot = Pilot::ToOrbit;
    s.set_warp(4).unwrap();
    for _ in 0..(12 * 60 * 60 / 4) {
        s.frame(Input::default());
    }
    s.pilot = Pilot::Manual;
    make_run(&s, craft, m, tables, student, "phase4-check", true)
}

fn hand_in(base: &str, token: &str, assignment: i64, run: &RunFile) -> Result<Value, NetError> {
    Client::new(base, Some(token)).post(
        "/api/me/runs",
        &json!({ "assignment": assignment, "run": run }),
    )
}

#[test]
fn a_teacher_sets_a_mission_and_marks_a_class() {
    let tables = Tables::builtin().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("school.sqlite");
    let server = Server::start(&db, 0);
    let (base, key) = (server.base.clone(), server.teacher.clone());
    let teacher = Client::new(&base, Some(&key));

    // The teacher makes a class, and a mission in the app's mission form.
    let class: Value = teacher
        .post("/api/classes", &json!({ "name": "Class 9 Blue" }))
        .unwrap();
    let mut form = blank_form();
    form.title = "Lightest rocket to orbit".into();
    form.brief = "Reach a 300 km orbit with the lightest rocket you can.".into();
    form.judge = "least_mass".into();
    form.hints = vec!["Every kilogram you leave on the pad is one less to lift.".into()];
    let mission = mission_of(&form).unwrap();
    let check: Value = teacher
        .post("/api/missions/check", &json!({ "mission": mission }))
        .unwrap();
    assert_eq!(check["reachable"], true, "{check}");
    let m: Value = teacher
        .post("/api/missions", &json!({ "mission": mission }))
        .unwrap();
    let a: Value = teacher
        .post(
            "/api/assignments",
            &json!({ "class_id": class["id"], "mission_id": m["id"] }),
        )
        .unwrap();
    let assignment = a["id"].as_i64().unwrap();

    // The class joins with the code.
    let code = class["code"].as_str().unwrap().to_lowercase();
    let tokens: Vec<(String, String)> = (0..STUDENTS)
        .map(|i| {
            let name = format!("Student {:02}", i + 1);
            let j: Value = Client::new(&base, None)
                .post("/api/join", &json!({ "code": code, "name": name }))
                .unwrap();
            (name, j["token"].as_str().unwrap().to_owned())
        })
        .collect();

    // Each student sees the mission the app would show.
    let list: Vec<Value> = Client::new(&base, Some(&tokens[0].1))
        .get("/api/me/assignments")
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["mission"]["title"], "Lightest rocket to orbit");

    // Students 27 and 28 have not started. Students 29 and 30 try the
    // sounding rocket three times and are stuck. Student 1 hands in an
    // edited run first. The rest fly their design once.
    for (i, (name, token)) in tokens.iter().enumerate().take(26) {
        let (t, fill) = design(i);
        let craft = craft_of(t, fill);
        let run = fly(&mission, &craft, name, 1000 + i as u64, &tables);
        if i == 0 {
            let mut edited = run.clone();
            edited.end_tick += 60;
            hand_in(&base, token, assignment, &edited).unwrap();
        }
        hand_in(&base, token, assignment, &run).unwrap();
    }
    for (k, (name, token)) in tokens.iter().enumerate().skip(28) {
        for attempt in 0..3_u32 {
            let craft = craft_of("sounding_rocket", Some(1.0 - 0.1 * f64::from(attempt)));
            let run = fly(
                &mission,
                &craft,
                name,
                5000 + (k as u64) * 10 + u64::from(attempt),
                &tables,
            );
            hand_in(&base, token, assignment, &run).unwrap();
        }
    }

    // The server goes down. Student 26's second try waits in the app's
    // queue on their computer.
    let port = server.port();
    server.stop();
    let lib = Library::open(dir.path().join("student26")).unwrap();
    let (name, token) = &tokens[25];
    let run = fly(
        &mission,
        &craft_of("hydrogen_orbiter", None),
        name,
        9999,
        &tables,
    );
    let Err(NetError::Offline(_)) = hand_in(&base, token, assignment, &run) else {
        panic!("the server is down: the hand-in must fail as offline");
    };
    classroom::enqueue(
        &lib,
        &Queued {
            server: base.clone(),
            assignment,
            run,
        },
    )
    .unwrap();
    assert_eq!(classroom::flush(&lib, token, &base), 0);
    assert_eq!(classroom::queued(&lib).len(), 1);

    // Back on the same address and the same database: the queue empties.
    let server = Server::start(&db, port);
    assert_eq!(server.base, base);
    assert_eq!(classroom::flush(&lib, token, &base), 1);
    assert!(classroom::queued(&lib).is_empty());

    // The dashboard, as the teacher's app builds it.
    let teacher = Client::new(&base, Some(&key));
    let sum: sandbox_class::results::Summary = teacher
        .get(&format!("/api/assignments/{assignment}/summary"))
        .unwrap();
    let dash = dashboard_of(assignment, &mission, sum);
    assert_eq!(dash.students as usize, STUDENTS);
    assert_eq!(dash.rows.len(), 28);
    assert_eq!(dash.not_started, ["Student 27", "Student 28"]);
    assert_eq!(dash.stuck, 2, "students 29 and 30 failed three times");
    assert_eq!(dash.score_label.as_deref(), Some("launch mass, t"));
    let row = |n: &str| dash.rows.iter().find(|r| r.student == n).unwrap();
    assert_eq!(row("Student 01").unverified, 1, "the edited run");
    assert!(row("Student 01").passed, "the real run still counts");
    assert_eq!(row("Student 26").attempts, 2, "the queued run arrived");
    assert!(row("Student 26").passed);
    assert!(!row("Student 06").passed, "a sounding rocket cannot orbit");
    assert!(dash.passed >= 15, "{} passed", dash.passed);
    let mut kinds: Vec<&str> = dash.rows.iter().map(|r| r.design.as_str()).collect();
    kinds.sort_unstable();
    kinds.dedup();
    assert!(kinds.len() >= 5, "{} different rockets", kinds.len());
    let lightest = dash
        .rows
        .iter()
        .filter_map(|r| r.best)
        .fold(f64::INFINITY, f64::min);
    eprintln!(
        "{} of {} passed, {} stuck, {} designs; lightest pass {lightest:.1} t",
        dash.passed,
        dash.students,
        dash.stuck,
        kinds.len()
    );

    // Opening a run, as "Watch" does.
    let open = row("Student 03").run.unwrap();
    let v: Value = teacher.get(&format!("/api/runs/{open}")).unwrap();
    assert_eq!(v["record"]["student"], "Student 03");

    if std::env::var_os("WRITE_FIXTURE").is_some() {
        let thumbs = Thumbs::new(Arc::new(Tables::builtin().unwrap()));
        let mut pictures = serde_json::Map::new();
        for r in &dash.rows {
            let Some(run) = r.run else { continue };
            if pictures.contains_key(&r.design) {
                continue;
            }
            let v: classroom::RunView = teacher.get(&format!("/api/runs/{run}")).unwrap();
            let png = thumbs
                .render(v.run.craft)
                .expect("a GPU to render thumbnails");
            pictures.insert(r.design.clone(), Value::String(data_url(&png)));
        }
        let out = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ui/tests/visual/fixtures/dashboard.json");
        std::fs::create_dir_all(out.parent().unwrap()).unwrap();
        let text = serde_json::to_string_pretty(&json!({ "dashboard": dash, "thumbs": pictures }))
            .unwrap();
        std::fs::write(&out, text + "\n").unwrap();
        eprintln!("wrote {}", out.display());
    }
    server.stop();
}
