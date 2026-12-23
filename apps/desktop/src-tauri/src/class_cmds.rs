//! The classroom commands: the student's class and missions, handing in,
//! resuming a cut-off flight, the teacher's classes, mission builder,
//! dashboard, thumbnails, replays and exports, and the access settings.
//! Calls to the school server run off the main thread.

use super::{SharedState, lock, set_design};
use crate::classroom::{
    self, Assignment, Client, Created, Hello, Joined, Login, Marked, NetError, Queued,
    RemoteAssignment, RemoteClass, RemoteMission, RunView, Snapshot,
};
use crate::game::{self, Design};
use crate::ipc::{
    AccessSettings, AssignArgs, AssignmentRow, BuilderState, CheckResult, ClassRow, ClassState,
    Count, DashRow, Dashboard, HandInResult, JoinArgs, MissionForm, MissionRow, NameArg, PathArg,
    ReplayInfo, SaveMission, Saved, Screen, ServerId, SpreadInfo, TeacherConnect, TeacherState,
    Thumb, Written,
};
use sandbox_class::results::Summary;
use sandbox_class::verify::laws_of;
use sandbox_class::{Tracker, feasible, make_run, verify};
use sandbox_core::flight::Flight;
use sandbox_core::rocket::Input;
use sandbox_formats::mission::MissionFile;
use sandbox_sim::Session;
use sandbox_sim::recorder::RailsSpan;

/// The game version written into runs.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The classroom part of the app's state.
#[derive(Default)]
pub struct Class {
    pub settings: classroom::Settings,
    /// The mission being flown.
    pub active: Option<Assignment>,
    pub tracker: Option<Tracker>,
    /// A flight cut off by a crash or power cut, found at start.
    pub restorable: Option<Snapshot>,
    /// The school server and teacher key, once a teacher has connected.
    pub teacher: Option<(String, String)>,
    /// A run a teacher is watching.
    pub replay: Option<ReplayInfo>,
}

pub(crate) async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}

pub(crate) fn net(e: NetError) -> String {
    e.to_string()
}

/// The student's side as the panels show it.
pub fn state_of(s: &super::Shared) -> ClassState {
    let c = &s.class;
    ClassState {
        server: c.settings.server.clone(),
        student: c.settings.login.as_ref().map(|l| l.name.clone()),
        class_name: c.settings.login.as_ref().map(|l| l.class_name.clone()),
        missions: c.settings.missions.iter().map(classroom::card).collect(),
        queued: s.library.as_ref().map_or(0, |l| {
            u32::try_from(classroom::queued(l).len()).unwrap_or(u32::MAX)
        }),
        active: c.active.as_ref().map(classroom::card),
        restorable: c.restorable.as_ref().map(|r| r.craft.name.clone()),
        settings: c.settings.access.clone(),
        controls: crate::lessons::controls_view(&c.settings.controls),
    }
}

fn save(s: &super::Shared) -> Result<(), String> {
    match &s.library {
        Some(lib) => s.class.settings.save(lib),
        None => Ok(()),
    }
}

#[tauri::command]
pub fn settings(state: tauri::State<'_, SharedState>) -> Result<AccessSettings, String> {
    Ok(lock(&state)?.class.settings.access.clone())
}

#[tauri::command]
pub fn set_settings(
    state: tauri::State<'_, SharedState>,
    args: AccessSettings,
) -> Result<AccessSettings, String> {
    let mut s = lock(&state)?;
    let mut a = args;
    a.text_scale = if a.text_scale.is_finite() {
        a.text_scale.clamp(0.8, 1.6)
    } else {
        1.0
    };
    s.class.settings.access = a.clone();
    save(&s)?;
    Ok(a)
}

#[tauri::command]
pub fn class_state(state: tauri::State<'_, SharedState>) -> Result<ClassState, String> {
    let s = lock(&state)?;
    Ok(state_of(&s))
}

