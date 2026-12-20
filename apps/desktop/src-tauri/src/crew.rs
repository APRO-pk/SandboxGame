//! Crew flights and the space agency, from this computer's side. The
//! server keeps the turns; this computer replays them on its own copy of
//! the flight and reports its hash after each catch-up.

use crate::class_cmds::{blocking, net};
use crate::classroom::Client;
use crate::ipc::{
    AgencyDept, AgencyEvidence, AgencyState, CrewCommandArgs, CrewCreate, CrewJoinArgs, CrewMember,
    CrewRow, CrewState, CrewStep, ReviewRow, ReviewSign, ReviewSubmit, SignoffRow,
};
use crate::{SharedState, lock};
use sandbox_class::agency::{Department, Evidence, Signoff, Status};
use sandbox_class::crew::{Agreement, Replica, Role, Turn};
use sandbox_core::flight::Laws;
use sandbox_formats::craft::CraftFile;
use serde::Deserialize;

/// This computer's copy of a crew flight.
pub struct Local {
    pub id: i64,
    pub title: String,
    pub role: Option<Role>,
    pub members: Vec<(String, String)>,
    pub delay_turns: u64,
    pub sealed: u64,
    pub agreement: Agreement,
    pub replica: Replica,
    pub last_hash: u64,
}

#[derive(Deserialize)]
struct View {
    id: i64,
    title: String,
    craft: CraftFile,
    seed: u64,
    gravity: f64,
    air: f64,
    delay_turns: u64,
    sealed: u64,
    members: Vec<(String, String)>,
    my_role: Option<Role>,
    turns: Vec<Turn>,
    agreement: Agreement,
}

#[derive(Deserialize)]
struct Summary {
    id: i64,
    title: String,
    sealed: u64,
    members: Vec<(String, String)>,
}

fn members(m: &[(String, String)]) -> Vec<CrewMember> {
    m.iter()
        .map(|(n, r)| CrewMember {
            name: n.clone(),
            role: r.clone(),
        })
        .collect()
}

fn state_of(l: &Local) -> CrewState {
    let f = &l.replica.session.flight;
    CrewState {
        id: l.id,
        title: l.title.clone(),
        role: l.role.map(|r| r.id().to_string()),
        members: members(&l.members),
        delay_s: l.delay_turns as f64 / 10.0,
        sealed: l.sealed,
        applied: l.replica.turns,
        in_step: l.agreement.in_step,
        drifted: l.agreement.drifted.clone(),
        checked_turn: l.agreement.checked_turn,
        hash: format!("{:016x}", l.last_hash),
        time_s: f.tick.seconds(),
        altitude_km: f.readout.altitude_m / 1000.0,
        speed_m_s: f.readout.speed_m_s,
        vertical_m_s: f.readout.vertical_speed_m_s,
        throttle_pct: f.readout.throttle * 100.0,
        flying: matches!(
            f.status,
            sandbox_core::flight::Status::Flying | sandbox_core::flight::Status::OnPad
        ),
    }
}

/// Builds this computer's copy from a fresh view (turns from 0).
fn local_of(v: View, tables: &sandbox_chem::Tables) -> Result<Local, String> {
    let a = sandbox_parts::assemble(&v.craft, tables).map_err(|e| e.to_string())?;
    let laws = Laws {
        gravity_scale: v.gravity,
        air_density_scale: v.air,
        ..Laws::default()
    };
    let mut l = Local {
        id: v.id,
        title: v.title,
        role: v.my_role,
        members: v.members,
        delay_turns: v.delay_turns,
        sealed: v.sealed,
        agreement: v.agreement,
        replica: Replica::new(a.vehicle, v.seed, laws),
        last_hash: 0,
    };
    for t in &v.turns {
        l.last_hash = l.replica.apply(*t);
    }
    Ok(l)
}

/// Fetches turns until this copy has every sealed one, then reports.
fn catch_up(c: &Client, l: &mut Local) -> Result<(), String> {
    loop {
        let v: View = c
            .get(&format!("/api/crew/{}?since={}", l.id, l.replica.turns))
            .map_err(net)?;
        l.sealed = v.sealed;
        l.members = v.members;
        l.role = v.my_role;
        l.agreement = v.agreement;
        for t in &v.turns {
            l.last_hash = l.replica.apply(*t);
        }
        if v.turns.is_empty() || l.replica.turns >= l.sealed {
            break;
        }
    }
    if l.replica.turns > 0 {
        l.agreement = c
            .post(
                &format!("/api/crew/{}/hash", l.id),
                &serde_json::json!({ "turn": l.replica.turns, "hash": format!("{:016x}", l.last_hash) }),
            )
            .map_err(net)?;
    }
    Ok(())
}

