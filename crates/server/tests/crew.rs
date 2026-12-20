//! Crew flights over real HTTP: three students fly one craft together. The
//! pilot seals turns, the engineer stages, mission control's cut arrives
//! after the signal delay, and every computer replays the same turns to the
//! same hash. Then the space agency reviews a design.

use sandbox_chem::Tables;
use sandbox_class::crew::{Replica, Role};
use sandbox_core::flight::Laws;
use sandbox_server::api::Joined;
use sandbox_server::api::v2::{AgencyView, CrewView, Queued, Sealed};
use sandbox_server::db::{ClassInfo, Db};
use serde_json::{Value, json};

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
    Server {
        base: format!("http://{}", rx.recv().unwrap()),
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

fn class_of_three(s: &Server) -> Vec<String> {
    let class: ClassInfo = ok(post(s, "/api/classes", &s.teacher, &json!({"name": "9-B"})));
    ["Ayesha", "Bilal", "Sana"]
        .iter()
        .map(|n| {
            let j: Joined = ok(post(
                s,
                "/api/join",
                "",
                &json!({"code": class.code, "name": n}),
            ));
            j.token
        })
        .collect()
}

/// One computer: fetches the turns it has not applied, replays them, and
/// reports its hash.
struct Computer {
    key: String,
    replica: Replica,
}

impl Computer {
    fn new(key: &str, v: &CrewView) -> Self {
        let t = Tables::builtin().unwrap();
        let a = sandbox_parts::assemble(&v.craft, &t).unwrap();
        let laws = Laws {
            gravity_scale: v.gravity,
            air_density_scale: v.air,
            ..Laws::default()
        };
        Computer {
            key: key.into(),
            replica: Replica::new(a.vehicle, v.seed, laws),
        }
    }

    fn catch_up(&mut self, s: &Server, id: i64) -> CrewView {
        loop {
            let v: CrewView = ok(get(
                s,
                &format!("/api/crew/{id}?since={}", self.replica.turns),
                &self.key,
            ));
            let mut last = None;
            for t in &v.turns {
                last = Some(self.replica.apply(*t));
            }
            if let Some(h) = last {
                let _: Value = ok(post(
                    s,
                    &format!("/api/crew/{id}/hash"),
                    &self.key,
                    &json!({"turn": self.replica.turns, "hash": format!("{h:016x}")}),
                ));
            }
            if self.replica.turns >= v.sealed {
                return v;
            }
        }
    }
}

#[test]
fn three_computers_fly_one_crew_mission_in_step() {
    let s = start();
    let keys = class_of_three(&s);
    let craft = sandbox_parts::kit::kerosene_orbiter();
    let v: CrewView = ok(post(
        &s,
        "/api/crew",
        &keys[0],
        &json!({"title": "First crew", "craft": craft, "seed": 99, "gravity": 1.0, "air": 1.0, "delay_turns": 20}),
    ));
    assert_eq!(v.my_role, Some(Role::Pilot));
    let id = v.id;
    let _: CrewView = ok(post(
        &s,
        &format!("/api/crew/{id}/join"),
        &keys[1],
        &json!({"role": "engineer"}),
    ));
    let _: CrewView = ok(post(
        &s,
        &format!("/api/crew/{id}/join"),
        &keys[2],
        &json!({"role": "control"}),
    ));
    // One pilot only.
    assert_eq!(
        post(
            &s,
            &format!("/api/crew/{id}/join"),
            &keys[2],
            &json!({"role": "pilot"})
        )
        .0,
        400
    );
    // Only the pilot seals turns.
    assert_eq!(
        post(
            &s,
            &format!("/api/crew/{id}/turn"),
            &keys[1],
            &json!({"throttle": 255, "pitch_mdeg": 0})
        )
        .0,
        400
    );

    let mut computers: Vec<Computer> = keys.iter().map(|k| Computer::new(k, &v)).collect();
    let mut stage_turn = 0;
    let mut cut_due = 0;
    for n in 0..600u64 {
        let pitch = i32::try_from((n * 40).min(40_000)).unwrap();
        let sealed: Sealed = ok(post(
            &s,
            &format!("/api/crew/{id}/turn"),
            &keys[0],
            &json!({"throttle": 255, "pitch_mdeg": pitch}),
        ));
        if sealed.input.stage {
            stage_turn = sealed.turn;
        }
        if n == 400 {
            let q: Queued = ok(post(
                &s,
                &format!("/api/crew/{id}/command"),
                &keys[1],
                &json!({"command": "stage"}),
            ));
            assert_eq!(q.due_turn, sealed.turn + 1);
        }
        if n == 500 {
            let q: Queued = ok(post(
                &s,
                &format!("/api/crew/{id}/command"),
                &keys[2],
                &json!({"command": "cut_engines"}),
            ));
            // Mission control's command lands after the 20-turn signal delay.
            assert_eq!(q.due_turn, sealed.turn + 21);
            cut_due = q.due_turn;
        }
        // The other computers catch up now and then, as a real one would.
        if n % 97 == 0 {
            for c in computers.iter_mut().skip(1) {
                c.catch_up(&s, id);
            }
        }
    }
    assert_eq!(stage_turn, 402);
    for c in &mut computers {
        c.catch_up(&s, id);
    }
    let v: CrewView = ok(get(&s, &format!("/api/crew/{id}?since=600"), &keys[0]));
    assert_eq!(v.sealed, 600);
    assert!(v.agreement.in_step, "{:?}", v.agreement);
    assert_eq!(v.agreement.checked_turn, 600);
    let h: Vec<u64> = computers
        .iter()
        .map(|c| c.replica.session.flight.state_hash())
        .collect();
    assert!(h.windows(2).all(|w| w[0] == w[1]));
    // The cut held the engines at zero from its turn on.
    let all: CrewView = ok(get(
        &s,
        &format!("/api/crew/{id}?since={}", cut_due - 1),
        &keys[0],
    ));
    assert_eq!(all.turns[0].throttle, 0);

    // A computer that reports a wrong hash is named.
    let a: Value = ok(post(
        &s,
        &format!("/api/crew/{id}/hash"),
        &keys[2],
        &json!({"turn": 600, "hash": "00000000000000ff"}),
    ));
    assert_eq!(a["in_step"], false);
    assert_eq!(a["drifted"], json!(["Sana"]));
}

#[test]
fn the_agency_clears_a_design_only_when_every_department_signs() {
    let s = start();
    let keys = class_of_three(&s);
    let _: AgencyView = ok(post(
        &s,
        "/api/me/agency",
        &keys[0],
        &json!({"department": "propulsion"}),
    ));
    let _: AgencyView = ok(post(
        &s,
        "/api/me/agency",
        &keys[1],
        &json!({"department": "guidance"}),
    ));
    let craft = sandbox_parts::kit::kerosene_orbiter();
    let _: Value = ok(post(
        &s,
        "/api/me/reviews",
        &keys[2],
        &json!({"title": "Orbiter Mk 1", "craft": craft}),
    ));
    // Sana has no department, so cannot sign.
    assert_eq!(
        post(
            &s,
            "/api/reviews/1/sign",
            &keys[2],
            &json!({"ok": true, "reason": ""})
        )
        .0,
        400
    );
    // A refusal needs a reason.
    assert_eq!(
        post(
            &s,
            "/api/reviews/1/sign",
            &keys[1],
            &json!({"ok": false, "reason": "no"})
        )
        .0,
        400
    );
    let a: AgencyView = ok(post(
        &s,
        "/api/reviews/1/sign",
        &keys[1],
        &json!({"ok": false, "reason": "needs bigger fins at the base"}),
    ));
    assert_eq!(
        serde_json::to_value(&a.reviews[0].status).unwrap(),
        json!("refused")
    );
    let _: AgencyView = ok(post(
        &s,
        "/api/reviews/1/sign",
        &keys[0],
        &json!({"ok": true, "reason": ""}),
    ));
    let a: AgencyView = ok(post(
        &s,
        "/api/reviews/1/sign",
        &keys[1],
        &json!({"ok": true, "reason": "fins checked again"}),
    ));
    assert_eq!(
        serde_json::to_value(&a.reviews[0].status).unwrap(),
        json!("cleared")
    );
    assert_eq!(a.reviews[0].craft_hash.len(), 16);
    assert_eq!(a.reviews[0].evidence.len(), 4);
    let t: AgencyView = ok(get(&s, "/api/classes/1/agency", &s.teacher));
    assert_eq!(t.reviews.len(), 1);
}