fn merge_server_missions(settings: &mut classroom::Settings, list: Vec<RemoteAssignment>) {
    let mut kept: Vec<Assignment> = settings
        .missions
        .drain(..)
        .filter(|a| a.source == "pack" && !list.iter().any(|r| r.id == a.id))
        .collect();
    kept.extend(list.into_iter().map(|r| Assignment {
        id: r.id,
        mission: r.mission,
        start_craft: r.start_craft,
        source: "server".into(),
    }));
    settings.missions = kept;
}

#[tauri::command]
pub async fn join_class(
    state: tauri::State<'_, SharedState>,
    args: JoinArgs,
) -> Result<ClassState, String> {
    let st = state.inner().clone();
    let base = classroom::base_url(&args.server)?;
    let (joined, list) = blocking(move || {
        let c = Client::new(&base, None);
        let hello: Hello = c.get("/api/hello").map_err(net)?;
        if hello.server != "sandbox-school" {
            return Err("that address is not a sandbox school server".into());
        }
        let j: Joined = c
            .post(
                "/api/join",
                &serde_json::json!({ "code": args.code, "name": args.name }),
            )
            .map_err(net)?;
        let list: Vec<RemoteAssignment> = Client::new(&base, Some(&j.token))
            .get("/api/me/assignments")
            .map_err(net)?;
        Ok(((base, j), list))
    })
    .await?;
    let ((base, j), list) = (joined, list);
    let mut s = lock(&st)?;
    let set = &mut s.class.settings;
    set.server = Some(base);
    set.trust(&j.public_key);
    set.login = Some(Login {
        token: j.token,
        name: j.student,
        class_name: j.class_name,
        class_code: j.class_code,
    });
    merge_server_missions(set, list);
    save(&s)?;
    Ok(state_of(&s))
}

#[tauri::command]
pub async fn refresh_missions(state: tauri::State<'_, SharedState>) -> Result<ClassState, String> {
    let st = state.inner().clone();
    let (server, login, lib) = {
        let s = lock(&st)?;
        (
            s.class.settings.server.clone(),
            s.class.settings.login.clone(),
            s.library.clone(),
        )
    };
    let (Some(server), Some(login)) = (server, login) else {
        return Err("join your class first".into());
    };
    let token = login.token.clone();
    let (list, controls) = blocking(move || {
        let list: Vec<RemoteAssignment> = Client::new(&server, Some(&token))
            .get("/api/me/assignments")
            .map_err(|e| format!("{}: showing the missions saved on this computer", net(e)))?;
        let controls = Client::new(&server, Some(&token))
            .get::<sandbox_class::controls::Controls>("/api/me/controls")
            .ok();
        if let Some(lib) = lib {
            classroom::flush(&lib, &token, &server);
        }
        Ok((list, controls))
    })
    .await?;
    let mut s = lock(&st)?;
    if let Some(c) = controls {
        s.class.settings.controls = c;
    }
    merge_server_missions(&mut s.class.settings, list);
    save(&s)?;
    Ok(state_of(&s))
}

#[tauri::command]
pub fn import_pack(
    state: tauri::State<'_, SharedState>,
    args: PathArg,
) -> Result<ClassState, String> {
    let mut s = lock(&state)?;
    let path = std::path::PathBuf::from(args.path.trim().trim_matches('"'));
    let pack = classroom::read_pack(&path, &s.class.settings.trusted_keys)?;
    let set = &mut s.class.settings;
    for m in pack.missions {
        let id = i64::try_from(m.id).unwrap_or(0);
        set.missions.retain(|a| a.id != id);
        set.missions.push(Assignment {
            id,
            mission: m.mission,
            start_craft: m.start_craft,
            source: "pack".into(),
        });
    }
    save(&s)?;
    Ok(state_of(&s))
}

