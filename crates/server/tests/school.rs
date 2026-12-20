//! The school server end to end over real HTTP: a teacher makes a class
//! and a mission, sixty students join and hand in runs at once, and every
//! run is flown again and marked. Also the pack signature, a run sent
//! twice, an edited run and a wrong key.

use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use sandbox_chem::Tables;
use sandbox_class::{Outcome, make_run};
use sandbox_core::rocket::Input;
use sandbox_formats::mission::MissionFile;
use sandbox_formats::pack::PackFile;
use sandbox_formats::run::RunFile;
use sandbox_server::api::{Created, Joined, Marked};
use sandbox_server::db::{AssignmentInfo, ClassInfo, Db};
use sandbox_sim::{Pilot, Session};
use serde_json::{Value, json};
use std::time::Instant;

const FIRST_ORBIT: &str = include_str!("../../../assets/missions/first_orbit.json");
const STUDENTS: usize = 60;

struct Server {
    base: String,
    teacher: String,
}

fn start() -> Server {
    let state = sandbox_server::state(Db::memory().unwrap(), 300).unwrap();
    let teacher = state.teacher_key.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async move {
            let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            tx.send(l.local_addr().unwrap()).unwrap();
            axum::serve(l, sandbox_server::api::router(state))
                .await
                .unwrap();
        });
    });
    let addr = rx.recv().unwrap();
    Server {
        base: format!("http://{addr}"),
        teacher,
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into()
}

fn get(s: &Server, path: &str, key: &str) -> (u16, String) {
    let mut r = agent()
        .get(&format!("{}{path}", s.base))
        .header("Authorization", &format!("Bearer {key}"))
        .call()
        .unwrap();
    (r.status().as_u16(), r.body_mut().read_to_string().unwrap())
}

fn post(s: &Server, path: &str, key: &str, body: &Value) -> (u16, String) {
    let mut r = agent()
        .post(&format!("{}{path}", s.base))
        .header("Authorization", &format!("Bearer {key}"))
        .send_json(body)
        .unwrap();
    (r.status().as_u16(), r.body_mut().read_to_string().unwrap())
}