#[tauri::command]
pub async fn crew_list(state: tauri::State<'_, SharedState>) -> Result<Vec<CrewRow>, String> {
    let (base, token) = crate::lessons::student(state.inner())?;
    blocking(move || {
        let list: Vec<Summary> = Client::new(&base, Some(&token))
            .get("/api/me/crews")
            .map_err(net)?;
        Ok(list
            .into_iter()
            .map(|s| CrewRow {
                id: s.id,
                title: s.title,
                sealed: s.sealed,
                members: members(&s.members),
            })
            .collect())
    })
    .await
}

async fn open_with(
    state: &SharedState,
    path: String,
    body: Option<serde_json::Value>,
) -> Result<CrewState, String> {
    let (base, token) = crate::lessons::student(state)?;
    let tables = lock(state)?.tables.clone();
    let l = blocking(move || {
        let c = Client::new(&base, Some(&token));
        let v: View = match body {
            Some(b) => c.post(&path, &b).map_err(net)?,
            None => c.get(&path).map_err(net)?,
        };
        let mut l = local_of(v, &tables)?;
        catch_up(&c, &mut l)?;
        Ok(l)
    })
    .await?;
    let st = state_of(&l);
    lock(state)?.crew = Some(l);
    Ok(st)
}

/// Starts a crew flight with the craft in the builder; you are the pilot.
#[tauri::command]
pub async fn crew_create(
    state: tauri::State<'_, SharedState>,
    args: CrewCreate,
) -> Result<CrewState, String> {
    if !(0.0..=60.0).contains(&args.delay_s) {
        return Err("the signal delay is from 0 to 60 seconds".into());
    }
    let (craft, laws) = {
        let s = lock(state.inner())?;
        (s.design.craft.clone(), s.free_laws)
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let delay_turns = (args.delay_s * 10.0).round() as u64;
    open_with(
        state.inner(),
        "/api/crew".into(),
        Some(serde_json::json!({
            "title": args.title, "craft": craft, "seed": null,
            "gravity": laws.gravity_scale, "air": laws.air_density_scale, "delay_turns": delay_turns,
        })),
    )
    .await
}

#[tauri::command]
pub async fn crew_join(
    state: tauri::State<'_, SharedState>,
    args: CrewJoinArgs,
) -> Result<CrewState, String> {
    let role = Role::parse(&args.role)?;
    open_with(
        state.inner(),
        format!("/api/crew/{}/join", args.id),
        Some(serde_json::json!({ "role": role })),
    )
    .await
}

/// One beat: the pilot seals a turn with these controls; everyone catches
/// up and reports.
#[tauri::command]
pub async fn crew_step(
    state: tauri::State<'_, SharedState>,
    args: CrewStep,
) -> Result<CrewState, String> {
    let (base, token) = crate::lessons::student(state.inner())?;
    let mut l = lock(state.inner())?
        .crew
        .take()
        .ok_or("open a crew flight first")?;
    let (l, r) = blocking(move || {
        let c = Client::new(&base, Some(&token));
        let mut result = Ok(());
        if l.role == Some(Role::Pilot) && args.seal {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let body = serde_json::json!({
                "throttle": (args.throttle_pct.clamp(0.0, 100.0) * 2.55).round() as u8,
                "pitch_mdeg": (args.pitch_deg.clamp(-180.0, 180.0) * 1000.0).round() as i32,
            });
            let r: Result<serde_json::Value, String> = c
                .post(&format!("/api/crew/{}/turn", l.id), &body)
                .map_err(net);
            result = r.map(|_| ());
        }
        let caught = catch_up(&c, &mut l);
        Ok((l, result.and(caught)))
    })
    .await?;
    let st = state_of(&l);
    lock(state.inner())?.crew = Some(l);
    r.map(|()| st)
}

#[tauri::command]
pub async fn crew_command(
    state: tauri::State<'_, SharedState>,
    args: CrewCommandArgs,
) -> Result<u64, String> {
    let (base, token) = crate::lessons::student(state.inner())?;
    let id = lock(state.inner())?
        .crew
        .as_ref()
        .map(|l| l.id)
        .ok_or("open a crew flight first")?;
    if !matches!(args.command.as_str(), "stage" | "cut_engines") {
        return Err("send stage or cut_engines".into());
    }
    blocking(move || {
        #[derive(Deserialize)]
        struct Queued {
            due_turn: u64,
        }
        let q: Queued = Client::new(&base, Some(&token))
            .post(
                &format!("/api/crew/{id}/command"),
                &serde_json::json!({ "command": args.command }),
            )
            .map_err(net)?;
        Ok(q.due_turn)
    })
    .await
}

#[tauri::command]
pub fn crew_leave(state: tauri::State<'_, SharedState>) -> Result<(), String> {
    lock(state.inner())?.crew = None;
    Ok(())
}

// ---- The space agency ----

#[derive(Deserialize)]
struct DeptIn {
    department: Department,
    name: String,
    card: String,
    members: Vec<String>,
}

#[derive(Deserialize)]
struct ReviewIn {
    id: i64,
    title: String,
    by: String,
    craft_hash: String,
    created: String,
    signoffs: Vec<Signoff>,
    status: Status,
    evidence: Vec<(Department, Vec<Evidence>)>,
}

#[derive(Deserialize)]
struct AgencyIn {
    department: Option<Department>,
    departments: Vec<DeptIn>,
    reviews: Vec<ReviewIn>,
}

fn agency_of(a: AgencyIn) -> AgencyState {
    AgencyState {
        department: a.department.map(|d| d.id().to_string()),
        departments: a
            .departments
            .into_iter()
            .map(|d| AgencyDept {
                id: d.department.id().into(),
                name: d.name,
                card: d.card,
                members: d.members,
            })
            .collect(),
        reviews: a
            .reviews
            .into_iter()
            .map(|r| {
                let (status, waiting) = match r.status {
                    Status::Cleared => ("cleared", Vec::new()),
                    Status::Refused => ("refused", Vec::new()),
                    Status::Waiting(w) => (
                        "waiting",
                        w.into_iter().map(|d| d.name().to_string()).collect(),
                    ),
                };
                ReviewRow {
                    id: r.id,
                    title: r.title,
                    by: r.by,
                    craft_hash: r.craft_hash,
                    created: r.created,
                    status: status.into(),
                    waiting,
                    signoffs: r
                        .signoffs
                        .into_iter()
                        .map(|s| SignoffRow {
                            department: s.department.name().into(),
                            by: s.by,
                            ok: s.ok,
                            reason: s.reason,
                        })
                        .collect(),
                    evidence: r
                        .evidence
                        .into_iter()
                        .map(|(d, ev)| AgencyEvidence {
                            department: d.id().into(),
                            items: ev.into_iter().map(|e| (e.label, e.value, e.ok)).collect(),
                        })
                        .collect(),
                }
            })
            .collect(),
    }
}

async fn agency_call(
    state: &SharedState,
    path: &'static str,
    body: Option<serde_json::Value>,
) -> Result<AgencyState, String> {
    let (base, token) = crate::lessons::student(state)?;
    blocking(move || {
        let c = Client::new(&base, Some(&token));
        let a: AgencyIn = match body {
            Some(b) => c.post(path, &b).map_err(net)?,
            None => c.get(path).map_err(net)?,
        };
        Ok(agency_of(a))
    })
    .await
}

#[tauri::command]
pub async fn agency_state(state: tauri::State<'_, SharedState>) -> Result<AgencyState, String> {
    agency_call(state.inner(), "/api/me/agency", None).await
}

#[tauri::command]
pub async fn agency_join(
    state: tauri::State<'_, SharedState>,
    args: crate::ipc::NameArg,
) -> Result<AgencyState, String> {
    let d = Department::parse(&args.name)?;
    agency_call(
        state.inner(),
        "/api/me/agency",
        Some(serde_json::json!({ "department": d })),
    )
    .await
}

/// Sends the craft in the builder for design review.
#[tauri::command]
pub async fn review_submit(
    state: tauri::State<'_, SharedState>,
    args: ReviewSubmit,
) -> Result<AgencyState, String> {
    let (base, token) = crate::lessons::student(state.inner())?;
    let craft = lock(state.inner())?.design.craft.clone();
    blocking(move || {
        let c = Client::new(&base, Some(&token));
        let _: serde_json::Value = c
            .post(
                "/api/me/reviews",
                &serde_json::json!({ "title": args.title, "craft": craft }),
            )
            .map_err(net)?;
        let a: AgencyIn = c.get("/api/me/agency").map_err(net)?;
        Ok(agency_of(a))
    })
    .await
}

#[tauri::command]
pub async fn review_sign(
    state: tauri::State<'_, SharedState>,
    args: ReviewSign,
) -> Result<AgencyState, String> {
    let (base, token) = crate::lessons::student(state.inner())?;
    blocking(move || {
        let a: AgencyIn = Client::new(&base, Some(&token))
            .post(
                &format!("/api/reviews/{}/sign", args.id),
                &serde_json::json!({ "ok": args.ok, "reason": args.reason }),
            )
            .map_err(net)?;
        Ok(agency_of(a))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> (String, String) {
        let state = sandbox_server::state(sandbox_server::db::Db::memory().expect("db"), 300)
            .expect("state");
        let teacher = state.teacher_key.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().expect("runtime");
            rt.block_on(async move {
                let l = tokio::net::TcpListener::bind("127.0.0.1:0")
                    .await
                    .expect("bind");
                tx.send(l.local_addr().expect("addr")).expect("send");
                axum::serve(l, sandbox_server::api::router(state))
                    .await
                    .expect("serve");
            });
        });
        (format!("http://{}", rx.recv().expect("addr")), teacher)
    }

    /// The phase 6 check: several copies of the app fly one crew mission
    /// together, through the app's own crew code, with matching hashes.
    #[test]
    fn three_copies_of_the_app_fly_one_crew_mission_in_step() {
        let (base, teacher) = server();
        let class: serde_json::Value = Client::new(&base, Some(&teacher))
            .post("/api/classes", &serde_json::json!({ "name": "Crew test" }))
            .expect("class");
        let tokens: Vec<String> = ["Ayesha", "Bilal", "Sana"]
            .iter()
            .map(|n| {
                let j: serde_json::Value = Client::new(&base, None)
                    .post(
                        "/api/join",
                        &serde_json::json!({ "code": class["code"], "name": n }),
                    )
                    .expect("join");
                j["token"].as_str().expect("token").to_string()
            })
            .collect();
        let tables = sandbox_chem::Tables::builtin().expect("tables");
        let clients: Vec<Client> = tokens.iter().map(|t| Client::new(&base, Some(t))).collect();
        let v: View = clients[0]
            .post(
                "/api/crew",
                &serde_json::json!({
                    "title": "App crew", "craft": sandbox_parts::kit::kerosene_orbiter(), "seed": 5,
                    "gravity": 1.0, "air": 1.0, "delay_turns": 5,
                }),
            )
            .expect("create");
        let id = v.id;
        let mut copies = vec![local_of(v, &tables).expect("pilot")];
        for (c, role) in clients.iter().skip(1).zip(["engineer", "control"]) {
            let v: View = c
                .post(
                    &format!("/api/crew/{id}/join"),
                    &serde_json::json!({ "role": role }),
                )
                .expect("join");
            copies.push(local_of(v, &tables).expect("copy"));
        }
        for n in 0..300 {
            let _: serde_json::Value = clients[0]
                .post(
                    &format!("/api/crew/{id}/turn"),
                    &serde_json::json!({ "throttle": 255, "pitch_mdeg": n * 100 }),
                )
                .expect("turn");
            if n == 150 {
                let _: serde_json::Value = clients[1]
                    .post(
                        &format!("/api/crew/{id}/command"),
                        &serde_json::json!({ "command": "stage" }),
                    )
                    .expect("stage");
            }
            if n % 50 == 0 {
                for (c, l) in clients.iter().zip(copies.iter_mut()) {
                    catch_up(c, l).expect("catch up");
                }
            }
        }
        for (c, l) in clients.iter().zip(copies.iter_mut()) {
            catch_up(c, l).expect("catch up");
        }
        catch_up(&clients[0], &mut copies[0]).expect("fresh agreement");
        let states: Vec<CrewState> = copies.iter().map(state_of).collect();
        assert!(states.iter().all(|s| s.applied == 300 && s.sealed == 300));
        assert!(
            states.windows(2).all(|w| w[0].hash == w[1].hash),
            "{:?}",
            states.iter().map(|s| &s.hash).collect::<Vec<_>>()
        );
        assert!(states[0].in_step, "{:?}", states[0].drifted);
        assert_eq!(states[0].checked_turn, 300);
        assert!(states[0].altitude_km > 1.0);
        assert_eq!(states[1].role.as_deref(), Some("engineer"));
    }
}

#[cfg(test)]
mod fixture {
    use super::*;
    use sandbox_class::agency;
    use sandbox_class::crew::{Controls, seal};

    /// With `UPDATE_FIXTURES=1`, saves crew and agency states for the
    /// visual tests.
    #[test]
    fn crew_fixture() {
        let t = sandbox_chem::Tables::builtin().expect("tables");
        let a =
            sandbox_parts::assemble(&sandbox_parts::kit::kerosene_orbiter(), &t).expect("craft");
        let mut l = Local {
            id: 3,
            title: "Indus crew".into(),
            role: Some(Role::Control),
            members: vec![
                ("Ayesha".into(), "pilot".into()),
                ("Bilal".into(), "engineer".into()),
                ("Sana".into(), "control".into()),
            ],
            delay_turns: 20,
            sealed: 0,
            agreement: Agreement {
                checked_turn: 0,
                in_step: true,
                drifted: Vec::new(),
            },
            replica: Replica::new(a.vehicle.clone(), 9, Laws::default()),
            last_hash: 0,
        };
        for n in 0..450 {
            l.last_hash = l.replica.apply(seal(
                Controls {
                    throttle: 255,
                    pitch_mdeg: n * 60,
                },
                if n == 5 {
                    &[sandbox_class::crew::Command::Stage][..]
                } else {
                    &[]
                },
            ));
        }
        l.sealed = 452;
        l.agreement.checked_turn = 450;
        let crew = state_of(&l);
        let ev = |d: Department| agency::evidence(d, &a, Some(60_000.0));
        let review = |id, title: &str, by: &str, signoffs: Vec<Signoff>, status| ReviewIn {
            id,
            title: title.into(),
            by: by.into(),
            craft_hash: agency::craft_hash(&sandbox_parts::kit::kerosene_orbiter().to_json()),
            created: "2026-12-20 10:42".into(),
            signoffs,
            status,
            evidence: Department::ALL.into_iter().map(|d| (d, ev(d))).collect(),
        };
        let so = |d, by: &str, ok, reason: &str| Signoff {
            department: d,
            by: by.into(),
            ok,
            reason: reason.into(),
        };
        let agency = agency_of(AgencyIn {
            department: Some(Department::Guidance),
            departments: Department::ALL
                .into_iter()
                .zip([
                    vec!["Ayesha", "Hamza"],
                    vec!["Bilal"],
                    vec!["Sana", "Zara"],
                    vec![],
                ])
                .map(|(d, m)| DeptIn {
                    department: d,
                    name: d.name().into(),
                    card: d.card().into(),
                    members: m.into_iter().map(String::from).collect(),
                })
                .collect(),
            reviews: vec![
                review(
                    2,
                    "Orbiter Mk 2",
                    "Hamza",
                    vec![so(Department::Propulsion, "Ayesha", true, "")],
                    Status::Waiting(vec![Department::Structures, Department::Guidance]),
                ),
                review(
                    1,
                    "Orbiter Mk 1",
                    "Ayesha",
                    vec![
                        so(Department::Propulsion, "Hamza", true, ""),
                        so(
                            Department::Guidance,
                            "Zara",
                            false,
                            "the fins are too small to keep it nose first",
                        ),
                    ],
                    Status::Refused,
                ),
            ],
        });
        let list = vec![CrewRow {
            id: 3,
            title: "Indus crew".into(),
            sealed: 452,
            members: members(&l.members),
        }];
        let v = serde_json::json!({ "list": list, "crew": crew, "agency": agency });
        if std::env::var_os("UPDATE_FIXTURES").is_some() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../ui/tests/visual/fixtures/crew.json");
            std::fs::write(path, serde_json::to_vec_pretty(&v).expect("json")).expect("write");
        }
    }
}
