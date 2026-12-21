//! The public library over real HTTP: a student shares a data pack, it
//! waits for the teacher, the teacher approves it, others download it signed
//! by the server, rate it, remix it with credit, and report it off the shelf.
//! A plug-in that asks for anything from outside is refused on the way in.

use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use sandbox_formats::datapack::{DataPack, PackPlugin, PackScript, from_hex, to_hex};
use sandbox_server::api::Joined;
use sandbox_server::api::library::{CollectionView, Reported, Shelf};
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

fn pack(name: &str) -> DataPack {
    let mut p = DataPack::new("kit", name, "anyone");
    p.scripts.push(PackScript {
        name: "Climb".into(),
        text: sandbox_script::lang::EXAMPLE.into(),
    });
    p
}

#[test]
fn the_library_shares_moderates_signs_remixes_and_hides() {
    let s = start();
    let kids = class_of_three(&s);
    let (ayesha, bilal, sana) = (&kids[0], &kids[1], &kids[2]);

    // Ayesha shares; nobody else sees it yet.
    let mine: Shelf = ok(post(
        &s,
        "/api/library",
        ayesha,
        &json!({"pack": pack("Orbit kit"), "remix_of": null}),
    ));
    assert_eq!(
        (mine.status.as_str(), mine.author.as_str(), mine.counts),
        ("pending", "Ayesha", [0, 0, 1, 0])
    );
    let seen: Vec<Shelf> = ok(get(&s, "/api/library", bilal));
    assert!(seen.is_empty());
    assert_eq!(
        get(&s, &format!("/api/library/{}/pack", mine.id), bilal).0,
        404
    );

    // A plug-in that imports is refused.
    let mut bad = pack("Sneaky");
    let wasm = wat::parse_str(r#"(module (import "env" "open" (func)) (func (export "read") (param f64 f64 f64 f64 f64 f64) (result f64) f64.const 0))"#).unwrap();
    bad.plugins.push(PackPlugin {
        name: "Opener".into(),
        about: String::new(),
        wasm_hex: to_hex(&wasm),
    });
    let (code, body) = post(
        &s,
        "/api/library",
        ayesha,
        &json!({"pack": bad, "remix_of": null}),
    );
    assert_eq!(code, 400, "{body}");
    assert!(body.contains("env.open"), "{body}");

    // The teacher sees it in the queue, turns it down with a reason, then approves.
    let q: Vec<Shelf> = ok(get(&s, "/api/library/queue", &s.teacher));
    assert_eq!(q.len(), 1);
    assert_eq!(
        post(
            &s,
            &format!("/api/library/{}/moderate", mine.id),
            &s.teacher,
            &json!({"approve": false, "reason": ""})
        )
        .0,
        400
    );
    let r: Shelf = ok(post(
        &s,
        &format!("/api/library/{}/moderate", mine.id),
        &s.teacher,
        &json!({"approve": false, "reason": "Name the script"}),
    ));
    assert_eq!(
        (r.status.as_str(), r.reason.as_str()),
        ("rejected", "Name the script")
    );
    let a: Shelf = ok(post(
        &s,
        &format!("/api/library/{}/moderate", mine.id),
        &s.teacher,
        &json!({"approve": true, "reason": ""}),
    ));
    assert_eq!(a.status, "approved");

    // Bilal downloads it signed by the server.
    let got: DataPack = ok(get(&s, &format!("/api/library/{}/pack", mine.id), bilal));
    let key =
        VerifyingKey::from_bytes(&from_hex(&got.public_key).unwrap().try_into().unwrap()).unwrap();
    let sig = Signature::from_bytes(&from_hex(&got.signature).unwrap().try_into().unwrap());
    key.verify(&got.signed_bytes(), &sig)
        .expect("signed by the school");
    let mut changed = got.clone();
    changed.scripts[0].text.push_str("\nthrottle(0)");
    assert!(key.verify(&changed.signed_bytes(), &sig).is_err());

    // Ratings, and a remix that credits the original.
    let r: Shelf = ok(post(
        &s,
        &format!("/api/library/{}/rate", mine.id),
        bilal,
        &json!({"stars": 4}),
    ));
    let r2: Shelf = ok(post(
        &s,
        &format!("/api/library/{}/rate", mine.id),
        sana,
        &json!({"stars": 5}),
    ));
    assert_eq!((r.ratings, r2.ratings, r2.stars), (1, 2, 4.5));
    let remix: Shelf = ok(post(
        &s,
        "/api/library",
        bilal,
        &json!({"pack": pack("Orbit kit plus"), "remix_of": mine.id}),
    ));
    assert_eq!(remix.credits, vec!["Orbit kit by Ayesha".to_string()]);

    // Teacher collections hold approved items only.
    let c: CollectionView = ok(post(
        &s,
        "/api/collections",
        &s.teacher,
        &json!({"title": "Week 3", "about": "Orbits"}),
    ));
    assert_eq!(
        post(
            &s,
            &format!("/api/collections/{}/items", c.id),
            &s.teacher,
            &json!({"item": remix.id})
        )
        .0,
        400
    );
    let c: CollectionView = ok(post(
        &s,
        &format!("/api/collections/{}/items", c.id),
        &s.teacher,
        &json!({"item": mine.id}),
    ));
    assert_eq!(c.items.len(), 1);
    let all: Vec<CollectionView> = ok(get(&s, "/api/collections", sana));
    assert_eq!(all[0].items[0].name, "Orbit kit");
    assert_eq!(
        post(
            &s,
            "/api/collections",
            bilal,
            &json!({"title": "Mine", "about": ""})
        )
        .0,
        401
    );

    // Three reports take it off the shelf until the teacher looks again.
    let teacher_tag = s.teacher.clone();
    for (k, why) in [
        (bilal, "rude name"),
        (sana, "rude name"),
        (&teacher_tag, "check it"),
    ] {
        let rep: Reported = ok(post(
            &s,
            &format!("/api/library/{}/report", mine.id),
            k,
            &json!({"reason": why}),
        ));
        assert_eq!(rep.hidden, k == &teacher_tag);
    }
    let seen: Vec<Shelf> = ok(get(&s, "/api/library", sana));
    assert!(seen.iter().all(|x| x.id != mine.id));
    let q: Vec<Shelf> = ok(get(&s, "/api/library/queue", &s.teacher));
    let back = q.iter().find(|x| x.id == mine.id).unwrap();
    assert_eq!((back.reason.as_str(), back.reports.len()), ("reported", 3));
}