#[tauri::command]
pub fn start_mission(
    state: tauri::State<'_, SharedState>,
    args: ServerId,
) -> Result<BuilderState, String> {
    let mut s = lock(&state)?;
    let a = s
        .class
        .settings
        .missions
        .iter()
        .find(|a| a.id == args.id)
        .cloned()
        .ok_or("that mission is not on this computer: refresh the list")?;
    s.class.replay = None;
    s.session = None;
    s.screen = Screen::Build;
    let d = match &a.start_craft {
        Some(c) => {
            let stack = game::stack_of(c).unwrap_or_default();
            Design::from_craft(c.clone(), stack, &s.tables)
        }
        None => Design::from_craft(s.design.craft.clone(), s.design.stack.clone(), &s.tables),
    };
    s.class.active = Some(a);
    Ok(set_design(&mut s, d))
}

#[tauri::command]
pub fn leave_mission(state: tauri::State<'_, SharedState>) -> Result<ClassState, String> {
    let mut s = lock(&state)?;
    s.class.active = None;
    s.class.tracker = None;
    Ok(state_of(&s))
}

/// The session's laws and tracker for the mission being flown, if any.
pub fn mission_session(
    s: &mut super::Shared,
    vehicle: sandbox_core::vehicle::Vehicle,
    seed: u64,
) -> Session {
    match &s.class.active {
        Some(a) => {
            s.class.tracker = Some(Tracker::new(a.mission.goal.clone()));
            Session::with_laws(vehicle, seed, laws_of(&a.mission))
        }
        None => {
            s.class.tracker = None;
            let c = &s.class.settings.controls;
            let mut laws = if c.lock_laws {
                sandbox_core::flight::Laws::default()
            } else {
                s.free_laws
            };
            laws.breakable = c.hazards;
            Session::with_laws(vehicle, seed, laws)
        }
    }
}

#[tauri::command]
pub async fn hand_in(state: tauri::State<'_, SharedState>) -> Result<HandInResult, String> {
    let st = state.inner().clone();
    let (mut run, mission, assignment, tables, server, token, lib) = {
        let s = lock(&st)?;
        let a = s.class.active.clone().ok_or("pick a mission first")?;
        let x = s.session.as_ref().ok_or("launch first")?;
        let name = s
            .class
            .settings
            .login
            .as_ref()
            .map_or("Me", |l| l.name.as_str());
        let run = make_run(
            x,
            &s.design.craft,
            &a.mission,
            &s.tables,
            name,
            VERSION,
            false,
        );
        (
            run,
            a.mission,
            a.id,
            std::sync::Arc::clone(&s.tables),
            s.class.settings.server.clone(),
            s.class.settings.login.as_ref().map(|l| l.token.clone()),
            s.library.clone(),
        )
    };
    blocking(move || {
        let local = verify(&mission, &run, &tables);
        run.claimed_pass = local.passed;
        let mut out = HandInResult {
            passed: local.passed,
            verified: local.verified,
            summary: local.summary.clone(),
            score: local.score,
            score_label: local.score_label.clone(),
            sent: false,
            queued: false,
        };
        let queue = |run: sandbox_formats::run::RunFile| -> Result<bool, String> {
            let Some(lib) = &lib else { return Ok(false) };
            classroom::enqueue(
                lib,
                &Queued {
                    server: server.clone().unwrap_or_default(),
                    assignment,
                    run,
                },
            )?;
            Ok(true)
        };
        match (&server, &token) {
            (Some(base), Some(t)) => {
                let c = Client::new(base, Some(t));
                match c.post::<_, Marked>(
                    "/api/me/runs",
                    &serde_json::json!({ "assignment": assignment, "run": run }),
                ) {
                    Ok(m) => {
                        out.sent = true;
                        out.passed = m.outcome.passed;
                        out.verified = m.outcome.verified;
                        out.summary = m.outcome.summary;
                        out.score = m.outcome.score;
                    }
                    Err(NetError::Offline(_)) => out.queued = queue(run)?,
                    Err(NetError::Refused(_, why)) => {
                        out.summary =
                            format!("{} The school server did not take it: {why}", out.summary);
                    }
                }
            }
            _ => {
                out.queued = queue(run)?;
                out.summary = format!("{} Join your class and it is sent.", out.summary);
            }
        }
        Ok(out)
    })
    .await
}