fn ok<T: for<'de> serde::Deserialize<'de>>((status, body): (u16, String)) -> T {
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

/// A run to the mission's orbit with the hydrogen template, which keeps the
/// 80 t limit, flown with seed `seed` and handed in after `minutes`.
fn flown(m: &MissionFile, seed: u64, minutes: u64) -> RunFile {
    let tables = Tables::builtin().unwrap();
    let mut craft = sandbox_parts::kit::hydrogen_orbiter();
    if !m.build.allowed_propellants.is_empty() {
        craft = sandbox_parts::kit::kerosene_orbiter();
    }
    let a = sandbox_parts::assemble(&craft, &tables).unwrap();
    let mut s = Session::with_laws(a.vehicle, seed, sandbox_class::verify::laws_of(m));
    s.pilot = Pilot::ToOrbit;
    s.set_warp(4).unwrap();
    for _ in 0..(minutes * 60 * 60 / 4) {
        s.frame(Input::default());
    }
    s.pilot = Pilot::Manual;
    make_run(&s, &craft, m, &tables, "whoever", "test", true)
}

#[test]
fn a_class_hands_in_and_is_marked() {
    let s = start();
    let hello: Value = ok(get(&s, "/api/hello", ""));
    assert_eq!(hello["server"], "sandbox-school");

    // The teacher's side.
    let (status, _) = get(&s, "/api/classes", "wrong");
    assert_eq!(status, 401);
    let class: ClassInfo = ok(post(
        &s,
        "/api/classes",
        &s.teacher,
        &json!({"name": "9-B"}),
    ));
    let mut mission = MissionFile::parse(FIRST_ORBIT).unwrap();
    mission.build.allowed_propellants.clear();
    mission.build.mass_limit_kg = Some(90_000.0);
    let check: Value = ok(post(
        &s,
        "/api/missions/check",
        &s.teacher,
        &json!({"mission": mission}),
    ));
    assert_eq!(check["reachable"], true, "{check}");
    let mut broken = mission.clone();
    broken.title.clear();
    assert_eq!(
        post(&s, "/api/missions", &s.teacher, &json!({"mission": broken})).0,
        400
    );
    let m: Created = ok(post(
        &s,
        "/api/missions",
        &s.teacher,
        &json!({"mission": mission}),
    ));
    let a: Created = ok(post(
        &s,
        "/api/assignments",
        &s.teacher,
        &json!({"class_id": class.id, "mission_id": m.id}),
    ));

    // The pack is signed by the key students get when they join.
    let pack: PackFile = ok(get(
        &s,
        &format!("/api/classes/{}/pack", class.id),
        &s.teacher,
    ));
    let key = VerifyingKey::from_bytes(
        &sandbox_server::from_hex(&pack.public_key)
            .unwrap()
            .try_into()
            .unwrap(),
    )
    .unwrap();
    let sig = Signature::from_slice(&sandbox_server::from_hex(&pack.signature).unwrap()).unwrap();
    assert!(key.verify(&pack.signed_bytes(), &sig).is_ok());
    let mut edited = pack.clone();
    edited.missions[0].mission.laws.gravity_scale = 0.1;
    assert!(key.verify(&edited.signed_bytes(), &sig).is_err());

    // Three different flights, handed in by sixty students at once.
    let runs = [
        flown(&mission, 1, 15),
        flown(&mission, 2, 15),
        flown(&mission, 3, 1),
    ];
    assert_eq!(
        post(&s, "/api/join", "", &json!({"code": "NOPE", "name": "X"})).0,
        400
    );
    let joined: Vec<Joined> = (0..STUDENTS)
        .map(|i| {
            ok(post(
                &s,
                "/api/join",
                "",
                &json!({"code": class.code.to_lowercase(), "name": format!("Student {i:02}")}),
            ))
        })
        .collect();
    assert_eq!(joined[0].public_key, pack.public_key);
    let mine: Vec<AssignmentInfo> = ok(get(&s, "/api/me/assignments", &joined[0].token));
    assert_eq!(mine.len(), 1);

    let t0 = Instant::now();
    let marks: Vec<Marked> = std::thread::scope(|scope| {
        let handles: Vec<_> = joined
            .iter()
            .enumerate()
            .map(|(i, j)| {
                let run = &runs[i % 3];
                let s = &s;
                scope.spawn(move || {
                    ok::<Marked>(post(
                        s,
                        "/api/me/runs",
                        &j.token,
                        &json!({"assignment": a.id, "run": run}),
                    ))
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let took = t0.elapsed();
    let rss_kb = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|t| {
            t.lines()
                .find(|l| l.starts_with("VmHWM"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
        });
    eprintln!("{STUDENTS} runs marked in {took:?}; peak memory {rss_kb:?} kB");
    assert!(marks.iter().all(|m| m.outcome.verified));
    assert_eq!(marks.iter().filter(|m| m.outcome.passed).count(), 40);
    if let Some(kb) = rss_kb {
        assert!(kb < 1_500_000, "peak memory {kb} kB");
    }

    // A queued run sent twice is stored once.
    let again: Marked = ok(post(
        &s,
        "/api/me/runs",
        &joined[0].token,
        &json!({"assignment": a.id, "run": runs[0]}),
    ));
    assert_eq!(again.id, marks[0].id);

    // An edited run is marked unverified, with the reason.
    let mut bent = runs[0].clone();
    bent.end_tick -= 1;
    let m: Marked = ok(post(
        &s,
        "/api/me/runs",
        &joined[1].token,
        &json!({"assignment": a.id, "run": bent}),
    ));
    assert!(!m.outcome.verified && m.outcome.summary.starts_with("Not verified"));

    // The dashboard and the CSV.
    let sum: Value = ok(get(
        &s,
        &format!("/api/assignments/{}/summary", a.id),
        &s.teacher,
    ));
    assert_eq!(sum["rows"].as_array().unwrap().len(), STUDENTS);
    assert_eq!(sum["passed"], 40);
    assert_eq!(sum["spread"]["designs"], STUDENTS);
    let (status, csv) = get(
        &s,
        &format!("/api/assignments/{}/results.csv", a.id),
        &s.teacher,
    );
    assert_eq!(status, 200);
    assert_eq!(csv.lines().count(), STUDENTS + 1);
    let run: Value = ok(get(&s, &format!("/api/runs/{}", marks[5].id), &s.teacher));
    assert_eq!(run["record"]["student"], "Student 05");
    let outcome: Outcome = serde_json::from_value(run["record"]["outcome"].clone()).unwrap();
    assert!(outcome.verified);
}

#[test]
fn controls_and_the_class_gallery() {
    let s = start();
    let class: ClassInfo = ok(post(
        &s,
        "/api/classes",
        &s.teacher,
        &json!({"name": "7-A"}),
    ));
    let joined: Joined = ok(post(
        &s,
        "/api/join",
        "",
        &json!({"code": class.code, "name": "Ayesha"}),
    ));
    let me = joined.token.as_str();

    // Controls start with everything on, and only the teacher can change them.
    let c: Value = ok(get(&s, "/api/me/controls", me));
    assert_eq!(c["hazards"], true);
    let path = format!("/api/classes/{}/controls", class.id);
    let locked = json!({"lock_laws": true, "hidden": ["worlds"], "hazards": false, "sharing": true, "allowed_parts": []});
    assert_eq!(post(&s, &path, me, &locked).0, 401);
    assert_eq!(
        post(&s, &path, &s.teacher, &json!({"hidden": ["map"]})).0,
        400
    );
    let _: Value = ok(post(&s, &path, &s.teacher, &locked));
    let c: Value = ok(get(&s, "/api/me/controls", me));
    assert_eq!(c["lock_laws"], true);
    assert_eq!(c["hidden"][0], "worlds");

    // Share a design, see it, then the teacher hides it.
    let craft: Value =
        serde_json::from_str(include_str!("../../../assets/crafts/test_rocket.json")).unwrap();
    let made: Created = ok(post(
        &s,
        "/api/me/gallery",
        me,
        &json!({"name": "Falcon", "note": "two stages", "craft": craft}),
    ));
    let list: Vec<Value> = ok(get(&s, "/api/me/gallery", me));
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["student"], "Ayesha");
    let _: Value = ok(post(
        &s,
        &format!("/api/gallery/{}/hide", made.id),
        &s.teacher,
        &json!({"hidden": true}),
    ));
    let list: Vec<Value> = ok(get(&s, "/api/me/gallery", me));
    assert!(list.is_empty());
    let all: Vec<Value> = ok(get(
        &s,
        &format!("/api/classes/{}/gallery", class.id),
        &s.teacher,
    ));
    assert_eq!(all[0]["hidden"], true);

    // With sharing off, the gallery is shut.
    let _: Value = ok(post(&s, &path, &s.teacher, &json!({"sharing": false})));
    assert_eq!(get(&s, "/api/me/gallery", me).0, 400);
}