/// The flight in progress as a snapshot.
pub fn snapshot_of(s: &super::Shared) -> Option<Snapshot> {
    let x = s.session.as_ref()?;
    if s.class.replay.is_some() {
        return None;
    }
    let start = x.start();
    Some(Snapshot {
        craft: s.design.craft.clone(),
        mission: s.class.active.clone(),
        gravity_scale: start.laws.gravity_scale,
        air_density_scale: start.laws.air_density_scale,
        seed: x.seed,
        inputs: x
            .recorder
            .inputs
            .iter()
            .map(|(t, i)| (*t, i.throttle, i.pitch_mdeg, u8::from(i.stage)))
            .collect(),
        rails: x.recorder.rails.iter().map(|r| (r.from, r.to)).collect(),
        end_tick: x.flight.tick.0,
        autopilot_ticks: x.autopilot_ticks,
    })
}

fn inputs_of(v: &[(u64, u8, i32, u8)]) -> Vec<(u64, Input)> {
    v.iter()
        .map(|&(t, throttle, pitch_mdeg, stage)| {
            (
                t,
                Input {
                    throttle,
                    pitch_mdeg,
                    stage: stage != 0,
                },
            )
        })
        .collect()
}

fn rails_of(v: &[(u64, u64)]) -> Vec<RailsSpan> {
    v.iter().map(|&(from, to)| RailsSpan { from, to }).collect()
}

#[tauri::command]
pub fn resume_flight(state: tauri::State<'_, SharedState>) -> Result<(), String> {
    let mut s = lock(&state)?;
    let snap = s
        .class
        .restorable
        .take()
        .ok_or("there is no flight to resume")?;
    let stack = game::stack_of(&snap.craft).unwrap_or_default();
    let d = Design::from_craft(snap.craft.clone(), stack, &s.tables);
    let vehicle = d.assembly.as_ref().map_err(Clone::clone)?.vehicle.clone();
    let laws = sandbox_core::flight::Laws {
        gravity_scale: snap.gravity_scale,
        air_density_scale: snap.air_density_scale,
        wind_m_s: 0.0,
        breakable: true,
    };
    let inputs = inputs_of(&snap.inputs);
    let rails = rails_of(&snap.rails);
    let mut session = Session::restore(
        vehicle.clone(),
        snap.seed,
        laws,
        &inputs,
        &rails,
        snap.end_tick,
    );
    session.autopilot_ticks = snap.autopilot_ticks;
    s.class.tracker = snap.mission.as_ref().map(|a| {
        let t = std::cell::RefCell::new(Tracker::new(a.mission.goal.clone()));
        let start = Flight::with_laws(vehicle, snap.seed, laws);
        let _ = sandbox_sim::replay_observed(
            &start,
            &inputs,
            &rails,
            snap.end_tick,
            |f| t.borrow_mut().step(f),
            |f, o, to| t.borrow_mut().rails(f, o, to),
        );
        t.into_inner()
    });
    s.class.active = snap.mission;
    let _ = set_design(&mut s, d);
    s.session = Some(session);
    s.manual = Input::default();
    s.scrubbed = None;
    s.paused = false;
    s.screen = Screen::Flight;
    Ok(())
}

#[tauri::command]
pub fn discard_flight(state: tauri::State<'_, SharedState>) -> Result<ClassState, String> {
    let mut s = lock(&state)?;
    s.class.restorable = None;
    if let Some(lib) = &s.library {
        classroom::clear_snapshot(lib);
    }
    Ok(state_of(&s))
}

// ---- The teacher's side ------------------------------------------------------

pub(crate) fn teacher(st: &SharedState) -> Result<(String, String), String> {
    lock(st)?
        .class
        .teacher
        .clone()
        .ok_or_else(|| "connect to the school server with the teacher key first".into())
}

fn teacher_state(c: &Client, base: &str) -> Result<TeacherState, String> {
    let classes: Vec<RemoteClass> = c.get("/api/classes").map_err(net)?;
    let missions: Vec<RemoteMission> = c.get("/api/missions").map_err(net)?;
    Ok(TeacherState {
        server: base.to_owned(),
        classes: classes
            .into_iter()
            .map(|k| ClassRow {
                id: k.id,
                name: k.name,
                code: k.code,
                students: k.students,
            })
            .collect(),
        missions: missions
            .into_iter()
            .map(|m| MissionRow {
                id: m.id,
                title: m.title,
                form: classroom::form_of(&m.mission),
            })
            .collect(),
    })
}

#[tauri::command]
pub async fn teacher_connect(
    state: tauri::State<'_, SharedState>,
    args: TeacherConnect,
) -> Result<TeacherState, String> {
    let st = state.inner().clone();
    let base = classroom::base_url(&args.server)?;
    let key = args.key.trim().to_owned();
    let (b, k) = (base.clone(), key.clone());
    let (hello, ts) = blocking(move || {
        let hello: Hello = Client::new(&b, None).get("/api/hello").map_err(net)?;
        if hello.server != "sandbox-school" {
            return Err("that address is not a sandbox school server".into());
        }
        let c = Client::new(&b, Some(&k));
        Ok((hello, teacher_state(&c, &b)?))
    })
    .await?;
    let mut s = lock(&st)?;
    s.class.teacher = Some((base.clone(), key.clone()));
    s.class.settings.trust(&hello.public_key);
    s.class.settings.teacher_key = Some(key);
    if s.class.settings.server.is_none() {
        s.class.settings.server = Some(base);
    }
    save(&s)?;
    Ok(ts)
}

#[tauri::command]
pub async fn create_class(
    state: tauri::State<'_, SharedState>,
    args: NameArg,
) -> Result<TeacherState, String> {
    let (base, key) = teacher(state.inner())?;
    blocking(move || {
        let c = Client::new(&base, Some(&key));
        let _: RemoteClass = c
            .post("/api/classes", &serde_json::json!({ "name": args.name }))
            .map_err(net)?;
        teacher_state(&c, &base)
    })
    .await
}

#[tauri::command]
pub async fn check_mission(
    state: tauri::State<'_, SharedState>,
    args: MissionForm,
) -> Result<CheckResult, String> {
    let m = classroom::mission_of(&args)?;
    let tables = std::sync::Arc::clone(&lock(state.inner())?.tables);
    blocking(move || {
        let f = feasible::check(&m, &tables);
        Ok(CheckResult {
            reachable: f.reachable,
            note: f.note,
            example: f.example,
            tried: f.builds_tried,
            flown: f.builds_flown,
        })
    })
    .await
}

#[tauri::command]
pub async fn save_mission(
    state: tauri::State<'_, SharedState>,
    args: SaveMission,
) -> Result<Saved, String> {
    let (base, key) = teacher(state.inner())?;
    let m = classroom::mission_of(&args.form)?;
    blocking(move || {
        let c = Client::new(&base, Some(&key));
        let made: Created = c
            .post("/api/missions", &serde_json::json!({ "mission": m }))
            .map_err(net)?;
        let assignment_id = match args.class_id {
            Some(class_id) => Some(
                c.post::<_, Created>(
                    "/api/assignments",
                    &serde_json::json!({ "class_id": class_id, "mission_id": made.id }),
                )
                .map_err(net)?
                .id,
            ),
            None => None,
        };
        Ok(Saved {
            mission_id: made.id,
            assignment_id,
        })
    })
    .await
}

#[tauri::command]
pub async fn assign(state: tauri::State<'_, SharedState>, args: AssignArgs) -> Result<i64, String> {
    let (base, key) = teacher(state.inner())?;
    blocking(move || {
        let made: Created = Client::new(&base, Some(&key))
            .post(
                "/api/assignments",
                &serde_json::json!({ "class_id": args.class_id, "mission_id": args.mission_id }),
            )
            .map_err(net)?;
        Ok(made.id)
    })
    .await
}

#[tauri::command]
pub async fn class_assignments(
    state: tauri::State<'_, SharedState>,
    args: ServerId,
) -> Result<Vec<AssignmentRow>, String> {
    let (base, key) = teacher(state.inner())?;
    blocking(move || {
        let list: Vec<RemoteAssignment> = Client::new(&base, Some(&key))
            .get(&format!("/api/classes/{}/assignments", args.id))
            .map_err(net)?;
        Ok(list
            .into_iter()
            .map(|a| AssignmentRow {
                id: a.id,
                title: a.mission.title.clone(),
                goal: classroom::goal_words(&a.mission.goal),
                deadline: a.mission.deadline.clone(),
            })
            .collect())
    })
    .await
}

/// The dashboard for assignment `id` from the server's summary.
#[must_use]
pub fn dashboard_of(id: i64, m: &MissionFile, sum: Summary) -> Dashboard {
    let r3 = |r: Option<sandbox_class::results::Range3>| r.map(|r| [r.min, r.median, r.max]);
    Dashboard {
        assignment: id,
        title: m.title.clone(),
        goal: classroom::goal_words(&m.goal),
        deadline: m.deadline.clone(),
        students: u32::try_from(sum.rows.len() + sum.not_started.len()).unwrap_or(u32::MAX),
        passed: sum.passed,
        stuck: sum.stuck,
        rows: sum
            .rows
            .into_iter()
            .map(|r| DashRow {
                student: r.student,
                attempts: r.attempts,
                passed: r.passed,
                best: r.best_score,
                run: r.best_run.and_then(|x| i64::try_from(x).ok()),
                unverified: r.unverified,
                stuck: r.stuck,
                last: r.last_submitted,
                summary: r.last_summary,
                design: r.design,
            })
            .collect(),
        not_started: sum.not_started,
        spread: SpreadInfo {
            designs: sum.spread.designs,
            distinct: sum.spread.distinct,
            mass_t: r3(sum.spread.mass_t),
            parts: r3(sum.spread.parts),
            stages: sum
                .spread
                .stages
                .into_iter()
                .map(|(n, count)| Count {
                    name: n.to_string(),
                    count,
                })
                .collect(),
            propellants: sum
                .spread
                .propellants
                .into_iter()
                .map(|(p, count)| Count {
                    name: sandbox_class::rules::pretty(&p),
                    count,
                })
                .collect(),
        },
        score_label: sum.score_label,
    }
}

#[tauri::command]
pub async fn dashboard(
    state: tauri::State<'_, SharedState>,
    args: ServerId,
) -> Result<Dashboard, String> {
    let (base, key) = teacher(state.inner())?;
    blocking(move || {
        let c = Client::new(&base, Some(&key));
        let a: RemoteAssignment = c
            .get(&format!("/api/assignments/{}", args.id))
            .map_err(net)?;
        let sum: Summary = c
            .get(&format!("/api/assignments/{}/summary", args.id))
            .map_err(net)?;
        Ok(dashboard_of(args.id, &a.mission, sum))
    })
    .await
}

#[tauri::command]
pub async fn thumbnail(
    state: tauri::State<'_, SharedState>,
    args: ServerId,
) -> Result<Thumb, String> {
    let (base, key) = teacher(state.inner())?;
    let thumbs = lock(state.inner())?.thumbs.clone();
    blocking(move || {
        let v: RunView = Client::new(&base, Some(&key))
            .get(&format!("/api/runs/{}", args.id))
            .map_err(net)?;
        let design = v.record.outcome.craft_hash.clone();
        let png = thumbs.render(v.run.craft)?;
        Ok(Thumb {
            design,
            png: crate::thumbs::data_url(&png),
        })
    })
    .await
}

#[tauri::command]
pub async fn view_run(
    state: tauri::State<'_, SharedState>,
    args: ServerId,
) -> Result<ReplayInfo, String> {
    let st = state.inner().clone();
    let (base, key) = teacher(&st)?;
    let v: RunView = blocking(move || {
        Client::new(&base, Some(&key))
            .get(&format!("/api/runs/{}", args.id))
            .map_err(net)
    })
    .await?;
    let mut s = lock(&st)?;
    let stack = game::stack_of(&v.run.craft).unwrap_or_default();
    let d = Design::from_craft(v.run.craft.clone(), stack, &s.tables);
    let vehicle = d.assembly.as_ref().map_err(Clone::clone)?.vehicle.clone();
    let seed = sandbox_formats::run::unhex(&v.run.seed).map_err(|e| e.to_string())?;
    let session = Session::restore(
        vehicle,
        seed,
        laws_of(&v.mission),
        &inputs_of(&v.run.inputs),
        &rails_of(&v.run.rails),
        v.run.end_tick,
    );
    let info = ReplayInfo {
        student: v.record.student.clone(),
        title: v.mission.title.clone(),
        summary: v.record.outcome.summary.clone(),
        verified: v.record.outcome.verified,
        passed: v.record.outcome.passed,
    };
    let _ = set_design(&mut s, d);
    s.class.active = None;
    s.class.tracker = None;
    s.class.replay = Some(info.clone());
    s.session = Some(session);
    s.scrubbed = None;
    s.paused = false;
    s.screen = Screen::Flight;
    Ok(info)
}

pub(crate) fn safe_name(s: &str) -> String {
    let n: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if n.is_empty() { "export".into() } else { n }
}

#[tauri::command]
pub async fn export_csv(
    state: tauri::State<'_, SharedState>,
    args: ServerId,
) -> Result<Written, String> {
    let (base, key) = teacher(state.inner())?;
    let lib = lock(state.inner())?
        .library
        .clone()
        .ok_or("the app's folder is not available")?;
    blocking(move || {
        let c = Client::new(&base, Some(&key));
        let a: RemoteAssignment = c
            .get(&format!("/api/assignments/{}", args.id))
            .map_err(net)?;
        let csv = c
            .text(&format!("/api/assignments/{}/results.csv", args.id))
            .map_err(net)?;
        let path = lib
            .dir("exports")
            .map_err(|e| e.to_string())?
            .join(format!("{}-results.csv", safe_name(&a.mission.title)));
        crate::files::Library::write_atomic(&path, csv.as_bytes()).map_err(|e| e.to_string())?;
        Ok(Written {
            path: path.display().to_string(),
        })
    })
    .await
}

#[tauri::command]
pub async fn export_pack(
    state: tauri::State<'_, SharedState>,
    args: ServerId,
) -> Result<Written, String> {
    let (base, key) = teacher(state.inner())?;
    let lib = lock(state.inner())?
        .library
        .clone()
        .ok_or("the app's folder is not available")?;
    blocking(move || {
        let c = Client::new(&base, Some(&key));
        let text = c
            .text(&format!("/api/classes/{}/pack", args.id))
            .map_err(net)?;
        let pack = sandbox_formats::pack::PackFile::parse(&text).map_err(|e| e.to_string())?;
        let path = lib.dir("exports").map_err(|e| e.to_string())?.join(format!(
            "{}-missions.pack.json",
            safe_name(&pack.class_name)
        ));
        crate::files::Library::write_atomic(&path, text.as_bytes()).map_err(|e| e.to_string())?;
        Ok(Written {
            path: path.display().to_string(),
        })
    })
    .await
}
